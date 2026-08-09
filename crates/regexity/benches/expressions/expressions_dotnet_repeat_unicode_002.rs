//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_repeat_unicode_002";
regexity::regex!(Native0, ".* \\[(.*\\/?)\\]", dialect = DotNet);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, ".* \\[(.*\\/?)\\]", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "\\s*public const string (\\w+)\\s+=\\s+",
    dialect = DotNet
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "\\s*public const string (\\w+)\\s+=\\s+",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, ".*intro", dialect = DotNet);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, ".*intro", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    ".*SELECT\\s+(?<exp>\\S+.*)\\s+INTO\\s+\\:new.(?<col>\\S+)\\s+FROM\\s+DUAL.*",
    dialect = DotNet
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    ".*SELECT\\s+(?<exp>\\S+.*)\\s+INTO\\s+\\:new.(?<col>\\S+)\\s+FROM\\s+DUAL.*",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "\\s*nameserver\\s+(?<address>.*)",
    dialect = DotNet
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\s*nameserver\\s+(?<address>.*)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\s*search\\s+(?<domain>.*)", dialect = DotNet);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\s*search\\s+(?<domain>.*)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\s*\\/\\s*\\)", dialect = DotNet);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\s*\\/\\s*\\)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\s*\\n\\s*\\n\\s*", dialect = DotNet);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\s*\\n\\s*\\n\\s*", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "[GTKP]?B([.,| \\d]+[GTKP]?B)", dialect = DotNet);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "[GTKP]?B([.,| \\d]+[GTKP]?B)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\[?SubsPlease\\]?\\s*", dialect = DotNet);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\[?SubsPlease\\]?\\s*", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "\"?method\"?\\s*:\\s*\"(getTorrents)\",\\s*\"?params\"?\\s*:\\s*\\[\\s*\"(?<secret>[^\"]+?)\"",
    dialect = DotNet
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "\"?method\"?\\s*:\\s*\"(getTorrents)\",\\s*\"?params\"?\\s*:\\s*\\[\\s*\"(?<secret>[^\"]+?)\"",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\s(\\d+),(\\d+)", dialect = DotNet);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\s(\\d+),(\\d+)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "[\"\\s!#$%&'()*,./:;<=>?@\\[\\]\\\\^`’{}|~-](?<followingLetter>\\w)?",
    dialect = DotNet
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "[\"\\s!#$%&'()*,./:;<=>?@\\[\\]\\\\^`’{}|~-](?<followingLetter>\\w)?",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "Posted: (\\d{1,2} \\D{3} \\d{4})",
    dialect = DotNet
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "Posted: (\\d{1,2} \\D{3} \\d{4})", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "Duration: (?<Duration>\\d{2}:\\d{2}:\\d{2}\\.\\d{2}),.+?start: (?<Start>\\d+\\.\\d+),.+?bitrate: (?<Bitrate>\\d+) kb/s",
    dialect = DotNet
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "Duration: (?<Duration>\\d{2}:\\d{2}:\\d{2}\\.\\d{2}),.+?start: (?<Start>\\d+\\.\\d+),.+?bitrate: (?<Bitrate>\\d+) kb/s",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "CN=(.*[^,]+).*", dialect = DotNet);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "CN=(.*[^,]+).*", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "!\\[([^\\]]*Hero[^\\]]*)\\]\\(([^)]+)\\)",
    dialect = DotNet
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "!\\[([^\\]]*Hero[^\\]]*)\\]\\(([^)]+)\\)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "Microsoft Visual Studio Solution File, Format Version (\\d?\\d.\\d\\d)",
    dialect = DotNet
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "Microsoft Visual Studio Solution File, Format Version (\\d?\\d.\\d\\d)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "open your browser on (http\\S+)",
    dialect = DotNet
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "open your browser on (http\\S+)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "href=\"(.+?)\"", dialect = DotNet);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "href=\"(.+?)\"", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "getTorrents\\(\"(?<secret>[^\"]+?)\"",
    dialect = DotNet
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "getTorrents\\(\"(?<secret>[^\"]+?)\"",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "PlayEpisode\\('(?<id>\\d+)(?<season>\\d{3})(?<episode>\\d{3})'\\)",
    dialect = DotNet
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "PlayEpisode\\('(?<id>\\d+)(?<season>\\d{3})(?<episode>\\d{3})'\\)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "://localhost\\:(\\d+)(.*)", dialect = DotNet);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "://localhost\\:(\\d+)(.*)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "_(?<idx>\\d+)", dialect = DotNet);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "_(?<idx>\\d+)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\&xl=(?<size>\\d+)", dialect = DotNet);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\&xl=(?<size>\\d+)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "E(\\d+)", dialect = DotNet);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "E(\\d+)", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "/temporada-(\\d+)", dialect = DotNet);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "/temporada-(\\d+)", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "(?:\\/images\\/)([^\\/]+){1}", dialect = DotNet);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "(?:\\/images\\/)([^\\/]+){1}", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "(?:\\/subscriptions\\/)([-\\w\\._\\(\\)]+){1}",
    dialect = DotNet
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "(?:\\/subscriptions\\/)([-\\w\\._\\(\\)]+){1}",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "(?:\\/virtualMachines\\/)([^\\/]+){1}",
    dialect = DotNet
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "(?:\\/virtualMachines\\/)([^\\/]+){1}",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\[THOUGHT\\](?<thought>.+)", dialect = DotNet);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\[THOUGHT\\](?<thought>.+)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "charset=([\\w-]+)", dialect = DotNet);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "charset=([\\w-]+)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 3419usize,
        id: "cd6cfa94b8db4ffc",
        pattern: ".* \\[(.*\\/?)\\]",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/BrasilTracker.cs",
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
        index: 8283usize,
        id: "5a013b03f89eb545",
        pattern: "\\s*public const string (\\w+)\\s+=\\s+",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/tools/resx2sr/resx2sr.cs",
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
        index: 3515usize,
        id: "bbbda1f445b91c8d",
        pattern: ".*intro",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/sdk/blob/dc0c776d17d3d00a98381d32c2ed3b7f8c749823/template_feed/Microsoft.DotNet.Common.ProjectTemplates.11.0/content/Playwright-NUnit-CSharp/UnitTest1.cs",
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
        index: 3466usize,
        id: "fbdf192c415a9322",
        pattern: ".*SELECT\\s+(?<exp>\\S+.*)\\s+INTO\\s+\\:new.(?<col>\\S+)\\s+FROM\\s+DUAL.*",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/tools/sqlmetal/src/DbLinq.Oracle/OracleSchemaLoader.Constraints.cs",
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
        index: 8281usize,
        id: "1737555df0523ad8",
        pattern: "\\s*nameserver\\s+(?<address>.*)",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/class/System/System.Net.NetworkInformation/UnixIPInterfaceProperties.cs",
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
        index: 8289usize,
        id: "73a69f42b7f39366",
        pattern: "\\s*search\\s+(?<domain>.*)",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/class/System/System.Net.NetworkInformation/UnixIPInterfaceProperties.cs",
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
        index: 8267usize,
        id: "207fda9af10a6e17",
        pattern: "\\s*\\/\\s*\\)",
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
        index: 8271usize,
        id: "2217a9f63b633044",
        pattern: "\\s*\\n\\s*\\n\\s*",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/fsharp/blob/c251d06dc38db89fa6df30b0b17a233e0ffe403d/vsintegration/src/FSharp.LanguageService/XmlDocumentation.fs",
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
        index: 5604usize,
        id: "6613ad1b92872c9d",
        pattern: "[GTKP]?B([.,| \\d]+[GTKP]?B)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Abstract/PublicBrazilianIndexerBase.cs",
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
        index: 7377usize,
        id: "5d9c9016c1e12fd5",
        pattern: "\\[?SubsPlease\\]?\\s*",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/SubsPlease.cs",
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
        index: 276usize,
        id: "c1eda0c198c3d8d5",
        pattern: "\"?method\"?\\s*:\\s*\"(getTorrents)\",\\s*\"?params\"?\\s*:\\s*\\[\\s*\"(?<secret>[^\"]+?)\"",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Utils/Logging/CleanseLogMessage.cs",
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
        index: 8153usize,
        id: "57b8748e76d84db4",
        pattern: "\\s(\\d+),(\\d+)",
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
        index: 5340usize,
        id: "3288330c59c07f6a",
        pattern: "[\"\\s!#$%&'()*,./:;<=>?@\\[\\]\\\\^`’{}|~-](?<followingLetter>\\w)?",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/kiota/blob/02a60a87c7c9742bdf2be9fb39f71d37f0b0a464/src/Kiota.Builder/Extensions/StringExtensions.cs",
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
        index: 5083usize,
        id: "8a02bf641ab5d881",
        pattern: "Posted: (\\d{1,2} \\D{3} \\d{4})",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/AudioBookBay.cs",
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
        index: 4811usize,
        id: "6326d146c959fbc9",
        pattern: "Duration: (?<Duration>\\d{2}:\\d{2}:\\d{2}\\.\\d{2}),.+?start: (?<Start>\\d+\\.\\d+),.+?bitrate: (?<Bitrate>\\d+) kb/s",
        engine: ".NET Regex",
        url: "https://github.com/ShareX/ShareX/blob/20048db1370f59cf26d6aa86fa7bee4ee8ec49aa/ShareX.HelpersLib/Media/FFmpegCLIManager.cs",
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
        index: 4739usize,
        id: "f9683ab5bcb3bf8b",
        pattern: "CN=(.*[^,]+).*",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/aspnetcore/blob/d013315aeca63d9ade8a0e70f7d28b64582b6346/src/Shared/CertificateGeneration/MacOSCertificateManager.cs",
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
        index: 257usize,
        id: "cb5ae1975e880923",
        pattern: "!\\[([^\\]]*Hero[^\\]]*)\\]\\(([^)]+)\\)",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/settings-ui/Settings.UI/SettingsXAML/OOBE/Views/ScoobeReleaseNotesPage.xaml.cs",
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
        index: 4976usize,
        id: "5293d1378c4ecf57",
        pattern: "Microsoft Visual Studio Solution File, Format Version (\\d?\\d.\\d\\d)",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/tools/xbuild/SolutionParser.cs",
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
        index: 13604usize,
        id: "a0d33fc29cff735c",
        pattern: "open your browser on (http\\S+)",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/aspnetcore/blob/d013315aeca63d9ade8a0e70f7d28b64582b6346/src/Middleware/Spa/SpaServices.Extensions/src/AngularCli/AngularCliMiddleware.cs",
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
        index: 13358usize,
        id: "c389cf009b4c689c",
        pattern: "href=\"(.+?)\"",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/EraiRaws.cs",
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
        index: 13312usize,
        id: "fc7eba94ca0b78b0",
        pattern: "getTorrents\\(\"(?<secret>[^\"]+?)\"",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Utils/Logging/CleanseLogMessage.cs",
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
        index: 5079usize,
        id: "82a33d447e626935",
        pattern: "PlayEpisode\\('(?<id>\\d+)(?<season>\\d{3})(?<episode>\\d{3})'\\)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/LostFilm.cs",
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
        index: 3724usize,
        id: "09d7713a1b74ff81",
        pattern: "://localhost\\:(\\d+)(.*)",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/maui/blob/90afade36f072e82f5918ebaf91427fb42310caa/src/Core/src/Hosting/Dispatching/AppHostBuilderExtensions.cs",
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
        index: 12977usize,
        id: "012afcf49e51b67a",
        pattern: "_(?<idx>\\d+)",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/kiota/blob/02a60a87c7c9742bdf2be9fb39f71d37f0b0a464/src/Kiota.Builder/Writers/Java/CodeMethodWriter.cs",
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
        index: 6364usize,
        id: "0f73a5fbee7e3fb2",
        pattern: "\\&xl=(?<size>\\d+)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/SubsPlease.cs",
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
        index: 4813usize,
        id: "19a8e72bd51567a0",
        pattern: "E(\\d+)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Wolfmax4K.cs",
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
        index: 3666usize,
        id: "3ca31167ae834c8e",
        pattern: "/temporada-(\\d+)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Wolfmax4K.cs",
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
        index: 964usize,
        id: "567536f0b26f3383",
        pattern: "(?:\\/images\\/)([^\\/]+){1}",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/LabServices/LabServices.Autorest/custom/Models.cs",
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
        index: 971usize,
        id: "621d18734245e4a4",
        pattern: "(?:\\/subscriptions\\/)([-\\w\\._\\(\\)]+){1}",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/LabServices/LabServices.Autorest/custom/Models.cs",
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
        index: 973usize,
        id: "662a529973d9faf6",
        pattern: "(?:\\/virtualMachines\\/)([^\\/]+){1}",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/LabServices/LabServices.Autorest/custom/Models.cs",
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
        index: 7396usize,
        id: "76727aaeb891c3da",
        pattern: "\\[THOUGHT\\](?<thought>.+)",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/semantic-kernel/blob/b39d95a34435f4c1d55dd00c86120ce118d847e1/dotnet/src/Experimental/Orchestration.Flow/Execution/FlowExecutor.cs",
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
        index: 13142usize,
        id: "78a09b05133379d0",
        pattern: "charset=([\\w-]+)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Utils/Clients/WebResult.cs",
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
    fn setup_native_cd6cfa94b8db4ffc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CD6CFA94B8DB4FFC,
        GROUP_NAME,
        "count_dotnet_pattern_cd6cfa94b8db4ffc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cd6cfa94b8db4ffc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cd6cfa94b8db4ffc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cd6cfa94b8db4ffc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cd6cfa94b8db4ffc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cd6cfa94b8db4ffc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cd6cfa94b8db4ffc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cd6cfa94b8db4ffc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cd6cfa94b8db4ffc)]
    #[bench::space_run(args = (8usize), setup = setup_native_cd6cfa94b8db4ffc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cd6cfa94b8db4ffc)]
    #[bench::alternating(args = (10usize), setup = setup_native_cd6cfa94b8db4ffc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cd6cfa94b8db4ffc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cd6cfa94b8db4ffc)]
    fn native_cd6cfa94b8db4ffc(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cd6cfa94b8db4ffc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cd6cfa94b8db4ffc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CD6CFA94B8DB4FFC,
        GROUP_NAME,
        "count_rust_pattern_cd6cfa94b8db4ffc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cd6cfa94b8db4ffc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cd6cfa94b8db4ffc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cd6cfa94b8db4ffc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cd6cfa94b8db4ffc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cd6cfa94b8db4ffc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cd6cfa94b8db4ffc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cd6cfa94b8db4ffc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cd6cfa94b8db4ffc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cd6cfa94b8db4ffc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cd6cfa94b8db4ffc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cd6cfa94b8db4ffc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cd6cfa94b8db4ffc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cd6cfa94b8db4ffc)]
    fn rust_cd6cfa94b8db4ffc(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cd6cfa94b8db4ffc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cd6cfa94b8db4ffc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CD6CFA94B8DB4FFC,
        GROUP_NAME,
        "count_rust_pattern_cd6cfa94b8db4ffc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cd6cfa94b8db4ffc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cd6cfa94b8db4ffc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cd6cfa94b8db4ffc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cd6cfa94b8db4ffc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cd6cfa94b8db4ffc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cd6cfa94b8db4ffc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cd6cfa94b8db4ffc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cd6cfa94b8db4ffc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cd6cfa94b8db4ffc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cd6cfa94b8db4ffc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cd6cfa94b8db4ffc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cd6cfa94b8db4ffc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cd6cfa94b8db4ffc)]
    fn reference_cd6cfa94b8db4ffc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cd6cfa94b8db4ffc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5a013b03f89eb545(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5A013B03F89EB545,
        GROUP_NAME,
        "count_dotnet_s_public_const_string_5a013b03f89eb545"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5a013b03f89eb545)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5a013b03f89eb545)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5a013b03f89eb545)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5a013b03f89eb545)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5a013b03f89eb545)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5a013b03f89eb545)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5a013b03f89eb545)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5a013b03f89eb545)]
    #[bench::space_run(args = (8usize), setup = setup_native_5a013b03f89eb545)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5a013b03f89eb545)]
    #[bench::alternating(args = (10usize), setup = setup_native_5a013b03f89eb545)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5a013b03f89eb545)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5a013b03f89eb545)]
    fn native_5a013b03f89eb545(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5a013b03f89eb545"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5a013b03f89eb545(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5A013B03F89EB545,
        GROUP_NAME,
        "count_rust_s_public_const_string_5a013b03f89eb545"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5a013b03f89eb545)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5a013b03f89eb545)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5a013b03f89eb545)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5a013b03f89eb545)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5a013b03f89eb545)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5a013b03f89eb545)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5a013b03f89eb545)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5a013b03f89eb545)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5a013b03f89eb545)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5a013b03f89eb545)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5a013b03f89eb545)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5a013b03f89eb545)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5a013b03f89eb545)]
    fn rust_5a013b03f89eb545(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5a013b03f89eb545"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5a013b03f89eb545(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5A013B03F89EB545,
        GROUP_NAME,
        "count_rust_s_public_const_string_5a013b03f89eb545"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5a013b03f89eb545)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5a013b03f89eb545)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5a013b03f89eb545)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5a013b03f89eb545)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5a013b03f89eb545)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5a013b03f89eb545)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5a013b03f89eb545)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5a013b03f89eb545)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5a013b03f89eb545)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5a013b03f89eb545)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5a013b03f89eb545)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5a013b03f89eb545)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5a013b03f89eb545)]
    fn reference_5a013b03f89eb545(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5a013b03f89eb545"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bbbda1f445b91c8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BBBDA1F445B91C8D, GROUP_NAME, "count_rust_intro_bbbda1f445b91c8d")]
    #[bench::empty(args = (0usize), setup = setup_rust_bbbda1f445b91c8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bbbda1f445b91c8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bbbda1f445b91c8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bbbda1f445b91c8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bbbda1f445b91c8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bbbda1f445b91c8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bbbda1f445b91c8d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bbbda1f445b91c8d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bbbda1f445b91c8d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bbbda1f445b91c8d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bbbda1f445b91c8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bbbda1f445b91c8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bbbda1f445b91c8d)]
    fn rust_bbbda1f445b91c8d(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bbbda1f445b91c8d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bbbda1f445b91c8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BBBDA1F445B91C8D,
        GROUP_NAME,
        "count_rust_intro_bbbda1f445b91c8d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bbbda1f445b91c8d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bbbda1f445b91c8d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bbbda1f445b91c8d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bbbda1f445b91c8d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bbbda1f445b91c8d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bbbda1f445b91c8d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bbbda1f445b91c8d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bbbda1f445b91c8d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bbbda1f445b91c8d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bbbda1f445b91c8d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bbbda1f445b91c8d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bbbda1f445b91c8d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bbbda1f445b91c8d)]
    fn reference_bbbda1f445b91c8d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bbbda1f445b91c8d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fbdf192c415a9322(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FBDF192C415A9322,
        GROUP_NAME,
        "count_dotnet_select_s_exp_s_fbdf192c415a9322"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fbdf192c415a9322)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fbdf192c415a9322)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fbdf192c415a9322)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fbdf192c415a9322)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fbdf192c415a9322)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fbdf192c415a9322)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fbdf192c415a9322)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fbdf192c415a9322)]
    #[bench::space_run(args = (8usize), setup = setup_native_fbdf192c415a9322)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fbdf192c415a9322)]
    #[bench::alternating(args = (10usize), setup = setup_native_fbdf192c415a9322)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fbdf192c415a9322)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fbdf192c415a9322)]
    fn native_fbdf192c415a9322(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fbdf192c415a9322"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fbdf192c415a9322(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FBDF192C415A9322,
        GROUP_NAME,
        "count_rust_select_s_exp_s_fbdf192c415a9322"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fbdf192c415a9322)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fbdf192c415a9322)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fbdf192c415a9322)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fbdf192c415a9322)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fbdf192c415a9322)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fbdf192c415a9322)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fbdf192c415a9322)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fbdf192c415a9322)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fbdf192c415a9322)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fbdf192c415a9322)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fbdf192c415a9322)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fbdf192c415a9322)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fbdf192c415a9322)]
    fn rust_fbdf192c415a9322(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fbdf192c415a9322"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fbdf192c415a9322(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FBDF192C415A9322,
        GROUP_NAME,
        "count_rust_select_s_exp_s_fbdf192c415a9322"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fbdf192c415a9322)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fbdf192c415a9322)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fbdf192c415a9322)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fbdf192c415a9322)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fbdf192c415a9322)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fbdf192c415a9322)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fbdf192c415a9322)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fbdf192c415a9322)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fbdf192c415a9322)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fbdf192c415a9322)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fbdf192c415a9322)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fbdf192c415a9322)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fbdf192c415a9322)]
    fn reference_fbdf192c415a9322(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fbdf192c415a9322"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1737555df0523ad8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1737555DF0523AD8,
        GROUP_NAME,
        "count_dotnet_s_nameserver_s_address_1737555df0523ad8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1737555df0523ad8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1737555df0523ad8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1737555df0523ad8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1737555df0523ad8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1737555df0523ad8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1737555df0523ad8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1737555df0523ad8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1737555df0523ad8)]
    #[bench::space_run(args = (8usize), setup = setup_native_1737555df0523ad8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1737555df0523ad8)]
    #[bench::alternating(args = (10usize), setup = setup_native_1737555df0523ad8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1737555df0523ad8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1737555df0523ad8)]
    fn native_1737555df0523ad8(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1737555df0523ad8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1737555df0523ad8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1737555DF0523AD8,
        GROUP_NAME,
        "count_rust_s_nameserver_s_address_1737555df0523ad8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1737555df0523ad8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1737555df0523ad8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1737555df0523ad8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1737555df0523ad8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1737555df0523ad8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1737555df0523ad8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1737555df0523ad8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1737555df0523ad8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1737555df0523ad8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1737555df0523ad8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1737555df0523ad8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1737555df0523ad8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1737555df0523ad8)]
    fn rust_1737555df0523ad8(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1737555df0523ad8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1737555df0523ad8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1737555DF0523AD8,
        GROUP_NAME,
        "count_rust_s_nameserver_s_address_1737555df0523ad8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1737555df0523ad8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1737555df0523ad8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1737555df0523ad8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1737555df0523ad8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1737555df0523ad8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1737555df0523ad8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1737555df0523ad8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1737555df0523ad8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1737555df0523ad8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1737555df0523ad8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1737555df0523ad8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1737555df0523ad8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1737555df0523ad8)]
    fn reference_1737555df0523ad8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1737555df0523ad8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_73a69f42b7f39366(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_73A69F42B7F39366,
        GROUP_NAME,
        "count_dotnet_s_search_s_domain_73a69f42b7f39366"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_73a69f42b7f39366)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_73a69f42b7f39366)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_73a69f42b7f39366)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_73a69f42b7f39366)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_73a69f42b7f39366)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_73a69f42b7f39366)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_73a69f42b7f39366)]
    #[bench::zero_run(args = (7usize), setup = setup_native_73a69f42b7f39366)]
    #[bench::space_run(args = (8usize), setup = setup_native_73a69f42b7f39366)]
    #[bench::newline_run(args = (9usize), setup = setup_native_73a69f42b7f39366)]
    #[bench::alternating(args = (10usize), setup = setup_native_73a69f42b7f39366)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_73a69f42b7f39366)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_73a69f42b7f39366)]
    fn native_73a69f42b7f39366(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_73a69f42b7f39366"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_73a69f42b7f39366(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_73A69F42B7F39366,
        GROUP_NAME,
        "count_rust_s_search_s_domain_73a69f42b7f39366"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_73a69f42b7f39366)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_73a69f42b7f39366)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_73a69f42b7f39366)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_73a69f42b7f39366)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_73a69f42b7f39366)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_73a69f42b7f39366)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_73a69f42b7f39366)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_73a69f42b7f39366)]
    #[bench::space_run(args = (8usize), setup = setup_rust_73a69f42b7f39366)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_73a69f42b7f39366)]
    #[bench::alternating(args = (10usize), setup = setup_rust_73a69f42b7f39366)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_73a69f42b7f39366)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_73a69f42b7f39366)]
    fn rust_73a69f42b7f39366(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_73a69f42b7f39366"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_73a69f42b7f39366(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_73A69F42B7F39366,
        GROUP_NAME,
        "count_rust_s_search_s_domain_73a69f42b7f39366"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_73a69f42b7f39366)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_73a69f42b7f39366)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_73a69f42b7f39366)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_73a69f42b7f39366)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_73a69f42b7f39366)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_73a69f42b7f39366)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_73a69f42b7f39366)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_73a69f42b7f39366)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_73a69f42b7f39366)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_73a69f42b7f39366)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_73a69f42b7f39366)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_73a69f42b7f39366)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_73a69f42b7f39366)]
    fn reference_73a69f42b7f39366(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_73a69f42b7f39366"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_207fda9af10a6e17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_207FDA9AF10A6E17, GROUP_NAME, "count_rust_s_s_207fda9af10a6e17")]
    #[bench::empty(args = (0usize), setup = setup_rust_207fda9af10a6e17)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_207fda9af10a6e17)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_207fda9af10a6e17)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_207fda9af10a6e17)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_207fda9af10a6e17)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_207fda9af10a6e17)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_207fda9af10a6e17)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_207fda9af10a6e17)]
    #[bench::space_run(args = (8usize), setup = setup_rust_207fda9af10a6e17)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_207fda9af10a6e17)]
    #[bench::alternating(args = (10usize), setup = setup_rust_207fda9af10a6e17)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_207fda9af10a6e17)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_207fda9af10a6e17)]
    fn rust_207fda9af10a6e17(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_207fda9af10a6e17"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_207fda9af10a6e17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_207FDA9AF10A6E17,
        GROUP_NAME,
        "count_rust_s_s_207fda9af10a6e17"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_207fda9af10a6e17)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_207fda9af10a6e17)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_207fda9af10a6e17)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_207fda9af10a6e17)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_207fda9af10a6e17)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_207fda9af10a6e17)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_207fda9af10a6e17)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_207fda9af10a6e17)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_207fda9af10a6e17)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_207fda9af10a6e17)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_207fda9af10a6e17)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_207fda9af10a6e17)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_207fda9af10a6e17)]
    fn reference_207fda9af10a6e17(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_207fda9af10a6e17"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2217a9f63b633044(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2217A9F63B633044,
        GROUP_NAME,
        "count_rust_s_n_s_n_2217a9f63b633044"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2217a9f63b633044)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2217a9f63b633044)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2217a9f63b633044)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2217a9f63b633044)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2217a9f63b633044)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2217a9f63b633044)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2217a9f63b633044)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2217a9f63b633044)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2217a9f63b633044)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2217a9f63b633044)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2217a9f63b633044)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2217a9f63b633044)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2217a9f63b633044)]
    fn rust_2217a9f63b633044(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2217a9f63b633044"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2217a9f63b633044(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2217A9F63B633044,
        GROUP_NAME,
        "count_rust_s_n_s_n_2217a9f63b633044"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2217a9f63b633044)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2217a9f63b633044)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2217a9f63b633044)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2217a9f63b633044)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2217a9f63b633044)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2217a9f63b633044)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2217a9f63b633044)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2217a9f63b633044)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2217a9f63b633044)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2217a9f63b633044)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2217a9f63b633044)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2217a9f63b633044)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2217a9f63b633044)]
    fn reference_2217a9f63b633044(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2217a9f63b633044"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6613ad1b92872c9d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6613AD1B92872C9D,
        GROUP_NAME,
        "count_dotnet_gtkp_b_d_gtkp_6613ad1b92872c9d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6613ad1b92872c9d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6613ad1b92872c9d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6613ad1b92872c9d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6613ad1b92872c9d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6613ad1b92872c9d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6613ad1b92872c9d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6613ad1b92872c9d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6613ad1b92872c9d)]
    #[bench::space_run(args = (8usize), setup = setup_native_6613ad1b92872c9d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6613ad1b92872c9d)]
    #[bench::alternating(args = (10usize), setup = setup_native_6613ad1b92872c9d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6613ad1b92872c9d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6613ad1b92872c9d)]
    fn native_6613ad1b92872c9d(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6613ad1b92872c9d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6613ad1b92872c9d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6613AD1B92872C9D,
        GROUP_NAME,
        "count_rust_gtkp_b_d_gtkp_6613ad1b92872c9d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6613ad1b92872c9d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6613ad1b92872c9d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6613ad1b92872c9d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6613ad1b92872c9d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6613ad1b92872c9d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6613ad1b92872c9d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6613ad1b92872c9d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6613ad1b92872c9d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6613ad1b92872c9d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6613ad1b92872c9d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6613ad1b92872c9d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6613ad1b92872c9d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6613ad1b92872c9d)]
    fn rust_6613ad1b92872c9d(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6613ad1b92872c9d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6613ad1b92872c9d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6613AD1B92872C9D,
        GROUP_NAME,
        "count_rust_gtkp_b_d_gtkp_6613ad1b92872c9d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6613ad1b92872c9d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6613ad1b92872c9d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6613ad1b92872c9d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6613ad1b92872c9d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6613ad1b92872c9d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6613ad1b92872c9d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6613ad1b92872c9d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6613ad1b92872c9d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6613ad1b92872c9d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6613ad1b92872c9d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6613ad1b92872c9d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6613ad1b92872c9d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6613ad1b92872c9d)]
    fn reference_6613ad1b92872c9d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6613ad1b92872c9d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5d9c9016c1e12fd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5D9C9016C1E12FD5,
        GROUP_NAME,
        "count_rust_subsplease_s_5d9c9016c1e12fd5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5d9c9016c1e12fd5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5d9c9016c1e12fd5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5d9c9016c1e12fd5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5d9c9016c1e12fd5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5d9c9016c1e12fd5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5d9c9016c1e12fd5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5d9c9016c1e12fd5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5d9c9016c1e12fd5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5d9c9016c1e12fd5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5d9c9016c1e12fd5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5d9c9016c1e12fd5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5d9c9016c1e12fd5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5d9c9016c1e12fd5)]
    fn rust_5d9c9016c1e12fd5(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5d9c9016c1e12fd5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5d9c9016c1e12fd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5D9C9016C1E12FD5,
        GROUP_NAME,
        "count_rust_subsplease_s_5d9c9016c1e12fd5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5d9c9016c1e12fd5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5d9c9016c1e12fd5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5d9c9016c1e12fd5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5d9c9016c1e12fd5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5d9c9016c1e12fd5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5d9c9016c1e12fd5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5d9c9016c1e12fd5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5d9c9016c1e12fd5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5d9c9016c1e12fd5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5d9c9016c1e12fd5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5d9c9016c1e12fd5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5d9c9016c1e12fd5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5d9c9016c1e12fd5)]
    fn reference_5d9c9016c1e12fd5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5d9c9016c1e12fd5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c1eda0c198c3d8d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C1EDA0C198C3D8D5,
        GROUP_NAME,
        "count_dotnet_method_s_s_gettorrents_c1eda0c198c3d8d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c1eda0c198c3d8d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c1eda0c198c3d8d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c1eda0c198c3d8d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c1eda0c198c3d8d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c1eda0c198c3d8d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c1eda0c198c3d8d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c1eda0c198c3d8d5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c1eda0c198c3d8d5)]
    #[bench::space_run(args = (8usize), setup = setup_native_c1eda0c198c3d8d5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c1eda0c198c3d8d5)]
    #[bench::alternating(args = (10usize), setup = setup_native_c1eda0c198c3d8d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c1eda0c198c3d8d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c1eda0c198c3d8d5)]
    fn native_c1eda0c198c3d8d5(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c1eda0c198c3d8d5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c1eda0c198c3d8d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C1EDA0C198C3D8D5,
        GROUP_NAME,
        "count_rust_method_s_s_gettorrents_c1eda0c198c3d8d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c1eda0c198c3d8d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c1eda0c198c3d8d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c1eda0c198c3d8d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c1eda0c198c3d8d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c1eda0c198c3d8d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c1eda0c198c3d8d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c1eda0c198c3d8d5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c1eda0c198c3d8d5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c1eda0c198c3d8d5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c1eda0c198c3d8d5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c1eda0c198c3d8d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c1eda0c198c3d8d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c1eda0c198c3d8d5)]
    fn rust_c1eda0c198c3d8d5(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c1eda0c198c3d8d5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c1eda0c198c3d8d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C1EDA0C198C3D8D5,
        GROUP_NAME,
        "count_rust_method_s_s_gettorrents_c1eda0c198c3d8d5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c1eda0c198c3d8d5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c1eda0c198c3d8d5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c1eda0c198c3d8d5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c1eda0c198c3d8d5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c1eda0c198c3d8d5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c1eda0c198c3d8d5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c1eda0c198c3d8d5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c1eda0c198c3d8d5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c1eda0c198c3d8d5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c1eda0c198c3d8d5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c1eda0c198c3d8d5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c1eda0c198c3d8d5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c1eda0c198c3d8d5)]
    fn reference_c1eda0c198c3d8d5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c1eda0c198c3d8d5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_57b8748e76d84db4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_57B8748E76D84DB4,
        GROUP_NAME,
        "count_dotnet_s_d_d_57b8748e76d84db4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_57b8748e76d84db4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_57b8748e76d84db4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_57b8748e76d84db4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_57b8748e76d84db4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_57b8748e76d84db4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_57b8748e76d84db4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_57b8748e76d84db4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_57b8748e76d84db4)]
    #[bench::space_run(args = (8usize), setup = setup_native_57b8748e76d84db4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_57b8748e76d84db4)]
    #[bench::alternating(args = (10usize), setup = setup_native_57b8748e76d84db4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_57b8748e76d84db4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_57b8748e76d84db4)]
    fn native_57b8748e76d84db4(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_57b8748e76d84db4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_57b8748e76d84db4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_57B8748E76D84DB4, GROUP_NAME, "count_rust_s_d_d_57b8748e76d84db4")]
    #[bench::empty(args = (0usize), setup = setup_rust_57b8748e76d84db4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_57b8748e76d84db4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_57b8748e76d84db4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_57b8748e76d84db4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_57b8748e76d84db4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_57b8748e76d84db4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_57b8748e76d84db4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_57b8748e76d84db4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_57b8748e76d84db4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_57b8748e76d84db4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_57b8748e76d84db4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_57b8748e76d84db4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_57b8748e76d84db4)]
    fn rust_57b8748e76d84db4(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_57b8748e76d84db4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_57b8748e76d84db4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_57B8748E76D84DB4,
        GROUP_NAME,
        "count_rust_s_d_d_57b8748e76d84db4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_57b8748e76d84db4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_57b8748e76d84db4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_57b8748e76d84db4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_57b8748e76d84db4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_57b8748e76d84db4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_57b8748e76d84db4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_57b8748e76d84db4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_57b8748e76d84db4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_57b8748e76d84db4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_57b8748e76d84db4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_57b8748e76d84db4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_57b8748e76d84db4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_57b8748e76d84db4)]
    fn reference_57b8748e76d84db4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_57b8748e76d84db4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3288330c59c07f6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3288330C59C07F6A,
        GROUP_NAME,
        "count_dotnet_s_followingletter_w_3288330c59c07f6a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3288330c59c07f6a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3288330c59c07f6a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3288330c59c07f6a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3288330c59c07f6a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3288330c59c07f6a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3288330c59c07f6a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3288330c59c07f6a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3288330c59c07f6a)]
    #[bench::space_run(args = (8usize), setup = setup_native_3288330c59c07f6a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3288330c59c07f6a)]
    #[bench::alternating(args = (10usize), setup = setup_native_3288330c59c07f6a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3288330c59c07f6a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3288330c59c07f6a)]
    fn native_3288330c59c07f6a(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3288330c59c07f6a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3288330c59c07f6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3288330C59C07F6A,
        GROUP_NAME,
        "count_rust_s_followingletter_w_3288330c59c07f6a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3288330c59c07f6a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3288330c59c07f6a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3288330c59c07f6a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3288330c59c07f6a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3288330c59c07f6a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3288330c59c07f6a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3288330c59c07f6a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3288330c59c07f6a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3288330c59c07f6a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3288330c59c07f6a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3288330c59c07f6a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3288330c59c07f6a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3288330c59c07f6a)]
    fn rust_3288330c59c07f6a(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3288330c59c07f6a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3288330c59c07f6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3288330C59C07F6A,
        GROUP_NAME,
        "count_rust_s_followingletter_w_3288330c59c07f6a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3288330c59c07f6a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3288330c59c07f6a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3288330c59c07f6a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3288330c59c07f6a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3288330c59c07f6a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3288330c59c07f6a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3288330c59c07f6a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3288330c59c07f6a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3288330c59c07f6a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3288330c59c07f6a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3288330c59c07f6a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3288330c59c07f6a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3288330c59c07f6a)]
    fn reference_3288330c59c07f6a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3288330c59c07f6a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8a02bf641ab5d881(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8A02BF641AB5D881,
        GROUP_NAME,
        "count_dotnet_posted_d_1_2_8a02bf641ab5d881"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8a02bf641ab5d881)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8a02bf641ab5d881)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8a02bf641ab5d881)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8a02bf641ab5d881)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8a02bf641ab5d881)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8a02bf641ab5d881)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8a02bf641ab5d881)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8a02bf641ab5d881)]
    #[bench::space_run(args = (8usize), setup = setup_native_8a02bf641ab5d881)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8a02bf641ab5d881)]
    #[bench::alternating(args = (10usize), setup = setup_native_8a02bf641ab5d881)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8a02bf641ab5d881)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8a02bf641ab5d881)]
    fn native_8a02bf641ab5d881(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8a02bf641ab5d881"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8a02bf641ab5d881(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8A02BF641AB5D881,
        GROUP_NAME,
        "count_rust_posted_d_1_2_8a02bf641ab5d881"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8a02bf641ab5d881)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8a02bf641ab5d881)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8a02bf641ab5d881)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8a02bf641ab5d881)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8a02bf641ab5d881)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8a02bf641ab5d881)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8a02bf641ab5d881)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8a02bf641ab5d881)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8a02bf641ab5d881)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8a02bf641ab5d881)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8a02bf641ab5d881)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8a02bf641ab5d881)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8a02bf641ab5d881)]
    fn rust_8a02bf641ab5d881(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8a02bf641ab5d881"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8a02bf641ab5d881(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8A02BF641AB5D881,
        GROUP_NAME,
        "count_rust_posted_d_1_2_8a02bf641ab5d881"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8a02bf641ab5d881)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8a02bf641ab5d881)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8a02bf641ab5d881)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8a02bf641ab5d881)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8a02bf641ab5d881)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8a02bf641ab5d881)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8a02bf641ab5d881)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8a02bf641ab5d881)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8a02bf641ab5d881)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8a02bf641ab5d881)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8a02bf641ab5d881)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8a02bf641ab5d881)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8a02bf641ab5d881)]
    fn reference_8a02bf641ab5d881(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8a02bf641ab5d881"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6326d146c959fbc9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6326D146C959FBC9,
        GROUP_NAME,
        "count_dotnet_duration_duration_d_2_6326d146c959fbc9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6326d146c959fbc9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6326d146c959fbc9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6326d146c959fbc9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6326d146c959fbc9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6326d146c959fbc9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6326d146c959fbc9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6326d146c959fbc9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6326d146c959fbc9)]
    #[bench::space_run(args = (8usize), setup = setup_native_6326d146c959fbc9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6326d146c959fbc9)]
    #[bench::alternating(args = (10usize), setup = setup_native_6326d146c959fbc9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6326d146c959fbc9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6326d146c959fbc9)]
    fn native_6326d146c959fbc9(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6326d146c959fbc9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6326d146c959fbc9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6326D146C959FBC9,
        GROUP_NAME,
        "count_rust_duration_duration_d_2_6326d146c959fbc9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6326d146c959fbc9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6326d146c959fbc9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6326d146c959fbc9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6326d146c959fbc9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6326d146c959fbc9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6326d146c959fbc9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6326d146c959fbc9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6326d146c959fbc9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6326d146c959fbc9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6326d146c959fbc9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6326d146c959fbc9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6326d146c959fbc9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6326d146c959fbc9)]
    fn rust_6326d146c959fbc9(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6326d146c959fbc9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6326d146c959fbc9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6326D146C959FBC9,
        GROUP_NAME,
        "count_rust_duration_duration_d_2_6326d146c959fbc9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6326d146c959fbc9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6326d146c959fbc9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6326d146c959fbc9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6326d146c959fbc9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6326d146c959fbc9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6326d146c959fbc9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6326d146c959fbc9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6326d146c959fbc9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6326d146c959fbc9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6326d146c959fbc9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6326d146c959fbc9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6326d146c959fbc9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6326d146c959fbc9)]
    fn reference_6326d146c959fbc9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6326d146c959fbc9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f9683ab5bcb3bf8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F9683AB5BCB3BF8B,
        GROUP_NAME,
        "count_dotnet_cn_f9683ab5bcb3bf8b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f9683ab5bcb3bf8b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f9683ab5bcb3bf8b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f9683ab5bcb3bf8b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f9683ab5bcb3bf8b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f9683ab5bcb3bf8b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f9683ab5bcb3bf8b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f9683ab5bcb3bf8b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f9683ab5bcb3bf8b)]
    #[bench::space_run(args = (8usize), setup = setup_native_f9683ab5bcb3bf8b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f9683ab5bcb3bf8b)]
    #[bench::alternating(args = (10usize), setup = setup_native_f9683ab5bcb3bf8b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f9683ab5bcb3bf8b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f9683ab5bcb3bf8b)]
    fn native_f9683ab5bcb3bf8b(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f9683ab5bcb3bf8b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f9683ab5bcb3bf8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F9683AB5BCB3BF8B, GROUP_NAME, "count_rust_cn_f9683ab5bcb3bf8b")]
    #[bench::empty(args = (0usize), setup = setup_rust_f9683ab5bcb3bf8b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f9683ab5bcb3bf8b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f9683ab5bcb3bf8b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f9683ab5bcb3bf8b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f9683ab5bcb3bf8b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f9683ab5bcb3bf8b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f9683ab5bcb3bf8b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f9683ab5bcb3bf8b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f9683ab5bcb3bf8b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f9683ab5bcb3bf8b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f9683ab5bcb3bf8b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f9683ab5bcb3bf8b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f9683ab5bcb3bf8b)]
    fn rust_f9683ab5bcb3bf8b(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f9683ab5bcb3bf8b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f9683ab5bcb3bf8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F9683AB5BCB3BF8B,
        GROUP_NAME,
        "count_rust_cn_f9683ab5bcb3bf8b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f9683ab5bcb3bf8b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f9683ab5bcb3bf8b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f9683ab5bcb3bf8b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f9683ab5bcb3bf8b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f9683ab5bcb3bf8b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f9683ab5bcb3bf8b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f9683ab5bcb3bf8b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f9683ab5bcb3bf8b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f9683ab5bcb3bf8b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f9683ab5bcb3bf8b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f9683ab5bcb3bf8b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f9683ab5bcb3bf8b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f9683ab5bcb3bf8b)]
    fn reference_f9683ab5bcb3bf8b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f9683ab5bcb3bf8b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cb5ae1975e880923(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CB5AE1975E880923, GROUP_NAME, "count_rust_hero_cb5ae1975e880923")]
    #[bench::empty(args = (0usize), setup = setup_rust_cb5ae1975e880923)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cb5ae1975e880923)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cb5ae1975e880923)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cb5ae1975e880923)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cb5ae1975e880923)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cb5ae1975e880923)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cb5ae1975e880923)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cb5ae1975e880923)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cb5ae1975e880923)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cb5ae1975e880923)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cb5ae1975e880923)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cb5ae1975e880923)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cb5ae1975e880923)]
    fn rust_cb5ae1975e880923(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cb5ae1975e880923"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cb5ae1975e880923(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CB5AE1975E880923,
        GROUP_NAME,
        "count_rust_hero_cb5ae1975e880923"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cb5ae1975e880923)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cb5ae1975e880923)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cb5ae1975e880923)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cb5ae1975e880923)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cb5ae1975e880923)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cb5ae1975e880923)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cb5ae1975e880923)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cb5ae1975e880923)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cb5ae1975e880923)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cb5ae1975e880923)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cb5ae1975e880923)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cb5ae1975e880923)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cb5ae1975e880923)]
    fn reference_cb5ae1975e880923(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cb5ae1975e880923"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5293d1378c4ecf57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5293D1378C4ECF57,
        GROUP_NAME,
        "count_dotnet_microsoft_visual_studio_solu_5293d1378c4ecf57"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5293d1378c4ecf57)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5293d1378c4ecf57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5293d1378c4ecf57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5293d1378c4ecf57)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5293d1378c4ecf57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5293d1378c4ecf57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5293d1378c4ecf57)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5293d1378c4ecf57)]
    #[bench::space_run(args = (8usize), setup = setup_native_5293d1378c4ecf57)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5293d1378c4ecf57)]
    #[bench::alternating(args = (10usize), setup = setup_native_5293d1378c4ecf57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5293d1378c4ecf57)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5293d1378c4ecf57)]
    fn native_5293d1378c4ecf57(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5293d1378c4ecf57"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5293d1378c4ecf57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5293D1378C4ECF57,
        GROUP_NAME,
        "count_rust_microsoft_visual_studio_solu_5293d1378c4ecf57"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5293d1378c4ecf57)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5293d1378c4ecf57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5293d1378c4ecf57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5293d1378c4ecf57)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5293d1378c4ecf57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5293d1378c4ecf57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5293d1378c4ecf57)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5293d1378c4ecf57)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5293d1378c4ecf57)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5293d1378c4ecf57)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5293d1378c4ecf57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5293d1378c4ecf57)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5293d1378c4ecf57)]
    fn rust_5293d1378c4ecf57(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5293d1378c4ecf57"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5293d1378c4ecf57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5293D1378C4ECF57,
        GROUP_NAME,
        "count_rust_microsoft_visual_studio_solu_5293d1378c4ecf57"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5293d1378c4ecf57)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5293d1378c4ecf57)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5293d1378c4ecf57)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5293d1378c4ecf57)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5293d1378c4ecf57)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5293d1378c4ecf57)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5293d1378c4ecf57)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5293d1378c4ecf57)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5293d1378c4ecf57)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5293d1378c4ecf57)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5293d1378c4ecf57)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5293d1378c4ecf57)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5293d1378c4ecf57)]
    fn reference_5293d1378c4ecf57(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5293d1378c4ecf57"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a0d33fc29cff735c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A0D33FC29CFF735C,
        GROUP_NAME,
        "count_rust_open_your_browser_on_a0d33fc29cff735c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a0d33fc29cff735c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a0d33fc29cff735c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a0d33fc29cff735c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a0d33fc29cff735c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a0d33fc29cff735c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a0d33fc29cff735c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a0d33fc29cff735c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a0d33fc29cff735c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a0d33fc29cff735c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a0d33fc29cff735c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a0d33fc29cff735c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a0d33fc29cff735c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a0d33fc29cff735c)]
    fn rust_a0d33fc29cff735c(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a0d33fc29cff735c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a0d33fc29cff735c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A0D33FC29CFF735C,
        GROUP_NAME,
        "count_rust_open_your_browser_on_a0d33fc29cff735c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a0d33fc29cff735c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a0d33fc29cff735c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a0d33fc29cff735c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a0d33fc29cff735c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a0d33fc29cff735c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a0d33fc29cff735c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a0d33fc29cff735c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a0d33fc29cff735c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a0d33fc29cff735c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a0d33fc29cff735c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a0d33fc29cff735c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a0d33fc29cff735c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a0d33fc29cff735c)]
    fn reference_a0d33fc29cff735c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a0d33fc29cff735c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c389cf009b4c689c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C389CF009B4C689C, GROUP_NAME, "count_rust_href_c389cf009b4c689c")]
    #[bench::empty(args = (0usize), setup = setup_rust_c389cf009b4c689c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c389cf009b4c689c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c389cf009b4c689c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c389cf009b4c689c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c389cf009b4c689c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c389cf009b4c689c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c389cf009b4c689c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c389cf009b4c689c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c389cf009b4c689c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c389cf009b4c689c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c389cf009b4c689c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c389cf009b4c689c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c389cf009b4c689c)]
    fn rust_c389cf009b4c689c(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c389cf009b4c689c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c389cf009b4c689c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C389CF009B4C689C,
        GROUP_NAME,
        "count_rust_href_c389cf009b4c689c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c389cf009b4c689c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c389cf009b4c689c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c389cf009b4c689c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c389cf009b4c689c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c389cf009b4c689c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c389cf009b4c689c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c389cf009b4c689c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c389cf009b4c689c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c389cf009b4c689c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c389cf009b4c689c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c389cf009b4c689c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c389cf009b4c689c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c389cf009b4c689c)]
    fn reference_c389cf009b4c689c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c389cf009b4c689c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fc7eba94ca0b78b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FC7EBA94CA0B78B0,
        GROUP_NAME,
        "count_rust_gettorrents_secret_fc7eba94ca0b78b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fc7eba94ca0b78b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fc7eba94ca0b78b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fc7eba94ca0b78b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fc7eba94ca0b78b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fc7eba94ca0b78b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fc7eba94ca0b78b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fc7eba94ca0b78b0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fc7eba94ca0b78b0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fc7eba94ca0b78b0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fc7eba94ca0b78b0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fc7eba94ca0b78b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fc7eba94ca0b78b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fc7eba94ca0b78b0)]
    fn rust_fc7eba94ca0b78b0(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fc7eba94ca0b78b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fc7eba94ca0b78b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FC7EBA94CA0B78B0,
        GROUP_NAME,
        "count_rust_gettorrents_secret_fc7eba94ca0b78b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fc7eba94ca0b78b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fc7eba94ca0b78b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fc7eba94ca0b78b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fc7eba94ca0b78b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fc7eba94ca0b78b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fc7eba94ca0b78b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fc7eba94ca0b78b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fc7eba94ca0b78b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fc7eba94ca0b78b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fc7eba94ca0b78b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fc7eba94ca0b78b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fc7eba94ca0b78b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fc7eba94ca0b78b0)]
    fn reference_fc7eba94ca0b78b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fc7eba94ca0b78b0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_82a33d447e626935(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_82A33D447E626935,
        GROUP_NAME,
        "count_dotnet_playepisode_id_d_season_82a33d447e626935"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_82a33d447e626935)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_82a33d447e626935)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_82a33d447e626935)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_82a33d447e626935)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_82a33d447e626935)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_82a33d447e626935)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_82a33d447e626935)]
    #[bench::zero_run(args = (7usize), setup = setup_native_82a33d447e626935)]
    #[bench::space_run(args = (8usize), setup = setup_native_82a33d447e626935)]
    #[bench::newline_run(args = (9usize), setup = setup_native_82a33d447e626935)]
    #[bench::alternating(args = (10usize), setup = setup_native_82a33d447e626935)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_82a33d447e626935)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_82a33d447e626935)]
    fn native_82a33d447e626935(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_82a33d447e626935"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_82a33d447e626935(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_82A33D447E626935,
        GROUP_NAME,
        "count_rust_playepisode_id_d_season_82a33d447e626935"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_82a33d447e626935)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_82a33d447e626935)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_82a33d447e626935)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_82a33d447e626935)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_82a33d447e626935)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_82a33d447e626935)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_82a33d447e626935)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_82a33d447e626935)]
    #[bench::space_run(args = (8usize), setup = setup_rust_82a33d447e626935)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_82a33d447e626935)]
    #[bench::alternating(args = (10usize), setup = setup_rust_82a33d447e626935)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_82a33d447e626935)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_82a33d447e626935)]
    fn rust_82a33d447e626935(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_82a33d447e626935"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_82a33d447e626935(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_82A33D447E626935,
        GROUP_NAME,
        "count_rust_playepisode_id_d_season_82a33d447e626935"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_82a33d447e626935)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_82a33d447e626935)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_82a33d447e626935)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_82a33d447e626935)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_82a33d447e626935)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_82a33d447e626935)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_82a33d447e626935)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_82a33d447e626935)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_82a33d447e626935)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_82a33d447e626935)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_82a33d447e626935)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_82a33d447e626935)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_82a33d447e626935)]
    fn reference_82a33d447e626935(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_82a33d447e626935"
        );
        std::hint::black_box(result)
    }
    fn setup_native_09d7713a1b74ff81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_09D7713A1B74FF81,
        GROUP_NAME,
        "count_dotnet_localhost_d_09d7713a1b74ff81"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_09d7713a1b74ff81)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_09d7713a1b74ff81)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_09d7713a1b74ff81)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_09d7713a1b74ff81)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_09d7713a1b74ff81)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_09d7713a1b74ff81)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_09d7713a1b74ff81)]
    #[bench::zero_run(args = (7usize), setup = setup_native_09d7713a1b74ff81)]
    #[bench::space_run(args = (8usize), setup = setup_native_09d7713a1b74ff81)]
    #[bench::newline_run(args = (9usize), setup = setup_native_09d7713a1b74ff81)]
    #[bench::alternating(args = (10usize), setup = setup_native_09d7713a1b74ff81)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_09d7713a1b74ff81)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_09d7713a1b74ff81)]
    fn native_09d7713a1b74ff81(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_09d7713a1b74ff81"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09d7713a1b74ff81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_09D7713A1B74FF81,
        GROUP_NAME,
        "count_rust_localhost_d_09d7713a1b74ff81"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_09d7713a1b74ff81)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09d7713a1b74ff81)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09d7713a1b74ff81)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09d7713a1b74ff81)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09d7713a1b74ff81)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09d7713a1b74ff81)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09d7713a1b74ff81)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09d7713a1b74ff81)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09d7713a1b74ff81)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09d7713a1b74ff81)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09d7713a1b74ff81)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09d7713a1b74ff81)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09d7713a1b74ff81)]
    fn rust_09d7713a1b74ff81(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09d7713a1b74ff81"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09d7713a1b74ff81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09D7713A1B74FF81,
        GROUP_NAME,
        "count_rust_localhost_d_09d7713a1b74ff81"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09d7713a1b74ff81)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09d7713a1b74ff81)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09d7713a1b74ff81)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09d7713a1b74ff81)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09d7713a1b74ff81)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09d7713a1b74ff81)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09d7713a1b74ff81)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09d7713a1b74ff81)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09d7713a1b74ff81)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09d7713a1b74ff81)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09d7713a1b74ff81)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09d7713a1b74ff81)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09d7713a1b74ff81)]
    fn reference_09d7713a1b74ff81(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09d7713a1b74ff81"
        );
        std::hint::black_box(result)
    }
    fn setup_native_012afcf49e51b67a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_012AFCF49E51B67A,
        GROUP_NAME,
        "count_dotnet_idx_d_012afcf49e51b67a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_012afcf49e51b67a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_012afcf49e51b67a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_012afcf49e51b67a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_012afcf49e51b67a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_012afcf49e51b67a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_012afcf49e51b67a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_012afcf49e51b67a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_012afcf49e51b67a)]
    #[bench::space_run(args = (8usize), setup = setup_native_012afcf49e51b67a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_012afcf49e51b67a)]
    #[bench::alternating(args = (10usize), setup = setup_native_012afcf49e51b67a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_012afcf49e51b67a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_012afcf49e51b67a)]
    fn native_012afcf49e51b67a(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_012afcf49e51b67a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_012afcf49e51b67a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_012AFCF49E51B67A, GROUP_NAME, "count_rust_idx_d_012afcf49e51b67a")]
    #[bench::empty(args = (0usize), setup = setup_rust_012afcf49e51b67a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_012afcf49e51b67a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_012afcf49e51b67a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_012afcf49e51b67a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_012afcf49e51b67a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_012afcf49e51b67a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_012afcf49e51b67a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_012afcf49e51b67a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_012afcf49e51b67a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_012afcf49e51b67a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_012afcf49e51b67a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_012afcf49e51b67a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_012afcf49e51b67a)]
    fn rust_012afcf49e51b67a(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_012afcf49e51b67a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_012afcf49e51b67a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_012AFCF49E51B67A,
        GROUP_NAME,
        "count_rust_idx_d_012afcf49e51b67a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_012afcf49e51b67a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_012afcf49e51b67a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_012afcf49e51b67a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_012afcf49e51b67a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_012afcf49e51b67a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_012afcf49e51b67a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_012afcf49e51b67a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_012afcf49e51b67a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_012afcf49e51b67a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_012afcf49e51b67a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_012afcf49e51b67a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_012afcf49e51b67a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_012afcf49e51b67a)]
    fn reference_012afcf49e51b67a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_012afcf49e51b67a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0f73a5fbee7e3fb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0F73A5FBEE7E3FB2,
        GROUP_NAME,
        "count_dotnet_xl_size_d_0f73a5fbee7e3fb2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0f73a5fbee7e3fb2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0f73a5fbee7e3fb2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0f73a5fbee7e3fb2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0f73a5fbee7e3fb2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0f73a5fbee7e3fb2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0f73a5fbee7e3fb2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0f73a5fbee7e3fb2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0f73a5fbee7e3fb2)]
    #[bench::space_run(args = (8usize), setup = setup_native_0f73a5fbee7e3fb2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0f73a5fbee7e3fb2)]
    #[bench::alternating(args = (10usize), setup = setup_native_0f73a5fbee7e3fb2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0f73a5fbee7e3fb2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0f73a5fbee7e3fb2)]
    fn native_0f73a5fbee7e3fb2(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0f73a5fbee7e3fb2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0f73a5fbee7e3fb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0F73A5FBEE7E3FB2,
        GROUP_NAME,
        "count_rust_xl_size_d_0f73a5fbee7e3fb2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0f73a5fbee7e3fb2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0f73a5fbee7e3fb2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0f73a5fbee7e3fb2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0f73a5fbee7e3fb2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0f73a5fbee7e3fb2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0f73a5fbee7e3fb2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0f73a5fbee7e3fb2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0f73a5fbee7e3fb2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0f73a5fbee7e3fb2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0f73a5fbee7e3fb2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0f73a5fbee7e3fb2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0f73a5fbee7e3fb2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0f73a5fbee7e3fb2)]
    fn rust_0f73a5fbee7e3fb2(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0f73a5fbee7e3fb2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f73a5fbee7e3fb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F73A5FBEE7E3FB2,
        GROUP_NAME,
        "count_rust_xl_size_d_0f73a5fbee7e3fb2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f73a5fbee7e3fb2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f73a5fbee7e3fb2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f73a5fbee7e3fb2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f73a5fbee7e3fb2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f73a5fbee7e3fb2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f73a5fbee7e3fb2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f73a5fbee7e3fb2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f73a5fbee7e3fb2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f73a5fbee7e3fb2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f73a5fbee7e3fb2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f73a5fbee7e3fb2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f73a5fbee7e3fb2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f73a5fbee7e3fb2)]
    fn reference_0f73a5fbee7e3fb2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f73a5fbee7e3fb2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_19a8e72bd51567a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_19A8E72BD51567A0,
        GROUP_NAME,
        "count_dotnet_e_d_19a8e72bd51567a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_19a8e72bd51567a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_19a8e72bd51567a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_19a8e72bd51567a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_19a8e72bd51567a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_19a8e72bd51567a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_19a8e72bd51567a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_19a8e72bd51567a0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_19a8e72bd51567a0)]
    #[bench::space_run(args = (8usize), setup = setup_native_19a8e72bd51567a0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_19a8e72bd51567a0)]
    #[bench::alternating(args = (10usize), setup = setup_native_19a8e72bd51567a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_19a8e72bd51567a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_19a8e72bd51567a0)]
    fn native_19a8e72bd51567a0(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_19a8e72bd51567a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_19a8e72bd51567a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_19A8E72BD51567A0, GROUP_NAME, "count_rust_e_d_19a8e72bd51567a0")]
    #[bench::empty(args = (0usize), setup = setup_rust_19a8e72bd51567a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_19a8e72bd51567a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_19a8e72bd51567a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_19a8e72bd51567a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_19a8e72bd51567a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_19a8e72bd51567a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_19a8e72bd51567a0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_19a8e72bd51567a0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_19a8e72bd51567a0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_19a8e72bd51567a0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_19a8e72bd51567a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_19a8e72bd51567a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_19a8e72bd51567a0)]
    fn rust_19a8e72bd51567a0(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_19a8e72bd51567a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_19a8e72bd51567a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_19A8E72BD51567A0,
        GROUP_NAME,
        "count_rust_e_d_19a8e72bd51567a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_19a8e72bd51567a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_19a8e72bd51567a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_19a8e72bd51567a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_19a8e72bd51567a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_19a8e72bd51567a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_19a8e72bd51567a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_19a8e72bd51567a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_19a8e72bd51567a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_19a8e72bd51567a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_19a8e72bd51567a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_19a8e72bd51567a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_19a8e72bd51567a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_19a8e72bd51567a0)]
    fn reference_19a8e72bd51567a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_19a8e72bd51567a0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3ca31167ae834c8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3CA31167AE834C8E,
        GROUP_NAME,
        "count_dotnet_temporada_d_3ca31167ae834c8e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3ca31167ae834c8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3ca31167ae834c8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3ca31167ae834c8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3ca31167ae834c8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3ca31167ae834c8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3ca31167ae834c8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3ca31167ae834c8e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3ca31167ae834c8e)]
    #[bench::space_run(args = (8usize), setup = setup_native_3ca31167ae834c8e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3ca31167ae834c8e)]
    #[bench::alternating(args = (10usize), setup = setup_native_3ca31167ae834c8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3ca31167ae834c8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3ca31167ae834c8e)]
    fn native_3ca31167ae834c8e(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3ca31167ae834c8e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3ca31167ae834c8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3CA31167AE834C8E,
        GROUP_NAME,
        "count_rust_temporada_d_3ca31167ae834c8e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3ca31167ae834c8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3ca31167ae834c8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3ca31167ae834c8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3ca31167ae834c8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3ca31167ae834c8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3ca31167ae834c8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3ca31167ae834c8e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3ca31167ae834c8e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3ca31167ae834c8e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3ca31167ae834c8e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3ca31167ae834c8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3ca31167ae834c8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3ca31167ae834c8e)]
    fn rust_3ca31167ae834c8e(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3ca31167ae834c8e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3ca31167ae834c8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3CA31167AE834C8E,
        GROUP_NAME,
        "count_rust_temporada_d_3ca31167ae834c8e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3ca31167ae834c8e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3ca31167ae834c8e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3ca31167ae834c8e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3ca31167ae834c8e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3ca31167ae834c8e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3ca31167ae834c8e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3ca31167ae834c8e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3ca31167ae834c8e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3ca31167ae834c8e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3ca31167ae834c8e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3ca31167ae834c8e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3ca31167ae834c8e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3ca31167ae834c8e)]
    fn reference_3ca31167ae834c8e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3ca31167ae834c8e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_567536f0b26f3383(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_567536F0B26F3383,
        GROUP_NAME,
        "count_rust_images_1_567536f0b26f3383"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_567536f0b26f3383)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_567536f0b26f3383)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_567536f0b26f3383)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_567536f0b26f3383)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_567536f0b26f3383)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_567536f0b26f3383)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_567536f0b26f3383)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_567536f0b26f3383)]
    #[bench::space_run(args = (8usize), setup = setup_rust_567536f0b26f3383)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_567536f0b26f3383)]
    #[bench::alternating(args = (10usize), setup = setup_rust_567536f0b26f3383)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_567536f0b26f3383)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_567536f0b26f3383)]
    fn rust_567536f0b26f3383(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_567536f0b26f3383"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_567536f0b26f3383(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_567536F0B26F3383,
        GROUP_NAME,
        "count_rust_images_1_567536f0b26f3383"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_567536f0b26f3383)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_567536f0b26f3383)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_567536f0b26f3383)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_567536f0b26f3383)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_567536f0b26f3383)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_567536f0b26f3383)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_567536f0b26f3383)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_567536f0b26f3383)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_567536f0b26f3383)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_567536f0b26f3383)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_567536f0b26f3383)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_567536f0b26f3383)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_567536f0b26f3383)]
    fn reference_567536f0b26f3383(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_567536f0b26f3383"
        );
        std::hint::black_box(result)
    }
    fn setup_native_621d18734245e4a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_621D18734245E4A4,
        GROUP_NAME,
        "count_dotnet_subscriptions_w_1_621d18734245e4a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_621d18734245e4a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_621d18734245e4a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_621d18734245e4a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_621d18734245e4a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_621d18734245e4a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_621d18734245e4a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_621d18734245e4a4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_621d18734245e4a4)]
    #[bench::space_run(args = (8usize), setup = setup_native_621d18734245e4a4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_621d18734245e4a4)]
    #[bench::alternating(args = (10usize), setup = setup_native_621d18734245e4a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_621d18734245e4a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_621d18734245e4a4)]
    fn native_621d18734245e4a4(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_621d18734245e4a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_621d18734245e4a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_621D18734245E4A4,
        GROUP_NAME,
        "count_rust_subscriptions_w_1_621d18734245e4a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_621d18734245e4a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_621d18734245e4a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_621d18734245e4a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_621d18734245e4a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_621d18734245e4a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_621d18734245e4a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_621d18734245e4a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_621d18734245e4a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_621d18734245e4a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_621d18734245e4a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_621d18734245e4a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_621d18734245e4a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_621d18734245e4a4)]
    fn rust_621d18734245e4a4(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_621d18734245e4a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_621d18734245e4a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_621D18734245E4A4,
        GROUP_NAME,
        "count_rust_subscriptions_w_1_621d18734245e4a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_621d18734245e4a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_621d18734245e4a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_621d18734245e4a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_621d18734245e4a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_621d18734245e4a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_621d18734245e4a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_621d18734245e4a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_621d18734245e4a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_621d18734245e4a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_621d18734245e4a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_621d18734245e4a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_621d18734245e4a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_621d18734245e4a4)]
    fn reference_621d18734245e4a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_621d18734245e4a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_662a529973d9faf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_662A529973D9FAF6,
        GROUP_NAME,
        "count_rust_virtualmachines_1_662a529973d9faf6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_662a529973d9faf6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_662a529973d9faf6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_662a529973d9faf6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_662a529973d9faf6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_662a529973d9faf6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_662a529973d9faf6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_662a529973d9faf6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_662a529973d9faf6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_662a529973d9faf6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_662a529973d9faf6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_662a529973d9faf6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_662a529973d9faf6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_662a529973d9faf6)]
    fn rust_662a529973d9faf6(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_662a529973d9faf6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_662a529973d9faf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_662A529973D9FAF6,
        GROUP_NAME,
        "count_rust_virtualmachines_1_662a529973d9faf6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_662a529973d9faf6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_662a529973d9faf6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_662a529973d9faf6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_662a529973d9faf6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_662a529973d9faf6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_662a529973d9faf6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_662a529973d9faf6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_662a529973d9faf6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_662a529973d9faf6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_662a529973d9faf6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_662a529973d9faf6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_662a529973d9faf6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_662a529973d9faf6)]
    fn reference_662a529973d9faf6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_662a529973d9faf6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_76727aaeb891c3da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_76727AAEB891C3DA,
        GROUP_NAME,
        "count_rust_thought_thought_76727aaeb891c3da"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_76727aaeb891c3da)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_76727aaeb891c3da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_76727aaeb891c3da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_76727aaeb891c3da)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_76727aaeb891c3da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_76727aaeb891c3da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_76727aaeb891c3da)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_76727aaeb891c3da)]
    #[bench::space_run(args = (8usize), setup = setup_rust_76727aaeb891c3da)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_76727aaeb891c3da)]
    #[bench::alternating(args = (10usize), setup = setup_rust_76727aaeb891c3da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_76727aaeb891c3da)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_76727aaeb891c3da)]
    fn rust_76727aaeb891c3da(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_76727aaeb891c3da"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_76727aaeb891c3da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_76727AAEB891C3DA,
        GROUP_NAME,
        "count_rust_thought_thought_76727aaeb891c3da"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_76727aaeb891c3da)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_76727aaeb891c3da)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_76727aaeb891c3da)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_76727aaeb891c3da)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_76727aaeb891c3da)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_76727aaeb891c3da)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_76727aaeb891c3da)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_76727aaeb891c3da)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_76727aaeb891c3da)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_76727aaeb891c3da)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_76727aaeb891c3da)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_76727aaeb891c3da)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_76727aaeb891c3da)]
    fn reference_76727aaeb891c3da(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_76727aaeb891c3da"
        );
        std::hint::black_box(result)
    }
    fn setup_native_78a09b05133379d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_78A09B05133379D0,
        GROUP_NAME,
        "count_dotnet_charset_w_78a09b05133379d0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_78a09b05133379d0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_78a09b05133379d0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_78a09b05133379d0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_78a09b05133379d0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_78a09b05133379d0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_78a09b05133379d0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_78a09b05133379d0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_78a09b05133379d0)]
    #[bench::space_run(args = (8usize), setup = setup_native_78a09b05133379d0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_78a09b05133379d0)]
    #[bench::alternating(args = (10usize), setup = setup_native_78a09b05133379d0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_78a09b05133379d0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_78a09b05133379d0)]
    fn native_78a09b05133379d0(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_78a09b05133379d0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_78a09b05133379d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_78A09B05133379D0,
        GROUP_NAME,
        "count_rust_charset_w_78a09b05133379d0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_78a09b05133379d0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_78a09b05133379d0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_78a09b05133379d0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_78a09b05133379d0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_78a09b05133379d0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_78a09b05133379d0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_78a09b05133379d0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_78a09b05133379d0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_78a09b05133379d0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_78a09b05133379d0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_78a09b05133379d0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_78a09b05133379d0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_78a09b05133379d0)]
    fn rust_78a09b05133379d0(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_78a09b05133379d0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_78a09b05133379d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_78A09B05133379D0,
        GROUP_NAME,
        "count_rust_charset_w_78a09b05133379d0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_78a09b05133379d0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_78a09b05133379d0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_78a09b05133379d0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_78a09b05133379d0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_78a09b05133379d0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_78a09b05133379d0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_78a09b05133379d0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_78a09b05133379d0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_78a09b05133379d0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_78a09b05133379d0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_78a09b05133379d0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_78a09b05133379d0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_78a09b05133379d0)]
    fn reference_78a09b05133379d0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_78a09b05133379d0"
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
                criterion::BenchmarkId::new(NATIVE_CD6CFA94B8DB4FFC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cd6cfa94b8db4ffc(regime);
                    bencher.iter(|| native_cd6cfa94b8db4ffc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CD6CFA94B8DB4FFC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cd6cfa94b8db4ffc(regime);
                    bencher.iter(|| rust_cd6cfa94b8db4ffc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CD6CFA94B8DB4FFC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cd6cfa94b8db4ffc(regime);
                    bencher.iter(|| reference_cd6cfa94b8db4ffc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5A013B03F89EB545.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5a013b03f89eb545(regime);
                    bencher.iter(|| native_5a013b03f89eb545(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5A013B03F89EB545.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5a013b03f89eb545(regime);
                    bencher.iter(|| rust_5a013b03f89eb545(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5A013B03F89EB545.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5a013b03f89eb545(regime);
                    bencher.iter(|| reference_5a013b03f89eb545(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BBBDA1F445B91C8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bbbda1f445b91c8d(regime);
                    bencher.iter(|| rust_bbbda1f445b91c8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BBBDA1F445B91C8D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bbbda1f445b91c8d(regime);
                    bencher.iter(|| reference_bbbda1f445b91c8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FBDF192C415A9322.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fbdf192c415a9322(regime);
                    bencher.iter(|| native_fbdf192c415a9322(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FBDF192C415A9322.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fbdf192c415a9322(regime);
                    bencher.iter(|| rust_fbdf192c415a9322(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FBDF192C415A9322.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fbdf192c415a9322(regime);
                    bencher.iter(|| reference_fbdf192c415a9322(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1737555DF0523AD8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1737555df0523ad8(regime);
                    bencher.iter(|| native_1737555df0523ad8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1737555DF0523AD8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1737555df0523ad8(regime);
                    bencher.iter(|| rust_1737555df0523ad8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1737555DF0523AD8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1737555df0523ad8(regime);
                    bencher.iter(|| reference_1737555df0523ad8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_73A69F42B7F39366.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_73a69f42b7f39366(regime);
                    bencher.iter(|| native_73a69f42b7f39366(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_73A69F42B7F39366.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_73a69f42b7f39366(regime);
                    bencher.iter(|| rust_73a69f42b7f39366(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_73A69F42B7F39366.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_73a69f42b7f39366(regime);
                    bencher.iter(|| reference_73a69f42b7f39366(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_207FDA9AF10A6E17.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_207fda9af10a6e17(regime);
                    bencher.iter(|| rust_207fda9af10a6e17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_207FDA9AF10A6E17.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_207fda9af10a6e17(regime);
                    bencher.iter(|| reference_207fda9af10a6e17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2217A9F63B633044.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2217a9f63b633044(regime);
                    bencher.iter(|| rust_2217a9f63b633044(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2217A9F63B633044.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2217a9f63b633044(regime);
                    bencher.iter(|| reference_2217a9f63b633044(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6613AD1B92872C9D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6613ad1b92872c9d(regime);
                    bencher.iter(|| native_6613ad1b92872c9d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6613AD1B92872C9D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6613ad1b92872c9d(regime);
                    bencher.iter(|| rust_6613ad1b92872c9d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6613AD1B92872C9D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6613ad1b92872c9d(regime);
                    bencher.iter(|| reference_6613ad1b92872c9d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5D9C9016C1E12FD5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5d9c9016c1e12fd5(regime);
                    bencher.iter(|| rust_5d9c9016c1e12fd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5D9C9016C1E12FD5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5d9c9016c1e12fd5(regime);
                    bencher.iter(|| reference_5d9c9016c1e12fd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C1EDA0C198C3D8D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c1eda0c198c3d8d5(regime);
                    bencher.iter(|| native_c1eda0c198c3d8d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C1EDA0C198C3D8D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c1eda0c198c3d8d5(regime);
                    bencher.iter(|| rust_c1eda0c198c3d8d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C1EDA0C198C3D8D5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c1eda0c198c3d8d5(regime);
                    bencher.iter(|| reference_c1eda0c198c3d8d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_57B8748E76D84DB4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_57b8748e76d84db4(regime);
                    bencher.iter(|| native_57b8748e76d84db4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_57B8748E76D84DB4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_57b8748e76d84db4(regime);
                    bencher.iter(|| rust_57b8748e76d84db4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_57B8748E76D84DB4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_57b8748e76d84db4(regime);
                    bencher.iter(|| reference_57b8748e76d84db4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3288330C59C07F6A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3288330c59c07f6a(regime);
                    bencher.iter(|| native_3288330c59c07f6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3288330C59C07F6A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3288330c59c07f6a(regime);
                    bencher.iter(|| rust_3288330c59c07f6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3288330C59C07F6A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3288330c59c07f6a(regime);
                    bencher.iter(|| reference_3288330c59c07f6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8A02BF641AB5D881.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8a02bf641ab5d881(regime);
                    bencher.iter(|| native_8a02bf641ab5d881(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8A02BF641AB5D881.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8a02bf641ab5d881(regime);
                    bencher.iter(|| rust_8a02bf641ab5d881(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8A02BF641AB5D881.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8a02bf641ab5d881(regime);
                    bencher.iter(|| reference_8a02bf641ab5d881(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6326D146C959FBC9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6326d146c959fbc9(regime);
                    bencher.iter(|| native_6326d146c959fbc9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6326D146C959FBC9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6326d146c959fbc9(regime);
                    bencher.iter(|| rust_6326d146c959fbc9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6326D146C959FBC9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6326d146c959fbc9(regime);
                    bencher.iter(|| reference_6326d146c959fbc9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F9683AB5BCB3BF8B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f9683ab5bcb3bf8b(regime);
                    bencher.iter(|| native_f9683ab5bcb3bf8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F9683AB5BCB3BF8B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f9683ab5bcb3bf8b(regime);
                    bencher.iter(|| rust_f9683ab5bcb3bf8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F9683AB5BCB3BF8B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f9683ab5bcb3bf8b(regime);
                    bencher.iter(|| reference_f9683ab5bcb3bf8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CB5AE1975E880923.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cb5ae1975e880923(regime);
                    bencher.iter(|| rust_cb5ae1975e880923(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CB5AE1975E880923.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cb5ae1975e880923(regime);
                    bencher.iter(|| reference_cb5ae1975e880923(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5293D1378C4ECF57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5293d1378c4ecf57(regime);
                    bencher.iter(|| native_5293d1378c4ecf57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5293D1378C4ECF57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5293d1378c4ecf57(regime);
                    bencher.iter(|| rust_5293d1378c4ecf57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5293D1378C4ECF57.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5293d1378c4ecf57(regime);
                    bencher.iter(|| reference_5293d1378c4ecf57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A0D33FC29CFF735C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a0d33fc29cff735c(regime);
                    bencher.iter(|| rust_a0d33fc29cff735c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A0D33FC29CFF735C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a0d33fc29cff735c(regime);
                    bencher.iter(|| reference_a0d33fc29cff735c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C389CF009B4C689C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c389cf009b4c689c(regime);
                    bencher.iter(|| rust_c389cf009b4c689c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C389CF009B4C689C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c389cf009b4c689c(regime);
                    bencher.iter(|| reference_c389cf009b4c689c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FC7EBA94CA0B78B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fc7eba94ca0b78b0(regime);
                    bencher.iter(|| rust_fc7eba94ca0b78b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FC7EBA94CA0B78B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fc7eba94ca0b78b0(regime);
                    bencher.iter(|| reference_fc7eba94ca0b78b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_82A33D447E626935.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_82a33d447e626935(regime);
                    bencher.iter(|| native_82a33d447e626935(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_82A33D447E626935.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_82a33d447e626935(regime);
                    bencher.iter(|| rust_82a33d447e626935(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_82A33D447E626935.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_82a33d447e626935(regime);
                    bencher.iter(|| reference_82a33d447e626935(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_09D7713A1B74FF81.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_09d7713a1b74ff81(regime);
                    bencher.iter(|| native_09d7713a1b74ff81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09D7713A1B74FF81.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09d7713a1b74ff81(regime);
                    bencher.iter(|| rust_09d7713a1b74ff81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09D7713A1B74FF81.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09d7713a1b74ff81(regime);
                    bencher.iter(|| reference_09d7713a1b74ff81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_012AFCF49E51B67A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_012afcf49e51b67a(regime);
                    bencher.iter(|| native_012afcf49e51b67a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_012AFCF49E51B67A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_012afcf49e51b67a(regime);
                    bencher.iter(|| rust_012afcf49e51b67a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_012AFCF49E51B67A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_012afcf49e51b67a(regime);
                    bencher.iter(|| reference_012afcf49e51b67a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0F73A5FBEE7E3FB2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0f73a5fbee7e3fb2(regime);
                    bencher.iter(|| native_0f73a5fbee7e3fb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0F73A5FBEE7E3FB2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0f73a5fbee7e3fb2(regime);
                    bencher.iter(|| rust_0f73a5fbee7e3fb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F73A5FBEE7E3FB2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f73a5fbee7e3fb2(regime);
                    bencher.iter(|| reference_0f73a5fbee7e3fb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_19A8E72BD51567A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_19a8e72bd51567a0(regime);
                    bencher.iter(|| native_19a8e72bd51567a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_19A8E72BD51567A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_19a8e72bd51567a0(regime);
                    bencher.iter(|| rust_19a8e72bd51567a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_19A8E72BD51567A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_19a8e72bd51567a0(regime);
                    bencher.iter(|| reference_19a8e72bd51567a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3CA31167AE834C8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3ca31167ae834c8e(regime);
                    bencher.iter(|| native_3ca31167ae834c8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3CA31167AE834C8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3ca31167ae834c8e(regime);
                    bencher.iter(|| rust_3ca31167ae834c8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3CA31167AE834C8E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3ca31167ae834c8e(regime);
                    bencher.iter(|| reference_3ca31167ae834c8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_567536F0B26F3383.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_567536f0b26f3383(regime);
                    bencher.iter(|| rust_567536f0b26f3383(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_567536F0B26F3383.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_567536f0b26f3383(regime);
                    bencher.iter(|| reference_567536f0b26f3383(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_621D18734245E4A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_621d18734245e4a4(regime);
                    bencher.iter(|| native_621d18734245e4a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_621D18734245E4A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_621d18734245e4a4(regime);
                    bencher.iter(|| rust_621d18734245e4a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_621D18734245E4A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_621d18734245e4a4(regime);
                    bencher.iter(|| reference_621d18734245e4a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_662A529973D9FAF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_662a529973d9faf6(regime);
                    bencher.iter(|| rust_662a529973d9faf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_662A529973D9FAF6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_662a529973d9faf6(regime);
                    bencher.iter(|| reference_662a529973d9faf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_76727AAEB891C3DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_76727aaeb891c3da(regime);
                    bencher.iter(|| rust_76727aaeb891c3da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_76727AAEB891C3DA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_76727aaeb891c3da(regime);
                    bencher.iter(|| reference_76727aaeb891c3da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_78A09B05133379D0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_78a09b05133379d0(regime);
                    bencher.iter(|| native_78a09b05133379d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_78A09B05133379D0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_78a09b05133379d0(regime);
                    bencher.iter(|| rust_78a09b05133379d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_78A09B05133379D0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_78a09b05133379d0(regime);
                    bencher.iter(|| reference_78a09b05133379d0(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_CD6CFA94B8DB4FFC , RUST_CD6CFA94B8DB4FFC , REFERENCE_CD6CFA94B8DB4FFC , NATIVE_5A013B03F89EB545 , RUST_5A013B03F89EB545 , REFERENCE_5A013B03F89EB545 , RUST_BBBDA1F445B91C8D , REFERENCE_BBBDA1F445B91C8D , NATIVE_FBDF192C415A9322 , RUST_FBDF192C415A9322 , REFERENCE_FBDF192C415A9322 , NATIVE_1737555DF0523AD8 , RUST_1737555DF0523AD8 , REFERENCE_1737555DF0523AD8 , NATIVE_73A69F42B7F39366 , RUST_73A69F42B7F39366 , REFERENCE_73A69F42B7F39366 , RUST_207FDA9AF10A6E17 , REFERENCE_207FDA9AF10A6E17 , RUST_2217A9F63B633044 , REFERENCE_2217A9F63B633044 , NATIVE_6613AD1B92872C9D , RUST_6613AD1B92872C9D , REFERENCE_6613AD1B92872C9D , RUST_5D9C9016C1E12FD5 , REFERENCE_5D9C9016C1E12FD5 , NATIVE_C1EDA0C198C3D8D5 , RUST_C1EDA0C198C3D8D5 , REFERENCE_C1EDA0C198C3D8D5 , NATIVE_57B8748E76D84DB4 , RUST_57B8748E76D84DB4 , REFERENCE_57B8748E76D84DB4 , NATIVE_3288330C59C07F6A , RUST_3288330C59C07F6A , REFERENCE_3288330C59C07F6A , NATIVE_8A02BF641AB5D881 , RUST_8A02BF641AB5D881 , REFERENCE_8A02BF641AB5D881 , NATIVE_6326D146C959FBC9 , RUST_6326D146C959FBC9 , REFERENCE_6326D146C959FBC9 , NATIVE_F9683AB5BCB3BF8B , RUST_F9683AB5BCB3BF8B , REFERENCE_F9683AB5BCB3BF8B , RUST_CB5AE1975E880923 , REFERENCE_CB5AE1975E880923 , NATIVE_5293D1378C4ECF57 , RUST_5293D1378C4ECF57 , REFERENCE_5293D1378C4ECF57 , RUST_A0D33FC29CFF735C , REFERENCE_A0D33FC29CFF735C , RUST_C389CF009B4C689C , REFERENCE_C389CF009B4C689C , RUST_FC7EBA94CA0B78B0 , REFERENCE_FC7EBA94CA0B78B0 , NATIVE_82A33D447E626935 , RUST_82A33D447E626935 , REFERENCE_82A33D447E626935 , NATIVE_09D7713A1B74FF81 , RUST_09D7713A1B74FF81 , REFERENCE_09D7713A1B74FF81 , NATIVE_012AFCF49E51B67A , RUST_012AFCF49E51B67A , REFERENCE_012AFCF49E51B67A , NATIVE_0F73A5FBEE7E3FB2 , RUST_0F73A5FBEE7E3FB2 , REFERENCE_0F73A5FBEE7E3FB2 , NATIVE_19A8E72BD51567A0 , RUST_19A8E72BD51567A0 , REFERENCE_19A8E72BD51567A0 , NATIVE_3CA31167AE834C8E , RUST_3CA31167AE834C8E , REFERENCE_3CA31167AE834C8E , RUST_567536F0B26F3383 , REFERENCE_567536F0B26F3383 , NATIVE_621D18734245E4A4 , RUST_621D18734245E4A4 , REFERENCE_621D18734245E4A4 , RUST_662A529973D9FAF6 , REFERENCE_662A529973D9FAF6 , RUST_76727AAEB891C3DA , REFERENCE_76727AAEB891C3DA , NATIVE_78A09B05133379D0 , RUST_78A09B05133379D0 , REFERENCE_78A09B05133379D0] , } , } ,);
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
