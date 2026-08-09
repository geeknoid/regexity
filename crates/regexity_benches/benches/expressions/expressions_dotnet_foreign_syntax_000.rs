//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_foreign_syntax_000";
regexity::regex!(
    Native0,
    "\"(?<fileName>[^\"]+)#\\[\\.{fingerprint}\\](?<fileExtension>[^\"]+)\"",
    dialect = DotNet
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "%(?<formatSpec>.)({(?<inside>.*?)})?",
    dialect = DotNet
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "(?:/|-|--)(?:tlp|terminalloggerparameters):(?'value'.+)",
    dialect = DotNet
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "(?:/|-|--)(?:clp|consoleloggerparameters):(?'value'.+)",
    dialect = DotNet
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "(?:/|-|--)(?:v|verbosity):(?'value'\\w+)",
    dialect = DotNet
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "(?:/|-|--)(?:tl|terminallogger):(?'value'on|off|true|false|auto)",
    dialect = DotNet
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "(?:avistaz|exoticaz|cinemaz|privatehd)\\.[a-z]{2,3}/rss/download/(?<secret>[^&=]+?)/(?<secret>[^&=]+?)\\.torrent",
    dialect = DotNet
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "(?in)^(?<id>[^\\s@!~>\\<\\=]+)(?<version>.*)?",
    dialect = DotNet
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, "(?in)^(?<name>[a-z]+(-[a-z]+)*)", dialect = DotNet);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "(?in)^[a-z0-9-]+(\\.[a-z0-9-]+)*",
    dialect = DotNet
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "([(][(](?<t>[^)]+)[)])?(?<a>[^[]+)[[](?<ia>.+)[]][)]?",
    dialect = DotNet
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "(\\s+[a-zA-Z0-9_-]+)=([\"']){(\\d)}[\"']",
    dialect = DotNet
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "(Seeder)s?:\\s+(?<value>\\d+)|(?<value>\\d+)\\s+(seeder)s?",
    dialect = DotNet
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "(Leecher)s?:\\s+(?<value>\\d+)|(?<value>\\d+)\\s+(leecher)s?",
    dialect = DotNet
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "(Peer)s?:\\s+(?<value>\\d+)|(?<value>\\d+)\\s+(peer)s?",
    dialect = DotNet
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    ".+?([-_. ](?<tags>forced|foreign|default|cc|psdh|sdh))*[-_. ](?<iso_code>[a-z]{2,3})([-_. ](?<tags>forced|foreign|default|cc|psdh|sdh))*$",
    dialect = DotNet
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Native16,
    ".+?(\\.((?<tags1>forced|foreign|default|cc|psdh|sdh)|(?<iso_code>[a-z]{2,3})))*[-_. ](?<title>[^.]*)(\\.((?<tags2>forced|foreign|default|cc|psdh|sdh)|(?<iso_code>[a-z]{2,3})))*$",
    dialect = DotNet
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Native17,
    "/\\*!\\s*dotnetBootConfig\\s*\\*/\\s*{}",
    dialect = DotNet
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Native18,
    "<span class=\"htmlAttributeValue\">&quot;(?'value'.*?)&quot;</span>",
    dialect = DotNet
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Native19,
    "<title>(?'title'.*?)</title>.*?: </b>(?'description'.*?)<br>",
    dialect = DotNet
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Native20,
    "<title>(?'title'.*?)</title>.*?: </b>(?'description'.*?)<br>.*?(<b>(?'misctitle'.*?): </b>(?'misctext'.*?)<br)+.*?",
    dialect = DotNet
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Native21,
    "<title>(?'title'.*?)</title>.*?: </b>(?'description'.*?)<br>.*?(<b>(?'misctitle'.*?): </b>(?'misctext'.*?)<br)+.*?(Source File:</b>(?'file'.*?)&nbsp;&nbsp; <b>Line:</b>(?'linenumber'.*?)<br)+",
    dialect = DotNet
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Native22, "[\\W_-[·]]+", dialect = DotNet);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Native23, "[^a-z0-9\\s-_]", dialect = DotNet);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Native24, "\\$\\{(?'Capability'\\w*)\\}", dialect = DotNet);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Native25, "\\${(?<name>[^}]+)}", dialect = DotNet);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Native26, "\\%\\{(?'Capability'\\w*)\\}", dialect = DotNet);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Native27,
    "\\A\\s*\\<\\?\\s*xml.*\\?\\>\\s*\\Z",
    dialect = DotNet
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Native28,
    "\\G(\\s*(;\\s*)*(?<stylename>[^:]+?)\\s*:\\s*(?<styleval>[^;]*))*\\s*(;\\s*)*$",
    dialect = DotNet
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Native29,
    "\\G[^$%\\\\]*(?:\\.[^$%\\\\]*)*",
    dialect = DotNet
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Native30,
    "\\G\\$(?:(?<name>\\d+)|\\{(?<name>\\w+)\\})",
    dialect = DotNet
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Native31, "\\G\\%\\{(?<name>\\w+)\\}", dialect = DotNet);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 267usize,
        id: "57bd9b8c343cc084",
        pattern: "\"(?<fileName>[^\"]+)#\\[\\.{fingerprint}\\](?<fileExtension>[^\"]+)\"",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/sdk/blob/dc0c776d17d3d00a98381d32c2ed3b7f8c749823/src/StaticWebAssetsSdk/Tasks/OverrideHtmlAssetPlaceholders.cs",
        dialect: "dotnet",
        native: Some(native_count_0),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \"(?<fileName>[^\"]+)#\\[\\.{fingerprint}\\](?<fileExtension>[^\"]+)\"\n                             ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 355usize,
        id: "4d52837a7046ae6f",
        pattern: "%(?<formatSpec>.)({(?<inside>.*?)})?",
        engine: ".NET Regex",
        url: "https://github.com/fsprojects/Paket/blob/21b88e5be90334b8cce3d364ca74965147fa6aff/src/Paket.Core/PaketConfigFiles/InstallModel.fs",
        dialect: "dotnet",
        native: Some(native_count_1),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    %(?<formatSpec>.)({(?<inside>.*?)})?\n                      ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 883usize,
        id: "310ce1a515347caf",
        pattern: "(?:/|-|--)(?:tlp|terminalloggerparameters):(?'value'.+)",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/msbuild/blob/b75ae9ed59e4e35f38950070c886d20019fe7afd/src/Build/Logging/TerminalLogger/TerminalLogger.cs",
        dialect: "dotnet",
        native: Some(native_count_2),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?:/|-|--)(?:tlp|terminalloggerparameters):(?'value'.+)\n                                                 ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 882usize,
        id: "98853c18689bedaf",
        pattern: "(?:/|-|--)(?:clp|consoleloggerparameters):(?'value'.+)",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/msbuild/blob/b75ae9ed59e4e35f38950070c886d20019fe7afd/src/Build/Logging/TerminalLogger/TerminalLogger.cs",
        dialect: "dotnet",
        native: Some(native_count_3),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?:/|-|--)(?:clp|consoleloggerparameters):(?'value'.+)\n                                                ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 885usize,
        id: "fb7602f49e6000af",
        pattern: "(?:/|-|--)(?:v|verbosity):(?'value'\\w+)",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/msbuild/blob/b75ae9ed59e4e35f38950070c886d20019fe7afd/src/Build/Logging/TerminalLogger/TerminalLogger.cs",
        dialect: "dotnet",
        native: Some(native_count_4),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?:/|-|--)(?:v|verbosity):(?'value'\\w+)\n                                ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 884usize,
        id: "7246567cf6cd9470",
        pattern: "(?:/|-|--)(?:tl|terminallogger):(?'value'on|off|true|false|auto)",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/msbuild/blob/b75ae9ed59e4e35f38950070c886d20019fe7afd/src/Build/Logging/TerminalLogger/TerminalLogger.cs",
        dialect: "dotnet",
        native: Some(native_count_5),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?:/|-|--)(?:tl|terminallogger):(?'value'on|off|true|false|auto)\n                                      ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 1085usize,
        id: "a9c66e6ac83706e7",
        pattern: "(?:avistaz|exoticaz|cinemaz|privatehd)\\.[a-z]{2,3}/rss/download/(?<secret>[^&=]+?)/(?<secret>[^&=]+?)\\.torrent",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Utils/Logging/CleanseLogMessage.cs",
        dialect: "dotnet",
        native: Some(native_count_6),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?:avistaz|exoticaz|cinemaz|privatehd)\\.[a-z]{2,3}/rss/download/(?<secret>[^&=]+?)/(?<secret>[^&=]+?)\\.torrent\n                                                                       ^^^^^^             ^^^^^^\nerror: duplicate capture group name",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 1625usize,
        id: "3436db57b84b5e1c",
        pattern: "(?in)^(?<id>[^\\s@!~>\\<\\=]+)(?<version>.*)?",
        engine: ".NET Regex",
        url: "https://github.com/fsprojects/Paket/blob/21b88e5be90334b8cce3d364ca74965147fa6aff/src/Paket.Core/PaketConfigFiles/TemplateFile.fs",
        dialect: "dotnet",
        native: Some(native_count_7),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?in)^(?<id>[^\\s@!~>\\<\\=]+)(?<version>.*)?\n       ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 1626usize,
        id: "af9aa0b9d00a8471",
        pattern: "(?in)^(?<name>[a-z]+(-[a-z]+)*)",
        engine: ".NET Regex",
        url: "https://github.com/fsprojects/Paket/blob/21b88e5be90334b8cce3d364ca74965147fa6aff/src/Paket.Core/Versioning/SemVer.fs",
        dialect: "dotnet",
        native: Some(native_count_8),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?in)^(?<name>[a-z]+(-[a-z]+)*)\n       ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 1627usize,
        id: "55859c19cd8e1ccd",
        pattern: "(?in)^[a-z0-9-]+(\\.[a-z0-9-]+)*",
        engine: ".NET Regex",
        url: "https://github.com/fsprojects/Paket/blob/21b88e5be90334b8cce3d364ca74965147fa6aff/src/Paket.Core/Versioning/SemVer.fs",
        dialect: "dotnet",
        native: Some(native_count_9),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?in)^[a-z0-9-]+(\\.[a-z0-9-]+)*\n       ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 2290usize,
        id: "5fb5ba00410d724c",
        pattern: "([(][(](?<t>[^)]+)[)])?(?<a>[^[]+)[[](?<ia>.+)[]][)]?",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/runtime/blob/cd254340926a9de135f596224d5d4daff12c2395/src/libraries/System.Private.Xml/src/System/Xml/Serialization/SourceInfo.cs",
        dialect: "dotnet",
        native: Some(native_count_10),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ([(][(](?<t>[^)]+)[)])?(?<a>[^[]+)[[](?<ia>.+)[]][)]?\n                                       ^^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 2836usize,
        id: "bd53ad92c66a760c",
        pattern: "(\\s+[a-zA-Z0-9_-]+)=([\"']){(\\d)}[\"']",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/docfx/blob/99467658e2303a46aa238e330e8172c341d586de/src/Docfx.Build/HtmlTemplate.cs",
        dialect: "dotnet",
        native: Some(native_count_11),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (\\s+[a-zA-Z0-9_-]+)=([\"']){(\\d)}[\"']\n                               ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 2157usize,
        id: "03132af877ba181f",
        pattern: "(Seeder)s?:\\s+(?<value>\\d+)|(?<value>\\d+)\\s+(seeder)s?",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Indexers/TorrentRssParser.cs",
        dialect: "dotnet",
        native: Some(native_count_12),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (Seeder)s?:\\s+(?<value>\\d+)|(?<value>\\d+)\\s+(seeder)s?\n                     ^^^^^         ^^^^^\nerror: duplicate capture group name",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 2009usize,
        id: "a2946a5d7aafc2d9",
        pattern: "(Leecher)s?:\\s+(?<value>\\d+)|(?<value>\\d+)\\s+(leecher)s?",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Indexers/TorrentRssParser.cs",
        dialect: "dotnet",
        native: Some(native_count_13),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (Leecher)s?:\\s+(?<value>\\d+)|(?<value>\\d+)\\s+(leecher)s?\n                      ^^^^^         ^^^^^\nerror: duplicate capture group name",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 2086usize,
        id: "e4f53158e3322d5f",
        pattern: "(Peer)s?:\\s+(?<value>\\d+)|(?<value>\\d+)\\s+(peer)s?",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Indexers/TorrentRssParser.cs",
        dialect: "dotnet",
        native: Some(native_count_14),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (Peer)s?:\\s+(?<value>\\d+)|(?<value>\\d+)\\s+(peer)s?\n                   ^^^^^         ^^^^^\nerror: duplicate capture group name",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 3535usize,
        id: "58642bccf47904b3",
        pattern: ".+?([-_. ](?<tags>forced|foreign|default|cc|psdh|sdh))*[-_. ](?<iso_code>[a-z]{2,3})([-_. ](?<tags>forced|foreign|default|cc|psdh|sdh))*$",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Parser/LanguageParser.cs",
        dialect: "dotnet",
        native: Some(native_count_15),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    .+?([-_. ](?<tags>forced|foreign|default|cc|psdh|sdh))*[-_. ](?<iso_code>[a-z]{2,3})([-_. ](?<tags>forced|foreign|default|cc|psdh|sdh))*$\n                 ^^^^                                                                             ^^^^\nerror: duplicate capture group name",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 3537usize,
        id: "0a04236e7bf73602",
        pattern: ".+?(\\.((?<tags1>forced|foreign|default|cc|psdh|sdh)|(?<iso_code>[a-z]{2,3})))*[-_. ](?<title>[^.]*)(\\.((?<tags2>forced|foreign|default|cc|psdh|sdh)|(?<iso_code>[a-z]{2,3})))*$",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Parser/LanguageParser.cs",
        dialect: "dotnet",
        native: Some(native_count_16),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    .+?(\\.((?<tags1>forced|foreign|default|cc|psdh|sdh)|(?<iso_code>[a-z]{2,3})))*[-_. ](?<title>[^.]*)(\\.((?<tags2>forced|foreign|default|cc|psdh|sdh)|(?<iso_code>[a-z]{2,3})))*$\n                                                           ^^^^^^^^                                                                                        ^^^^^^^^\nerror: duplicate capture group name",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 3603usize,
        id: "bd3a65f21c78270d",
        pattern: "/\\*!\\s*dotnetBootConfig\\s*\\*/\\s*{}",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/runtime/blob/cd254340926a9de135f596224d5d4daff12c2395/src/tasks/Microsoft.NET.Sdk.WebAssembly.Pack.Tasks/BootJsonBuilderHelper.cs",
        dialect: "dotnet",
        native: Some(native_count_17),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    /\\*!\\s*dotnetBootConfig\\s*\\*/\\s*{}\n                                     ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 4461usize,
        id: "13ba052a9363a90d",
        pattern: "<span class=\"htmlAttributeValue\">&quot;(?'value'.*?)&quot;</span>",
        engine: ".NET Regex",
        url: "https://github.com/MudBlazor/MudBlazor/blob/e311c3edf9110b2c5391c1b68f25af1952b5b119/src/MudBlazor.Docs.Compiler/ExamplesMarkup.cs",
        dialect: "dotnet",
        native: Some(native_count_18),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    <span class=\"htmlAttributeValue\">&quot;(?'value'.*?)&quot;</span>\n                                             ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 4477usize,
        id: "bd7ff502948d962c",
        pattern: "<title>(?'title'.*?)</title>.*?: </b>(?'description'.*?)<br>",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/class/referencesource/System.Web.Mobile/Mobile/MobileErrorInfo.cs",
        dialect: "dotnet",
        native: Some(native_count_19),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    <title>(?'title'.*?)</title>.*?: </b>(?'description'.*?)<br>\n             ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 4478usize,
        id: "91482b3be9340716",
        pattern: "<title>(?'title'.*?)</title>.*?: </b>(?'description'.*?)<br>.*?(<b>(?'misctitle'.*?): </b>(?'misctext'.*?)<br)+.*?",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/class/referencesource/System.Web.Mobile/Mobile/MobileErrorInfo.cs",
        dialect: "dotnet",
        native: Some(native_count_20),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    <title>(?'title'.*?)</title>.*?: </b>(?'description'.*?)<br>.*?(<b>(?'misctitle'.*?): </b>(?'misctext'.*?)<br)+.*?\n             ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 4479usize,
        id: "74165efbd0239506",
        pattern: "<title>(?'title'.*?)</title>.*?: </b>(?'description'.*?)<br>.*?(<b>(?'misctitle'.*?): </b>(?'misctext'.*?)<br)+.*?(Source File:</b>(?'file'.*?)&nbsp;&nbsp; <b>Line:</b>(?'linenumber'.*?)<br)+",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/class/referencesource/System.Web.Mobile/Mobile/MobileErrorInfo.cs",
        dialect: "dotnet",
        native: Some(native_count_21),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    <title>(?'title'.*?)</title>.*?: </b>(?'description'.*?)<br>.*?(<b>(?'misctitle'.*?): </b>(?'misctext'.*?)<br)+.*?(Source File:</b>(?'file'.*?)&nbsp;&nbsp; <b>Line:</b>(?'linenumber'.*?)<br)+\n             ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 22usize,
        index: 5634usize,
        id: "7d14a0c731c5b93e",
        pattern: "[\\W_-[·]]+",
        engine: ".NET Regex",
        url: "https://github.com/jellyfin/jellyfin/blob/904699ba21be3479f6133f3903f87f8adfe81c53/MediaBrowser.Providers/Plugins/Tmdb/TmdbUtils.cs",
        dialect: "dotnet",
        native: Some(native_count_22),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    [\\W_-[·]]+\n       ^^^\nerror: invalid character class range, the start must be <= the end",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 23usize,
        index: 6066usize,
        id: "ef2c5c38e86281fa",
        pattern: "[^a-z0-9\\s-_]",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Parser/Parser.cs",
        dialect: "dotnet",
        native: Some(native_count_23),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    [^a-z0-9\\s-_]\n            ^^\nerror: invalid range boundary, must be a literal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 24usize,
        index: 6305usize,
        id: "a403a429a93e8ada",
        pattern: "\\$\\{(?'Capability'\\w*)\\}",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/class/System.Web/System.Web.Configuration_2.0/CapabilitiesResult.cs",
        dialect: "dotnet",
        native: Some(native_count_24),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\$\\{(?'Capability'\\w*)\\}\n          ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 25usize,
        index: 6349usize,
        id: "d204f07756cf27ee",
        pattern: "\\${(?<name>[^}]+)}",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/ReleaseBuilder/EnvHelper.cs",
        dialect: "dotnet",
        native: Some(native_count_25),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\${(?<name>[^}]+)}\n       ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 26usize,
        index: 6361usize,
        id: "d6b9bebde5819695",
        pattern: "\\%\\{(?'Capability'\\w*)\\}",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/class/System.Web/System.Web.Configuration_2.0/CapabilitiesResult.cs",
        dialect: "dotnet",
        native: Some(native_count_26),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\%\\{(?'Capability'\\w*)\\}\n          ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 27usize,
        index: 7196usize,
        id: "2a80f2d74ec712ca",
        pattern: "\\A\\s*\\<\\?\\s*xml.*\\?\\>\\s*\\Z",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/msbuild/blob/b75ae9ed59e4e35f38950070c886d20019fe7afd/src/Build/Construction/ProjectRootElement.cs",
        dialect: "dotnet",
        native: Some(native_count_27),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\A\\s*\\<\\?\\s*xml.*\\?\\>\\s*\\Z\n                            ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 28usize,
        index: 7286usize,
        id: "b4cdbbe73c38257a",
        pattern: "\\G(\\s*(;\\s*)*(?<stylename>[^:]+?)\\s*:\\s*(?<styleval>[^;]*))*\\s*(;\\s*)*$",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/class/referencesource/System.Web/UI/CssStyleCollection.cs",
        dialect: "dotnet",
        native: Some(native_count_28),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\G(\\s*(;\\s*)*(?<stylename>[^:]+?)\\s*:\\s*(?<styleval>[^;]*))*\\s*(;\\s*)*$\n    ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 29usize,
        index: 7287usize,
        id: "0a1c90c8a53aba0e",
        pattern: "\\G[^$%\\\\]*(?:\\.[^$%\\\\]*)*",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/class/referencesource/System.Web/Configuration/CapabilitiesPattern.cs",
        dialect: "dotnet",
        native: Some(native_count_29),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\G[^$%\\\\]*(?:\\.[^$%\\\\]*)*\n    ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 30usize,
        index: 7288usize,
        id: "b1e2177f300bf323",
        pattern: "\\G\\$(?:(?<name>\\d+)|\\{(?<name>\\w+)\\})",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/class/referencesource/System.Web/Configuration/CapabilitiesPattern.cs",
        dialect: "dotnet",
        native: Some(native_count_30),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\G\\$(?:(?<name>\\d+)|\\{(?<name>\\w+)\\})\n    ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 31usize,
        index: 7289usize,
        id: "85d0d488229f7336",
        pattern: "\\G\\%\\{(?<name>\\w+)\\}",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/class/referencesource/System.Web/Configuration/CapabilitiesPattern.cs",
        dialect: "dotnet",
        native: Some(native_count_31),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\G\\%\\{(?<name>\\w+)\\}\n    ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_57bd9b8c343cc084(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_57BD9B8C343CC084,
        GROUP_NAME,
        "count_dotnet_filename_fingerprint_fileext_57bd9b8c343cc084"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_57bd9b8c343cc084)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_57bd9b8c343cc084)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_57bd9b8c343cc084)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_57bd9b8c343cc084)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_57bd9b8c343cc084)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_57bd9b8c343cc084)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_57bd9b8c343cc084)]
    #[bench::zero_run(args = (7usize), setup = setup_native_57bd9b8c343cc084)]
    #[bench::space_run(args = (8usize), setup = setup_native_57bd9b8c343cc084)]
    #[bench::newline_run(args = (9usize), setup = setup_native_57bd9b8c343cc084)]
    #[bench::alternating(args = (10usize), setup = setup_native_57bd9b8c343cc084)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_57bd9b8c343cc084)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_57bd9b8c343cc084)]
    fn native_57bd9b8c343cc084(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_57bd9b8c343cc084"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4d52837a7046ae6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4D52837A7046AE6F,
        GROUP_NAME,
        "count_dotnet_formatspec_inside_4d52837a7046ae6f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4d52837a7046ae6f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4d52837a7046ae6f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4d52837a7046ae6f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4d52837a7046ae6f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4d52837a7046ae6f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4d52837a7046ae6f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4d52837a7046ae6f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4d52837a7046ae6f)]
    #[bench::space_run(args = (8usize), setup = setup_native_4d52837a7046ae6f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4d52837a7046ae6f)]
    #[bench::alternating(args = (10usize), setup = setup_native_4d52837a7046ae6f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4d52837a7046ae6f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4d52837a7046ae6f)]
    fn native_4d52837a7046ae6f(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4d52837a7046ae6f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_310ce1a515347caf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_310CE1A515347CAF,
        GROUP_NAME,
        "count_dotnet_tlp_terminalloggerparameters_310ce1a515347caf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_310ce1a515347caf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_310ce1a515347caf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_310ce1a515347caf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_310ce1a515347caf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_310ce1a515347caf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_310ce1a515347caf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_310ce1a515347caf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_310ce1a515347caf)]
    #[bench::space_run(args = (8usize), setup = setup_native_310ce1a515347caf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_310ce1a515347caf)]
    #[bench::alternating(args = (10usize), setup = setup_native_310ce1a515347caf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_310ce1a515347caf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_310ce1a515347caf)]
    fn native_310ce1a515347caf(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_310ce1a515347caf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_98853c18689bedaf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_98853C18689BEDAF,
        GROUP_NAME,
        "count_dotnet_clp_consoleloggerparameters_98853c18689bedaf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_98853c18689bedaf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_98853c18689bedaf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_98853c18689bedaf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_98853c18689bedaf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_98853c18689bedaf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_98853c18689bedaf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_98853c18689bedaf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_98853c18689bedaf)]
    #[bench::space_run(args = (8usize), setup = setup_native_98853c18689bedaf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_98853c18689bedaf)]
    #[bench::alternating(args = (10usize), setup = setup_native_98853c18689bedaf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_98853c18689bedaf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_98853c18689bedaf)]
    fn native_98853c18689bedaf(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_98853c18689bedaf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fb7602f49e6000af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FB7602F49E6000AF,
        GROUP_NAME,
        "count_dotnet_v_verbosity_value_w_fb7602f49e6000af"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fb7602f49e6000af)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fb7602f49e6000af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fb7602f49e6000af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fb7602f49e6000af)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fb7602f49e6000af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fb7602f49e6000af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fb7602f49e6000af)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fb7602f49e6000af)]
    #[bench::space_run(args = (8usize), setup = setup_native_fb7602f49e6000af)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fb7602f49e6000af)]
    #[bench::alternating(args = (10usize), setup = setup_native_fb7602f49e6000af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fb7602f49e6000af)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fb7602f49e6000af)]
    fn native_fb7602f49e6000af(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fb7602f49e6000af"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7246567cf6cd9470(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7246567CF6CD9470,
        GROUP_NAME,
        "count_dotnet_tl_terminallogger_value_on_7246567cf6cd9470"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7246567cf6cd9470)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7246567cf6cd9470)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7246567cf6cd9470)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7246567cf6cd9470)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7246567cf6cd9470)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7246567cf6cd9470)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7246567cf6cd9470)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7246567cf6cd9470)]
    #[bench::space_run(args = (8usize), setup = setup_native_7246567cf6cd9470)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7246567cf6cd9470)]
    #[bench::alternating(args = (10usize), setup = setup_native_7246567cf6cd9470)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7246567cf6cd9470)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7246567cf6cd9470)]
    fn native_7246567cf6cd9470(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7246567cf6cd9470"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a9c66e6ac83706e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A9C66E6AC83706E7,
        GROUP_NAME,
        "count_dotnet_avistaz_exoticaz_cinemaz_pri_a9c66e6ac83706e7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a9c66e6ac83706e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a9c66e6ac83706e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a9c66e6ac83706e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a9c66e6ac83706e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a9c66e6ac83706e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a9c66e6ac83706e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a9c66e6ac83706e7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a9c66e6ac83706e7)]
    #[bench::space_run(args = (8usize), setup = setup_native_a9c66e6ac83706e7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a9c66e6ac83706e7)]
    #[bench::alternating(args = (10usize), setup = setup_native_a9c66e6ac83706e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a9c66e6ac83706e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a9c66e6ac83706e7)]
    fn native_a9c66e6ac83706e7(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a9c66e6ac83706e7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3436db57b84b5e1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3436DB57B84B5E1C,
        GROUP_NAME,
        "count_dotnet_in_id_s_version_3436db57b84b5e1c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3436db57b84b5e1c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3436db57b84b5e1c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3436db57b84b5e1c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3436db57b84b5e1c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3436db57b84b5e1c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3436db57b84b5e1c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3436db57b84b5e1c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3436db57b84b5e1c)]
    #[bench::space_run(args = (8usize), setup = setup_native_3436db57b84b5e1c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3436db57b84b5e1c)]
    #[bench::alternating(args = (10usize), setup = setup_native_3436db57b84b5e1c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3436db57b84b5e1c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3436db57b84b5e1c)]
    fn native_3436db57b84b5e1c(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3436db57b84b5e1c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_af9aa0b9d00a8471(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AF9AA0B9D00A8471,
        GROUP_NAME,
        "count_dotnet_in_name_a_z_af9aa0b9d00a8471"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_af9aa0b9d00a8471)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_af9aa0b9d00a8471)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_af9aa0b9d00a8471)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_af9aa0b9d00a8471)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_af9aa0b9d00a8471)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_af9aa0b9d00a8471)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_af9aa0b9d00a8471)]
    #[bench::zero_run(args = (7usize), setup = setup_native_af9aa0b9d00a8471)]
    #[bench::space_run(args = (8usize), setup = setup_native_af9aa0b9d00a8471)]
    #[bench::newline_run(args = (9usize), setup = setup_native_af9aa0b9d00a8471)]
    #[bench::alternating(args = (10usize), setup = setup_native_af9aa0b9d00a8471)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_af9aa0b9d00a8471)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_af9aa0b9d00a8471)]
    fn native_af9aa0b9d00a8471(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_af9aa0b9d00a8471"
        );
        std::hint::black_box(result)
    }
    fn setup_native_55859c19cd8e1ccd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_55859C19CD8E1CCD,
        GROUP_NAME,
        "count_dotnet_in_a_z0_9_55859c19cd8e1ccd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_55859c19cd8e1ccd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_55859c19cd8e1ccd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_55859c19cd8e1ccd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_55859c19cd8e1ccd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_55859c19cd8e1ccd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_55859c19cd8e1ccd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_55859c19cd8e1ccd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_55859c19cd8e1ccd)]
    #[bench::space_run(args = (8usize), setup = setup_native_55859c19cd8e1ccd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_55859c19cd8e1ccd)]
    #[bench::alternating(args = (10usize), setup = setup_native_55859c19cd8e1ccd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_55859c19cd8e1ccd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_55859c19cd8e1ccd)]
    fn native_55859c19cd8e1ccd(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_55859c19cd8e1ccd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5fb5ba00410d724c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5FB5BA00410D724C,
        GROUP_NAME,
        "count_dotnet_t_a_ia_5fb5ba00410d724c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5fb5ba00410d724c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5fb5ba00410d724c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5fb5ba00410d724c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5fb5ba00410d724c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5fb5ba00410d724c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5fb5ba00410d724c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5fb5ba00410d724c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5fb5ba00410d724c)]
    #[bench::space_run(args = (8usize), setup = setup_native_5fb5ba00410d724c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5fb5ba00410d724c)]
    #[bench::alternating(args = (10usize), setup = setup_native_5fb5ba00410d724c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5fb5ba00410d724c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5fb5ba00410d724c)]
    fn native_5fb5ba00410d724c(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5fb5ba00410d724c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bd53ad92c66a760c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BD53AD92C66A760C,
        GROUP_NAME,
        "count_dotnet_s_a_za_z0_bd53ad92c66a760c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bd53ad92c66a760c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bd53ad92c66a760c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bd53ad92c66a760c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bd53ad92c66a760c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bd53ad92c66a760c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bd53ad92c66a760c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bd53ad92c66a760c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bd53ad92c66a760c)]
    #[bench::space_run(args = (8usize), setup = setup_native_bd53ad92c66a760c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bd53ad92c66a760c)]
    #[bench::alternating(args = (10usize), setup = setup_native_bd53ad92c66a760c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bd53ad92c66a760c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bd53ad92c66a760c)]
    fn native_bd53ad92c66a760c(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bd53ad92c66a760c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_03132af877ba181f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_03132AF877BA181F,
        GROUP_NAME,
        "count_dotnet_seeder_s_s_value_03132af877ba181f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_03132af877ba181f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_03132af877ba181f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_03132af877ba181f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_03132af877ba181f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_03132af877ba181f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_03132af877ba181f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_03132af877ba181f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_03132af877ba181f)]
    #[bench::space_run(args = (8usize), setup = setup_native_03132af877ba181f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_03132af877ba181f)]
    #[bench::alternating(args = (10usize), setup = setup_native_03132af877ba181f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_03132af877ba181f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_03132af877ba181f)]
    fn native_03132af877ba181f(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_03132af877ba181f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a2946a5d7aafc2d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A2946A5D7AAFC2D9,
        GROUP_NAME,
        "count_dotnet_leecher_s_s_value_a2946a5d7aafc2d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a2946a5d7aafc2d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a2946a5d7aafc2d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a2946a5d7aafc2d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a2946a5d7aafc2d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a2946a5d7aafc2d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a2946a5d7aafc2d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a2946a5d7aafc2d9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a2946a5d7aafc2d9)]
    #[bench::space_run(args = (8usize), setup = setup_native_a2946a5d7aafc2d9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a2946a5d7aafc2d9)]
    #[bench::alternating(args = (10usize), setup = setup_native_a2946a5d7aafc2d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a2946a5d7aafc2d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a2946a5d7aafc2d9)]
    fn native_a2946a5d7aafc2d9(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a2946a5d7aafc2d9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e4f53158e3322d5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E4F53158E3322D5F,
        GROUP_NAME,
        "count_dotnet_peer_s_s_value_e4f53158e3322d5f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e4f53158e3322d5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e4f53158e3322d5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e4f53158e3322d5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e4f53158e3322d5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e4f53158e3322d5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e4f53158e3322d5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e4f53158e3322d5f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e4f53158e3322d5f)]
    #[bench::space_run(args = (8usize), setup = setup_native_e4f53158e3322d5f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e4f53158e3322d5f)]
    #[bench::alternating(args = (10usize), setup = setup_native_e4f53158e3322d5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e4f53158e3322d5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e4f53158e3322d5f)]
    fn native_e4f53158e3322d5f(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e4f53158e3322d5f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_58642bccf47904b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_58642BCCF47904B3,
        GROUP_NAME,
        "count_dotnet_tags_forced_foreign_default_58642bccf47904b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_58642bccf47904b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_58642bccf47904b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_58642bccf47904b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_58642bccf47904b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_58642bccf47904b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_58642bccf47904b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_58642bccf47904b3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_58642bccf47904b3)]
    #[bench::space_run(args = (8usize), setup = setup_native_58642bccf47904b3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_58642bccf47904b3)]
    #[bench::alternating(args = (10usize), setup = setup_native_58642bccf47904b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_58642bccf47904b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_58642bccf47904b3)]
    fn native_58642bccf47904b3(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_58642bccf47904b3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0a04236e7bf73602(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0A04236E7BF73602,
        GROUP_NAME,
        "count_dotnet_tags1_forced_foreign_default_0a04236e7bf73602"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0a04236e7bf73602)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0a04236e7bf73602)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0a04236e7bf73602)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0a04236e7bf73602)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0a04236e7bf73602)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0a04236e7bf73602)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0a04236e7bf73602)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0a04236e7bf73602)]
    #[bench::space_run(args = (8usize), setup = setup_native_0a04236e7bf73602)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0a04236e7bf73602)]
    #[bench::alternating(args = (10usize), setup = setup_native_0a04236e7bf73602)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0a04236e7bf73602)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0a04236e7bf73602)]
    fn native_0a04236e7bf73602(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0a04236e7bf73602"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bd3a65f21c78270d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BD3A65F21C78270D,
        GROUP_NAME,
        "count_dotnet_s_dotnetbootconfig_s_s_bd3a65f21c78270d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bd3a65f21c78270d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bd3a65f21c78270d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bd3a65f21c78270d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bd3a65f21c78270d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bd3a65f21c78270d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bd3a65f21c78270d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bd3a65f21c78270d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bd3a65f21c78270d)]
    #[bench::space_run(args = (8usize), setup = setup_native_bd3a65f21c78270d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bd3a65f21c78270d)]
    #[bench::alternating(args = (10usize), setup = setup_native_bd3a65f21c78270d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bd3a65f21c78270d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bd3a65f21c78270d)]
    fn native_bd3a65f21c78270d(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bd3a65f21c78270d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_13ba052a9363a90d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_13BA052A9363A90D,
        GROUP_NAME,
        "count_dotnet_span_class_htmlattributevalu_13ba052a9363a90d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_13ba052a9363a90d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_13ba052a9363a90d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_13ba052a9363a90d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_13ba052a9363a90d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_13ba052a9363a90d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_13ba052a9363a90d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_13ba052a9363a90d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_13ba052a9363a90d)]
    #[bench::space_run(args = (8usize), setup = setup_native_13ba052a9363a90d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_13ba052a9363a90d)]
    #[bench::alternating(args = (10usize), setup = setup_native_13ba052a9363a90d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_13ba052a9363a90d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_13ba052a9363a90d)]
    fn native_13ba052a9363a90d(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_13ba052a9363a90d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bd7ff502948d962c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BD7FF502948D962C,
        GROUP_NAME,
        "count_dotnet_title_title_title_b_bd7ff502948d962c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bd7ff502948d962c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bd7ff502948d962c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bd7ff502948d962c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bd7ff502948d962c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bd7ff502948d962c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bd7ff502948d962c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bd7ff502948d962c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bd7ff502948d962c)]
    #[bench::space_run(args = (8usize), setup = setup_native_bd7ff502948d962c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bd7ff502948d962c)]
    #[bench::alternating(args = (10usize), setup = setup_native_bd7ff502948d962c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bd7ff502948d962c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bd7ff502948d962c)]
    fn native_bd7ff502948d962c(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bd7ff502948d962c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_91482b3be9340716(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_91482B3BE9340716,
        GROUP_NAME,
        "count_dotnet_title_title_title_b_91482b3be9340716"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_91482b3be9340716)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_91482b3be9340716)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_91482b3be9340716)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_91482b3be9340716)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_91482b3be9340716)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_91482b3be9340716)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_91482b3be9340716)]
    #[bench::zero_run(args = (7usize), setup = setup_native_91482b3be9340716)]
    #[bench::space_run(args = (8usize), setup = setup_native_91482b3be9340716)]
    #[bench::newline_run(args = (9usize), setup = setup_native_91482b3be9340716)]
    #[bench::alternating(args = (10usize), setup = setup_native_91482b3be9340716)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_91482b3be9340716)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_91482b3be9340716)]
    fn native_91482b3be9340716(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_91482b3be9340716"
        );
        std::hint::black_box(result)
    }
    fn setup_native_74165efbd0239506(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_74165EFBD0239506,
        GROUP_NAME,
        "count_dotnet_title_title_title_b_74165efbd0239506"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_74165efbd0239506)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_74165efbd0239506)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_74165efbd0239506)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_74165efbd0239506)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_74165efbd0239506)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_74165efbd0239506)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_74165efbd0239506)]
    #[bench::zero_run(args = (7usize), setup = setup_native_74165efbd0239506)]
    #[bench::space_run(args = (8usize), setup = setup_native_74165efbd0239506)]
    #[bench::newline_run(args = (9usize), setup = setup_native_74165efbd0239506)]
    #[bench::alternating(args = (10usize), setup = setup_native_74165efbd0239506)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_74165efbd0239506)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_74165efbd0239506)]
    fn native_74165efbd0239506(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_74165efbd0239506"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7d14a0c731c5b93e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_7D14A0C731C5B93E, GROUP_NAME, "count_dotnet_w_7d14a0c731c5b93e")]
    #[bench::empty(args = (0usize), setup = setup_native_7d14a0c731c5b93e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7d14a0c731c5b93e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7d14a0c731c5b93e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7d14a0c731c5b93e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7d14a0c731c5b93e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7d14a0c731c5b93e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7d14a0c731c5b93e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7d14a0c731c5b93e)]
    #[bench::space_run(args = (8usize), setup = setup_native_7d14a0c731c5b93e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7d14a0c731c5b93e)]
    #[bench::alternating(args = (10usize), setup = setup_native_7d14a0c731c5b93e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7d14a0c731c5b93e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7d14a0c731c5b93e)]
    fn native_7d14a0c731c5b93e(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7d14a0c731c5b93e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ef2c5c38e86281fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EF2C5C38E86281FA,
        GROUP_NAME,
        "count_dotnet_a_z0_9_s_ef2c5c38e86281fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ef2c5c38e86281fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ef2c5c38e86281fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ef2c5c38e86281fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ef2c5c38e86281fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ef2c5c38e86281fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ef2c5c38e86281fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ef2c5c38e86281fa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ef2c5c38e86281fa)]
    #[bench::space_run(args = (8usize), setup = setup_native_ef2c5c38e86281fa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ef2c5c38e86281fa)]
    #[bench::alternating(args = (10usize), setup = setup_native_ef2c5c38e86281fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ef2c5c38e86281fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ef2c5c38e86281fa)]
    fn native_ef2c5c38e86281fa(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ef2c5c38e86281fa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a403a429a93e8ada(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A403A429A93E8ADA,
        GROUP_NAME,
        "count_dotnet_capability_w_a403a429a93e8ada"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a403a429a93e8ada)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a403a429a93e8ada)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a403a429a93e8ada)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a403a429a93e8ada)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a403a429a93e8ada)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a403a429a93e8ada)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a403a429a93e8ada)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a403a429a93e8ada)]
    #[bench::space_run(args = (8usize), setup = setup_native_a403a429a93e8ada)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a403a429a93e8ada)]
    #[bench::alternating(args = (10usize), setup = setup_native_a403a429a93e8ada)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a403a429a93e8ada)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a403a429a93e8ada)]
    fn native_a403a429a93e8ada(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a403a429a93e8ada"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d204f07756cf27ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D204F07756CF27EE,
        GROUP_NAME,
        "count_dotnet_name_d204f07756cf27ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d204f07756cf27ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d204f07756cf27ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d204f07756cf27ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d204f07756cf27ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d204f07756cf27ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d204f07756cf27ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d204f07756cf27ee)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d204f07756cf27ee)]
    #[bench::space_run(args = (8usize), setup = setup_native_d204f07756cf27ee)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d204f07756cf27ee)]
    #[bench::alternating(args = (10usize), setup = setup_native_d204f07756cf27ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d204f07756cf27ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d204f07756cf27ee)]
    fn native_d204f07756cf27ee(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d204f07756cf27ee"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d6b9bebde5819695(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D6B9BEBDE5819695,
        GROUP_NAME,
        "count_dotnet_capability_w_d6b9bebde5819695"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d6b9bebde5819695)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d6b9bebde5819695)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d6b9bebde5819695)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d6b9bebde5819695)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d6b9bebde5819695)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d6b9bebde5819695)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d6b9bebde5819695)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d6b9bebde5819695)]
    #[bench::space_run(args = (8usize), setup = setup_native_d6b9bebde5819695)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d6b9bebde5819695)]
    #[bench::alternating(args = (10usize), setup = setup_native_d6b9bebde5819695)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d6b9bebde5819695)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d6b9bebde5819695)]
    fn native_d6b9bebde5819695(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d6b9bebde5819695"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2a80f2d74ec712ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2A80F2D74EC712CA,
        GROUP_NAME,
        "count_dotnet_a_s_s_xml_2a80f2d74ec712ca"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2a80f2d74ec712ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2a80f2d74ec712ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2a80f2d74ec712ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2a80f2d74ec712ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2a80f2d74ec712ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2a80f2d74ec712ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2a80f2d74ec712ca)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2a80f2d74ec712ca)]
    #[bench::space_run(args = (8usize), setup = setup_native_2a80f2d74ec712ca)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2a80f2d74ec712ca)]
    #[bench::alternating(args = (10usize), setup = setup_native_2a80f2d74ec712ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2a80f2d74ec712ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2a80f2d74ec712ca)]
    fn native_2a80f2d74ec712ca(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2a80f2d74ec712ca"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b4cdbbe73c38257a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B4CDBBE73C38257A,
        GROUP_NAME,
        "count_dotnet_g_s_s_stylename_b4cdbbe73c38257a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b4cdbbe73c38257a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b4cdbbe73c38257a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b4cdbbe73c38257a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b4cdbbe73c38257a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b4cdbbe73c38257a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b4cdbbe73c38257a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b4cdbbe73c38257a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b4cdbbe73c38257a)]
    #[bench::space_run(args = (8usize), setup = setup_native_b4cdbbe73c38257a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b4cdbbe73c38257a)]
    #[bench::alternating(args = (10usize), setup = setup_native_b4cdbbe73c38257a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b4cdbbe73c38257a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b4cdbbe73c38257a)]
    fn native_b4cdbbe73c38257a(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b4cdbbe73c38257a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0a1c90c8a53aba0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_0A1C90C8A53ABA0E, GROUP_NAME, "count_dotnet_g_0a1c90c8a53aba0e")]
    #[bench::empty(args = (0usize), setup = setup_native_0a1c90c8a53aba0e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0a1c90c8a53aba0e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0a1c90c8a53aba0e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0a1c90c8a53aba0e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0a1c90c8a53aba0e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0a1c90c8a53aba0e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0a1c90c8a53aba0e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0a1c90c8a53aba0e)]
    #[bench::space_run(args = (8usize), setup = setup_native_0a1c90c8a53aba0e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0a1c90c8a53aba0e)]
    #[bench::alternating(args = (10usize), setup = setup_native_0a1c90c8a53aba0e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0a1c90c8a53aba0e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0a1c90c8a53aba0e)]
    fn native_0a1c90c8a53aba0e(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0a1c90c8a53aba0e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b1e2177f300bf323(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B1E2177F300BF323,
        GROUP_NAME,
        "count_dotnet_g_name_d_name_b1e2177f300bf323"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b1e2177f300bf323)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b1e2177f300bf323)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b1e2177f300bf323)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b1e2177f300bf323)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b1e2177f300bf323)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b1e2177f300bf323)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b1e2177f300bf323)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b1e2177f300bf323)]
    #[bench::space_run(args = (8usize), setup = setup_native_b1e2177f300bf323)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b1e2177f300bf323)]
    #[bench::alternating(args = (10usize), setup = setup_native_b1e2177f300bf323)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b1e2177f300bf323)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b1e2177f300bf323)]
    fn native_b1e2177f300bf323(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b1e2177f300bf323"
        );
        std::hint::black_box(result)
    }
    fn setup_native_85d0d488229f7336(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_85D0D488229F7336,
        GROUP_NAME,
        "count_dotnet_g_name_w_85d0d488229f7336"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_85d0d488229f7336)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_85d0d488229f7336)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_85d0d488229f7336)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_85d0d488229f7336)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_85d0d488229f7336)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_85d0d488229f7336)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_85d0d488229f7336)]
    #[bench::zero_run(args = (7usize), setup = setup_native_85d0d488229f7336)]
    #[bench::space_run(args = (8usize), setup = setup_native_85d0d488229f7336)]
    #[bench::newline_run(args = (9usize), setup = setup_native_85d0d488229f7336)]
    #[bench::alternating(args = (10usize), setup = setup_native_85d0d488229f7336)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_85d0d488229f7336)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_85d0d488229f7336)]
    fn native_85d0d488229f7336(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_85d0d488229f7336"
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
                criterion::BenchmarkId::new(NATIVE_57BD9B8C343CC084.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_57bd9b8c343cc084(regime);
                    bencher.iter(|| native_57bd9b8c343cc084(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4D52837A7046AE6F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4d52837a7046ae6f(regime);
                    bencher.iter(|| native_4d52837a7046ae6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_310CE1A515347CAF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_310ce1a515347caf(regime);
                    bencher.iter(|| native_310ce1a515347caf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_98853C18689BEDAF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_98853c18689bedaf(regime);
                    bencher.iter(|| native_98853c18689bedaf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FB7602F49E6000AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fb7602f49e6000af(regime);
                    bencher.iter(|| native_fb7602f49e6000af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7246567CF6CD9470.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7246567cf6cd9470(regime);
                    bencher.iter(|| native_7246567cf6cd9470(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A9C66E6AC83706E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a9c66e6ac83706e7(regime);
                    bencher.iter(|| native_a9c66e6ac83706e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3436DB57B84B5E1C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3436db57b84b5e1c(regime);
                    bencher.iter(|| native_3436db57b84b5e1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AF9AA0B9D00A8471.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_af9aa0b9d00a8471(regime);
                    bencher.iter(|| native_af9aa0b9d00a8471(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_55859C19CD8E1CCD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_55859c19cd8e1ccd(regime);
                    bencher.iter(|| native_55859c19cd8e1ccd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5FB5BA00410D724C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5fb5ba00410d724c(regime);
                    bencher.iter(|| native_5fb5ba00410d724c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BD53AD92C66A760C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bd53ad92c66a760c(regime);
                    bencher.iter(|| native_bd53ad92c66a760c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_03132AF877BA181F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_03132af877ba181f(regime);
                    bencher.iter(|| native_03132af877ba181f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A2946A5D7AAFC2D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a2946a5d7aafc2d9(regime);
                    bencher.iter(|| native_a2946a5d7aafc2d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E4F53158E3322D5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e4f53158e3322d5f(regime);
                    bencher.iter(|| native_e4f53158e3322d5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_58642BCCF47904B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_58642bccf47904b3(regime);
                    bencher.iter(|| native_58642bccf47904b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0A04236E7BF73602.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0a04236e7bf73602(regime);
                    bencher.iter(|| native_0a04236e7bf73602(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BD3A65F21C78270D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bd3a65f21c78270d(regime);
                    bencher.iter(|| native_bd3a65f21c78270d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_13BA052A9363A90D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_13ba052a9363a90d(regime);
                    bencher.iter(|| native_13ba052a9363a90d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BD7FF502948D962C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bd7ff502948d962c(regime);
                    bencher.iter(|| native_bd7ff502948d962c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_91482B3BE9340716.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_91482b3be9340716(regime);
                    bencher.iter(|| native_91482b3be9340716(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_74165EFBD0239506.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_74165efbd0239506(regime);
                    bencher.iter(|| native_74165efbd0239506(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7D14A0C731C5B93E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7d14a0c731c5b93e(regime);
                    bencher.iter(|| native_7d14a0c731c5b93e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EF2C5C38E86281FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ef2c5c38e86281fa(regime);
                    bencher.iter(|| native_ef2c5c38e86281fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A403A429A93E8ADA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a403a429a93e8ada(regime);
                    bencher.iter(|| native_a403a429a93e8ada(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D204F07756CF27EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d204f07756cf27ee(regime);
                    bencher.iter(|| native_d204f07756cf27ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D6B9BEBDE5819695.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d6b9bebde5819695(regime);
                    bencher.iter(|| native_d6b9bebde5819695(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2A80F2D74EC712CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2a80f2d74ec712ca(regime);
                    bencher.iter(|| native_2a80f2d74ec712ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B4CDBBE73C38257A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b4cdbbe73c38257a(regime);
                    bencher.iter(|| native_b4cdbbe73c38257a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0A1C90C8A53ABA0E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0a1c90c8a53aba0e(regime);
                    bencher.iter(|| native_0a1c90c8a53aba0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B1E2177F300BF323.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b1e2177f300bf323(regime);
                    bencher.iter(|| native_b1e2177f300bf323(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_85D0D488229F7336.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_85d0d488229f7336(regime);
                    bencher.iter(|| native_85d0d488229f7336(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_57BD9B8C343CC084 , NATIVE_4D52837A7046AE6F , NATIVE_310CE1A515347CAF , NATIVE_98853C18689BEDAF , NATIVE_FB7602F49E6000AF , NATIVE_7246567CF6CD9470 , NATIVE_A9C66E6AC83706E7 , NATIVE_3436DB57B84B5E1C , NATIVE_AF9AA0B9D00A8471 , NATIVE_55859C19CD8E1CCD , NATIVE_5FB5BA00410D724C , NATIVE_BD53AD92C66A760C , NATIVE_03132AF877BA181F , NATIVE_A2946A5D7AAFC2D9 , NATIVE_E4F53158E3322D5F , NATIVE_58642BCCF47904B3 , NATIVE_0A04236E7BF73602 , NATIVE_BD3A65F21C78270D , NATIVE_13BA052A9363A90D , NATIVE_BD7FF502948D962C , NATIVE_91482B3BE9340716 , NATIVE_74165EFBD0239506 , NATIVE_7D14A0C731C5B93E , NATIVE_EF2C5C38E86281FA , NATIVE_A403A429A93E8ADA , NATIVE_D204F07756CF27EE , NATIVE_D6B9BEBDE5819695 , NATIVE_2A80F2D74EC712CA , NATIVE_B4CDBBE73C38257A , NATIVE_0A1C90C8A53ABA0E , NATIVE_B1E2177F300BF323 , NATIVE_85D0D488229F7336] , } , } ,);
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
