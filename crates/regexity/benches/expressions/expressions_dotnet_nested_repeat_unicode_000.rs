//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_nested_repeat_unicode_000";
regexity::regex!(Native0, "(\\{season(\\:\\d+)?\\})", dialect = DotNet);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(\\{season(\\:\\d+)?\\})", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(?<full>\n    (?: [A-Za-z]: )? (?: [\\\\/][^\\\\/:*?\"\"<>|\\s]+ )+       # drive-rooted or UNC-like\n  |     [^\\\\/:*?\"\"<>|\\s]+ (?: [\\\\/][^\\\\/:*?\"\"<>|\\s]+ )+  # relative with at least one sep\n)",
    dialect = DotNet
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "(?<full>\n    (?: [A-Za-z]: )? (?: [\\\\/][^\\\\/:*?\"\"<>|\\s]+ )+       # drive-rooted or UNC-like\n  |     [^\\\\/:*?\"\"<>|\\s]+ (?: [\\\\/][^\\\\/:*?\"\"<>|\\s]+ )+  # relative with at least one sep\n)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "(?<min>\\d+(\\.\\d+)?)\\s*<>\\s*(?<max>\\d+(\\.\\d+)?)",
    dialect = DotNet
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "(?<min>\\d+(\\.\\d+)?)\\s*<>\\s*(?<max>\\d+(\\.\\d+)?)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(\\([\\p{IsCyrillic}\\W]+)(?:\\s/\\s(.+?))?\\)",
    dialect = DotNet
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "(\\([\\p{IsCyrillic}\\W]+)(?:\\s/\\s(.+?))?\\)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "([0-9A-F]+)(?:\\.\\.([0-9A-F]+))?\\s+;\\s+(\\w+)\\s+#.*",
    dialect = DotNet
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "([0-9A-F]+)(?:\\.\\.([0-9A-F]+))?\\s+;\\s+(\\w+)\\s+#.*",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "([0-9A-F]+)(?:\\.\\.([0-9A-F]+))?\\s*;\\s*(\\w+)\\s*#.*",
    dialect = DotNet
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "([0-9A-F]+)(?:\\.\\.([0-9A-F]+))?\\s*;\\s*(\\w+)\\s*#.*",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "([0-9A-F]+)(?:\\.\\.([0-9A-F]+))?\\s*;\\s*InCB\\s*;\\s*(\\w+)\\s*#.*",
    dialect = DotNet
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "([0-9A-F]+)(?:\\.\\.([0-9A-F]+))?\\s*;\\s*InCB\\s*;\\s*(\\w+)\\s*#.*",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "(?<type>\\w+)(\\((?<length>\\d+)(,(?<scale>\\d+))?\\))?( (?<qualifier>\\w+))?",
    dialect = DotNet
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "(?<type>\\w+)(\\((?<length>\\d+)(,(?<scale>\\d+))?\\))?( (?<qualifier>\\w+))?",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "(?<key>[^\\=\\&]+)(\\=(?<value>[^\\&]*))?",
    dialect = DotNet
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "(?<key>[^\\=\\&]+)(\\=(?<value>[^\\&]*))?",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "(?<assemblyName>[\\w\\.]+)(,\\s?Version=(?<assemblyVersion>\\d+\\.\\d+\\.\\d+\\.\\d+))?(,\\s?Culture=(?<assemblyCulture>\\w+))?(,\\s?PublicKeyToken=(?<publicKeyToken>\\w+))?",
    dialect = DotNet
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "(?<assemblyName>[\\w\\.]+)(,\\s?Version=(?<assemblyVersion>\\d+\\.\\d+\\.\\d+\\.\\d+))?(,\\s?Culture=(?<assemblyCulture>\\w+))?(,\\s?PublicKeyToken=(?<publicKeyToken>\\w+))?",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "([^\"'>/=\\s\\p{Cc}]+)(?:\\s*=\\s*(?:\"(.*?)\"|'(.*?)'|([^'\">\\s]+)))?",
    dialect = DotNet
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "([^\"'>/=\\s\\p{Cc}]+)(?:\\s*=\\s*(?:\"(.*?)\"|'(.*?)'|([^'\">\\s]+)))?",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "(\\d+)(?:[-–—](\\d+))?", dialect = DotNet);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "(\\d+)(?:[-–—](\\d+))?", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "(\\w+) ((?:\\w+=\".*?\"(?:, )?)+)(?:, )?",
    dialect = DotNet
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "(\\w+) ((?:\\w+=\".*?\"(?:, )?)+)(?:, )?",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "(?<scheme>[^:]+)://(((?<username>[^\\:\\?/]+)(\\:(?<password>[^@\\:\\?/]*))?\\@))?((?<hostname>(?:[^\\[/\\?\\:][^/\\?\\:]*)|(?:\\[[^\\]]+\\]))(\\:(?<port>\\d+))?)?((?<path>[^\\?]*))?(\\?(?<query>.+))?",
    dialect = DotNet
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "(?<scheme>[^:]+)://(((?<username>[^\\:\\?/]+)(\\:(?<password>[^@\\:\\?/]*))?\\@))?((?<hostname>(?:[^\\[/\\?\\:][^/\\?\\:]*)|(?:\\[[^\\]]+\\]))(\\:(?<port>\\d+))?)?((?<path>[^\\?]*))?(\\?(?<query>.+))?",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(.*?)operations/(?<id>[a-f0-9]{8}[-]([a-f0-9]{4}[-]){3}[a-f0-9]{12})",
    dialect = DotNet
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "(.*?)operations/(?<id>[a-f0-9]{8}[-]([a-f0-9]{4}[-]){3}[a-f0-9]{12})",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "(\\d+(?:\\.\\d*)?|\\.\\d+)e(-?\\d+)",
    dialect = DotNet
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "(\\d+(?:\\.\\d*)?|\\.\\d+)e(-?\\d+)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "(\\r\\n)+## Installer Hashes(\\r\\n.*)+## Highlights",
    dialect = DotNet
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "(\\r\\n)+## Installer Hashes(\\r\\n.*)+## Highlights",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "(?:Episodes?)+\\s*[:]+\\s*[:]*\\s+(\\d+(?:-\\d+)?)",
    dialect = DotNet
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "(?:Episodes?)+\\s*[:]+\\s*[:]*\\s+(\\d+(?:-\\d+)?)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "(?:Episodes?)+\\s*[:]*\\s+(\\d+(?:-\\d+)?)\\s*of\\s*([\\w?])",
    dialect = DotNet
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "(?:Episodes?)+\\s*[:]*\\s+(\\d+(?:-\\d+)?)\\s*of\\s*([\\w?])",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\d+(\\.*\\d+)+", dialect = DotNet);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\d+(\\.*\\d+)+", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\d+(\\.\\d+)+", dialect = DotNet);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\d+(\\.\\d+)+", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "d+(.d+)+", dialect = DotNet);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "d+(.d+)+", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "(?:Серии|Эпизод|Выпуски)+\\s*[:]*\\s+(\\d+(?:-\\d+)?)",
    dialect = DotNet
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "(?:Серии|Эпизод|Выпуски)+\\s*[:]*\\s+(\\d+(?:-\\d+)?)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "(?:Серии|Эпизод|Выпуски)+\\s*[:]*\\s+(\\d+(?:-\\d+)?)\\s*из\\s*([\\w?])",
    dialect = DotNet
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "(?:Серии|Эпизод|Выпуски)+\\s*[:]*\\s+(\\d+(?:-\\d+)?)\\s*из\\s*([\\w?])",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "(?:Серії|Серія|Серій|Епізоди?)+\\s*[:]*\\s+(\\d+(?:-\\d+)?)",
    dialect = DotNet
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "(?:Серії|Серія|Серій|Епізоди?)+\\s*[:]*\\s+(\\d+(?:-\\d+)?)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "(?:Серії|Серія|Серій|Епізоди?)+\\s*[:]*\\s+(\\d+(?:-\\d+)?)\\s*з\\s*([\\w?])",
    dialect = DotNet
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "(?:Серії|Серія|Серій|Епізоди?)+\\s*[:]*\\s+(\\d+(?:-\\d+)?)\\s*з\\s*([\\w?])",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "(?:\\[?[SsEe]\\d{2,4}){1,2}\\]?",
    dialect = DotNet
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "(?:\\[?[SsEe]\\d{2,4}){1,2}\\]?", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "(.*\\.)?(?<NetTypeName>.*)#(.*[/\\\\])?(?<CimClassName>.*)",
    dialect = DotNet
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "(.*\\.)?(?<NetTypeName>.*)#(.*[/\\\\])?(?<CimClassName>.*)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "(?<prefix>\\w+)?(?<equals>=?)'?\\{(?<paramName>\\w+)\\}'?,?",
    dialect = DotNet
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "(?<prefix>\\w+)?(?<equals>=?)'?\\{(?<paramName>\\w+)\\}'?,?",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "\\[(\\d+(\\+\\d+)?)\\s+из\\s+(\\d+(\\+\\d+)?)\\]",
    dialect = DotNet
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "\\[(\\d+(\\+\\d+)?)\\s+из\\s+(\\d+(\\+\\d+)?)\\]",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "\\%HYPERV\\%\\\\(?<id>[0-9a-fA-F]{8}\\-[0-9a-fA-F]{4}\\-[0-9a-fA-F]{4}\\-[0-9a-fA-F]{4}\\-[0-9a-fA-F]{12})(\\\\(?<path>.*))?",
    dialect = DotNet
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "\\%HYPERV\\%\\\\(?<id>[0-9a-fA-F]{8}\\-[0-9a-fA-F]{4}\\-[0-9a-fA-F]{4}\\-[0-9a-fA-F]{4}\\-[0-9a-fA-F]{12})(\\\\(?<path>.*))?",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "\\$(r|g|b)1(?:\\{(\\d+)\\})?", dialect = DotNet);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\$(r|g|b)1(?:\\{(\\d+)\\})?", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2883usize,
        id: "eb1b039a3254abfe",
        pattern: "(\\{season(\\:\\d+)?\\})",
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
        index: 1324usize,
        id: "fe2139fd01086408",
        pattern: "(?<full>\n    (?: [A-Za-z]: )? (?: [\\\\/][^\\\\/:*?\"\"<>|\\s]+ )+       # drive-rooted or UNC-like\n  |     [^\\\\/:*?\"\"<>|\\s]+ (?: [\\\\/][^\\\\/:*?\"\"<>|\\s]+ )+  # relative with at least one sep\n)",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/Microsoft.CmdPal.Common/Services/Sanitizer/FilenameMaskRuleProvider.cs",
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
        index: 1342usize,
        id: "dd6e149cb1c93453",
        pattern: "(?<min>\\d+(\\.\\d+)?)\\s*<>\\s*(?<max>\\d+(\\.\\d+)?)",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Datastore/Migration/168_custom_format_rework.cs",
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
        index: 2596usize,
        id: "c3ce1652eb86d8d3",
        pattern: "(\\([\\p{IsCyrillic}\\W]+)(?:\\s/\\s(.+?))?\\)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/RuTracker.cs",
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
        index: 2319usize,
        id: "e951efa1ff1ef703",
        pattern: "([0-9A-F]+)(?:\\.\\.([0-9A-F]+))?\\s+;\\s+(\\w+)\\s+#.*",
        engine: ".NET Regex",
        url: "https://github.com/AvaloniaUI/Avalonia/blob/27667c71d0cf90b38bb185f11173788a614d9dd3/src/tools/Avalonia.UnicodeTrieGenerator/UnicodeDataGenerator.cs",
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
        index: 2317usize,
        id: "d4961b0d61607c26",
        pattern: "([0-9A-F]+)(?:\\.\\.([0-9A-F]+))?\\s*;\\s*(\\w+)\\s*#.*",
        engine: ".NET Regex",
        url: "https://github.com/AvaloniaUI/Avalonia/blob/27667c71d0cf90b38bb185f11173788a614d9dd3/src/tools/Avalonia.UnicodeTrieGenerator/GraphemeBreakClassTrieGenerator.cs",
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
        index: 2318usize,
        id: "8409775de695532f",
        pattern: "([0-9A-F]+)(?:\\.\\.([0-9A-F]+))?\\s*;\\s*InCB\\s*;\\s*(\\w+)\\s*#.*",
        engine: ".NET Regex",
        url: "https://github.com/AvaloniaUI/Avalonia/blob/27667c71d0cf90b38bb185f11173788a614d9dd3/src/tools/Avalonia.UnicodeTrieGenerator/GraphemeBreakClassTrieGenerator.cs",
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
        index: 1372usize,
        id: "c508249e566369be",
        pattern: "(?<type>\\w+)(\\((?<length>\\d+)(,(?<scale>\\d+))?\\))?( (?<qualifier>\\w+))?",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/tools/sqlmetal/src/DbLinq/Util/IDataTypeExtensions.cs",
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
        index: 1333usize,
        id: "9a3e2bdfb40751ac",
        pattern: "(?<key>[^\\=\\&]+)(\\=(?<value>[^\\&]*))?",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/Duplicati/Library/Utility/UrlEncoding.cs",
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
        index: 1315usize,
        id: "cf5b1e82e3596295",
        pattern: "(?<assemblyName>[\\w\\.]+)(,\\s?Version=(?<assemblyVersion>\\d+\\.\\d+\\.\\d+\\.\\d+))?(,\\s?Culture=(?<assemblyCulture>\\w+))?(,\\s?PublicKeyToken=(?<publicKeyToken>\\w+))?",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/tools/xbuild/LoggerInfo.cs",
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
        index: 2460usize,
        id: "70fcb6d9a48ad431",
        pattern: "([^\"'>/=\\s\\p{Cc}]+)(?:\\s*=\\s*(?:\"(.*?)\"|'(.*?)'|([^'\">\\s]+)))?",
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
        index: 2728usize,
        id: "4da12a10275daad6",
        pattern: "(\\d+)(?:[-–—](\\d+))?",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Anilibria.cs",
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
        index: 2850usize,
        id: "d732eb6d3719309a",
        pattern: "(\\w+) ((?:\\w+=\".*?\"(?:, )?)+)(?:, )?",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Accounts/Authentication/Utilities/ClaimsChallengeUtilities.cs",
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
        index: 1357usize,
        id: "0627f120fb58eb34",
        pattern: "(?<scheme>[^:]+)://(((?<username>[^\\:\\?/]+)(\\:(?<password>[^@\\:\\?/]*))?\\@))?((?<hostname>(?:[^\\[/\\?\\:][^/\\?\\:]*)|(?:\\[[^\\]]+\\]))(\\:(?<port>\\d+))?)?((?<path>[^\\?]*))?(\\?(?<query>.+))?",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/Duplicati/Library/Utility/RelaxedUri.cs",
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
        index: 689usize,
        id: "17ea1aeaa97e3612",
        pattern: "(.*?)operations/(?<id>[a-f0-9]{8}[-]([a-f0-9]{4}[-]){3}[a-f0-9]{12})",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Network/Network/Common/NetworkBaseCmdlet.cs",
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
        index: 2717usize,
        id: "1f309b4ea95096f2",
        pattern: "(\\d+(?:\\.\\d*)?|\\.\\d+)e(-?\\d+)",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/ext/Microsoft.CmdPal.Ext.Calc/Helper/CalculateHelper.cs",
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
        index: 2813usize,
        id: "7ff65c6faf6b84bc",
        pattern: "(\\r\\n)+## Installer Hashes(\\r\\n.*)+## Highlights",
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
        index: 909usize,
        id: "8fd03269de2a8365",
        pattern: "(?:Episodes?)+\\s*[:]+\\s*[:]*\\s+(\\d+(?:-\\d+)?)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Toloka.cs",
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
        index: 908usize,
        id: "c4aed21f813382a5",
        pattern: "(?:Episodes?)+\\s*[:]*\\s+(\\d+(?:-\\d+)?)\\s*of\\s*([\\w?])",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Toloka.cs",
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
        index: 8020usize,
        id: "9320bebec733d35b",
        pattern: "\\d+(\\.*\\d+)+",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/tools/mkbundle/mkbundle.cs",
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
        index: 8022usize,
        id: "b0e173274f5ede81",
        pattern: "\\d+(\\.\\d+)+",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/tools/mkbundle/mkbundle.cs",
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
        index: 13176usize,
        id: "20c182a31b919d3f",
        pattern: "d+(.d+)+",
        engine: ".NET Regex",
        url: "https://github.com/fsprojects/FAKE/blob/e8e1cae79e3573167d7421c622b51adc8c536004/src/legacy/FakeLib/EnvironmentHelper.fs",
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
        index: 1118usize,
        id: "09a2f449d4c09641",
        pattern: "(?:Серии|Эпизод|Выпуски)+\\s*[:]*\\s+(\\d+(?:-\\d+)?)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/RuTracker.cs",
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
        index: 1119usize,
        id: "64cbddbee0f8ba7b",
        pattern: "(?:Серии|Эпизод|Выпуски)+\\s*[:]*\\s+(\\d+(?:-\\d+)?)\\s*из\\s*([\\w?])",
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
        index: 1120usize,
        id: "052a1c932c833ec2",
        pattern: "(?:Серії|Серія|Серій|Епізоди?)+\\s*[:]*\\s+(\\d+(?:-\\d+)?)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Toloka.cs",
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
        index: 1121usize,
        id: "592ce8b761885b9e",
        pattern: "(?:Серії|Серія|Серій|Епізоди?)+\\s*[:]*\\s+(\\d+(?:-\\d+)?)\\s*з\\s*([\\w?])",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Toloka.cs",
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
        index: 989usize,
        id: "aaa750dbf1b47004",
        pattern: "(?:\\[?[SsEe]\\d{2,4}){1,2}\\]?",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/BrasilTracker.cs",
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
        index: 694usize,
        id: "b471797d62279e8d",
        pattern: "(.*\\.)?(?<NetTypeName>.*)#(.*[/\\\\])?(?<CimClassName>.*)",
        engine: ".NET Regex",
        url: "https://github.com/PowerShell/PowerShell/blob/5e7d60bac8b5cfe798e92188882a774d19cf1642/src/System.Management.Automation/engine/ParameterSetInfo.cs",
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
        index: 1354usize,
        id: "a483acda3c24d836",
        pattern: "(?<prefix>\\w+)?(?<equals>=?)'?\\{(?<paramName>\\w+)\\}'?,?",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/kiota/blob/02a60a87c7c9742bdf2be9fb39f71d37f0b0a464/src/Kiota.Builder/Extensions/OpenApiUrlTreeNodeExtensions.cs",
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
        index: 7364usize,
        id: "df7f06610e63120a",
        pattern: "\\[(\\d+(\\+\\d+)?)\\s+из\\s+(\\d+(\\+\\d+)?)\\]",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/RuTracker.cs",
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
        index: 6357usize,
        id: "5c1059360e78ce50",
        pattern: "\\%HYPERV\\%\\\\(?<id>[0-9a-fA-F]{8}\\-[0-9a-fA-F]{4}\\-[0-9a-fA-F]{4}\\-[0-9a-fA-F]{4}\\-[0-9a-fA-F]{12})(\\\\(?<path>.*))?",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/Duplicati/Library/Modules/Builtin/HyperVOptions.cs",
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
        index: 6265usize,
        id: "ee4ffaf9d203d86d",
        pattern: "\\$(r|g|b)1(?:\\{(\\d+)\\})?",
        engine: ".NET Regex",
        url: "https://github.com/ShareX/ShareX/blob/20048db1370f59cf26d6aa86fa7bee4ee8ec49aa/ShareX.Avalonia/Windows/ScreenColorPickerTextFormatter.cs",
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
    fn setup_native_eb1b039a3254abfe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EB1B039A3254ABFE,
        GROUP_NAME,
        "count_dotnet_season_d_eb1b039a3254abfe"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eb1b039a3254abfe)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eb1b039a3254abfe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eb1b039a3254abfe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eb1b039a3254abfe)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eb1b039a3254abfe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eb1b039a3254abfe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eb1b039a3254abfe)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eb1b039a3254abfe)]
    #[bench::space_run(args = (8usize), setup = setup_native_eb1b039a3254abfe)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eb1b039a3254abfe)]
    #[bench::alternating(args = (10usize), setup = setup_native_eb1b039a3254abfe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eb1b039a3254abfe)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eb1b039a3254abfe)]
    fn native_eb1b039a3254abfe(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eb1b039a3254abfe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eb1b039a3254abfe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EB1B039A3254ABFE,
        GROUP_NAME,
        "count_rust_season_d_eb1b039a3254abfe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eb1b039a3254abfe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eb1b039a3254abfe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eb1b039a3254abfe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eb1b039a3254abfe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eb1b039a3254abfe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eb1b039a3254abfe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eb1b039a3254abfe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eb1b039a3254abfe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eb1b039a3254abfe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eb1b039a3254abfe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eb1b039a3254abfe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eb1b039a3254abfe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eb1b039a3254abfe)]
    fn rust_eb1b039a3254abfe(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eb1b039a3254abfe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eb1b039a3254abfe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EB1B039A3254ABFE,
        GROUP_NAME,
        "count_rust_season_d_eb1b039a3254abfe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eb1b039a3254abfe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eb1b039a3254abfe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eb1b039a3254abfe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eb1b039a3254abfe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eb1b039a3254abfe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eb1b039a3254abfe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eb1b039a3254abfe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eb1b039a3254abfe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eb1b039a3254abfe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eb1b039a3254abfe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eb1b039a3254abfe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eb1b039a3254abfe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eb1b039a3254abfe)]
    fn reference_eb1b039a3254abfe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eb1b039a3254abfe"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fe2139fd01086408(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FE2139FD01086408,
        GROUP_NAME,
        "count_dotnet_full_a_za_z_fe2139fd01086408"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fe2139fd01086408)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fe2139fd01086408)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fe2139fd01086408)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fe2139fd01086408)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fe2139fd01086408)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fe2139fd01086408)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fe2139fd01086408)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fe2139fd01086408)]
    #[bench::space_run(args = (8usize), setup = setup_native_fe2139fd01086408)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fe2139fd01086408)]
    #[bench::alternating(args = (10usize), setup = setup_native_fe2139fd01086408)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fe2139fd01086408)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fe2139fd01086408)]
    fn native_fe2139fd01086408(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fe2139fd01086408"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fe2139fd01086408(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FE2139FD01086408,
        GROUP_NAME,
        "count_rust_full_a_za_z_fe2139fd01086408"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fe2139fd01086408)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fe2139fd01086408)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fe2139fd01086408)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fe2139fd01086408)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fe2139fd01086408)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fe2139fd01086408)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fe2139fd01086408)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fe2139fd01086408)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fe2139fd01086408)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fe2139fd01086408)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fe2139fd01086408)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fe2139fd01086408)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fe2139fd01086408)]
    fn rust_fe2139fd01086408(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fe2139fd01086408"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fe2139fd01086408(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FE2139FD01086408,
        GROUP_NAME,
        "count_rust_full_a_za_z_fe2139fd01086408"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fe2139fd01086408)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fe2139fd01086408)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fe2139fd01086408)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fe2139fd01086408)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fe2139fd01086408)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fe2139fd01086408)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fe2139fd01086408)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fe2139fd01086408)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fe2139fd01086408)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fe2139fd01086408)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fe2139fd01086408)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fe2139fd01086408)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fe2139fd01086408)]
    fn reference_fe2139fd01086408(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fe2139fd01086408"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dd6e149cb1c93453(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DD6E149CB1C93453,
        GROUP_NAME,
        "count_dotnet_min_d_d_s_dd6e149cb1c93453"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dd6e149cb1c93453)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dd6e149cb1c93453)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dd6e149cb1c93453)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dd6e149cb1c93453)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dd6e149cb1c93453)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dd6e149cb1c93453)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dd6e149cb1c93453)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dd6e149cb1c93453)]
    #[bench::space_run(args = (8usize), setup = setup_native_dd6e149cb1c93453)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dd6e149cb1c93453)]
    #[bench::alternating(args = (10usize), setup = setup_native_dd6e149cb1c93453)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dd6e149cb1c93453)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dd6e149cb1c93453)]
    fn native_dd6e149cb1c93453(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dd6e149cb1c93453"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dd6e149cb1c93453(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DD6E149CB1C93453,
        GROUP_NAME,
        "count_rust_min_d_d_s_dd6e149cb1c93453"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dd6e149cb1c93453)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dd6e149cb1c93453)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dd6e149cb1c93453)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dd6e149cb1c93453)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dd6e149cb1c93453)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dd6e149cb1c93453)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dd6e149cb1c93453)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dd6e149cb1c93453)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dd6e149cb1c93453)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dd6e149cb1c93453)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dd6e149cb1c93453)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dd6e149cb1c93453)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dd6e149cb1c93453)]
    fn rust_dd6e149cb1c93453(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dd6e149cb1c93453"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dd6e149cb1c93453(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DD6E149CB1C93453,
        GROUP_NAME,
        "count_rust_min_d_d_s_dd6e149cb1c93453"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dd6e149cb1c93453)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dd6e149cb1c93453)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dd6e149cb1c93453)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dd6e149cb1c93453)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dd6e149cb1c93453)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dd6e149cb1c93453)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dd6e149cb1c93453)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dd6e149cb1c93453)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dd6e149cb1c93453)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dd6e149cb1c93453)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dd6e149cb1c93453)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dd6e149cb1c93453)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dd6e149cb1c93453)]
    fn reference_dd6e149cb1c93453(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dd6e149cb1c93453"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c3ce1652eb86d8d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C3CE1652EB86D8D3,
        GROUP_NAME,
        "count_dotnet_p_iscyrillic_w_s_c3ce1652eb86d8d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c3ce1652eb86d8d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c3ce1652eb86d8d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c3ce1652eb86d8d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c3ce1652eb86d8d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c3ce1652eb86d8d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c3ce1652eb86d8d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c3ce1652eb86d8d3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c3ce1652eb86d8d3)]
    #[bench::space_run(args = (8usize), setup = setup_native_c3ce1652eb86d8d3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c3ce1652eb86d8d3)]
    #[bench::alternating(args = (10usize), setup = setup_native_c3ce1652eb86d8d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c3ce1652eb86d8d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c3ce1652eb86d8d3)]
    fn native_c3ce1652eb86d8d3(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c3ce1652eb86d8d3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c3ce1652eb86d8d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C3CE1652EB86D8D3,
        GROUP_NAME,
        "count_rust_p_iscyrillic_w_s_c3ce1652eb86d8d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c3ce1652eb86d8d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c3ce1652eb86d8d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c3ce1652eb86d8d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c3ce1652eb86d8d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c3ce1652eb86d8d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c3ce1652eb86d8d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c3ce1652eb86d8d3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c3ce1652eb86d8d3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c3ce1652eb86d8d3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c3ce1652eb86d8d3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c3ce1652eb86d8d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c3ce1652eb86d8d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c3ce1652eb86d8d3)]
    fn rust_c3ce1652eb86d8d3(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c3ce1652eb86d8d3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c3ce1652eb86d8d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C3CE1652EB86D8D3,
        GROUP_NAME,
        "count_rust_p_iscyrillic_w_s_c3ce1652eb86d8d3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c3ce1652eb86d8d3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c3ce1652eb86d8d3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c3ce1652eb86d8d3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c3ce1652eb86d8d3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c3ce1652eb86d8d3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c3ce1652eb86d8d3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c3ce1652eb86d8d3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c3ce1652eb86d8d3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c3ce1652eb86d8d3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c3ce1652eb86d8d3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c3ce1652eb86d8d3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c3ce1652eb86d8d3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c3ce1652eb86d8d3)]
    fn reference_c3ce1652eb86d8d3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c3ce1652eb86d8d3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e951efa1ff1ef703(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E951EFA1FF1EF703,
        GROUP_NAME,
        "count_dotnet_0_9a_f_0_e951efa1ff1ef703"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e951efa1ff1ef703)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e951efa1ff1ef703)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e951efa1ff1ef703)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e951efa1ff1ef703)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e951efa1ff1ef703)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e951efa1ff1ef703)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e951efa1ff1ef703)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e951efa1ff1ef703)]
    #[bench::space_run(args = (8usize), setup = setup_native_e951efa1ff1ef703)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e951efa1ff1ef703)]
    #[bench::alternating(args = (10usize), setup = setup_native_e951efa1ff1ef703)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e951efa1ff1ef703)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e951efa1ff1ef703)]
    fn native_e951efa1ff1ef703(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e951efa1ff1ef703"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e951efa1ff1ef703(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E951EFA1FF1EF703,
        GROUP_NAME,
        "count_rust_0_9a_f_0_e951efa1ff1ef703"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e951efa1ff1ef703)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e951efa1ff1ef703)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e951efa1ff1ef703)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e951efa1ff1ef703)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e951efa1ff1ef703)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e951efa1ff1ef703)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e951efa1ff1ef703)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e951efa1ff1ef703)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e951efa1ff1ef703)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e951efa1ff1ef703)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e951efa1ff1ef703)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e951efa1ff1ef703)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e951efa1ff1ef703)]
    fn rust_e951efa1ff1ef703(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e951efa1ff1ef703"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e951efa1ff1ef703(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E951EFA1FF1EF703,
        GROUP_NAME,
        "count_rust_0_9a_f_0_e951efa1ff1ef703"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e951efa1ff1ef703)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e951efa1ff1ef703)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e951efa1ff1ef703)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e951efa1ff1ef703)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e951efa1ff1ef703)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e951efa1ff1ef703)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e951efa1ff1ef703)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e951efa1ff1ef703)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e951efa1ff1ef703)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e951efa1ff1ef703)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e951efa1ff1ef703)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e951efa1ff1ef703)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e951efa1ff1ef703)]
    fn reference_e951efa1ff1ef703(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e951efa1ff1ef703"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d4961b0d61607c26(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D4961B0D61607C26,
        GROUP_NAME,
        "count_dotnet_0_9a_f_0_d4961b0d61607c26"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d4961b0d61607c26)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d4961b0d61607c26)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d4961b0d61607c26)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d4961b0d61607c26)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d4961b0d61607c26)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d4961b0d61607c26)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d4961b0d61607c26)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d4961b0d61607c26)]
    #[bench::space_run(args = (8usize), setup = setup_native_d4961b0d61607c26)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d4961b0d61607c26)]
    #[bench::alternating(args = (10usize), setup = setup_native_d4961b0d61607c26)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d4961b0d61607c26)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d4961b0d61607c26)]
    fn native_d4961b0d61607c26(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d4961b0d61607c26"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d4961b0d61607c26(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D4961B0D61607C26,
        GROUP_NAME,
        "count_rust_0_9a_f_0_d4961b0d61607c26"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d4961b0d61607c26)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d4961b0d61607c26)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d4961b0d61607c26)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d4961b0d61607c26)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d4961b0d61607c26)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d4961b0d61607c26)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d4961b0d61607c26)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d4961b0d61607c26)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d4961b0d61607c26)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d4961b0d61607c26)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d4961b0d61607c26)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d4961b0d61607c26)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d4961b0d61607c26)]
    fn rust_d4961b0d61607c26(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d4961b0d61607c26"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d4961b0d61607c26(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D4961B0D61607C26,
        GROUP_NAME,
        "count_rust_0_9a_f_0_d4961b0d61607c26"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d4961b0d61607c26)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d4961b0d61607c26)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d4961b0d61607c26)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d4961b0d61607c26)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d4961b0d61607c26)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d4961b0d61607c26)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d4961b0d61607c26)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d4961b0d61607c26)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d4961b0d61607c26)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d4961b0d61607c26)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d4961b0d61607c26)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d4961b0d61607c26)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d4961b0d61607c26)]
    fn reference_d4961b0d61607c26(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d4961b0d61607c26"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8409775de695532f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8409775DE695532F,
        GROUP_NAME,
        "count_dotnet_0_9a_f_0_8409775de695532f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8409775de695532f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8409775de695532f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8409775de695532f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8409775de695532f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8409775de695532f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8409775de695532f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8409775de695532f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8409775de695532f)]
    #[bench::space_run(args = (8usize), setup = setup_native_8409775de695532f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8409775de695532f)]
    #[bench::alternating(args = (10usize), setup = setup_native_8409775de695532f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8409775de695532f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8409775de695532f)]
    fn native_8409775de695532f(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8409775de695532f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8409775de695532f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8409775DE695532F,
        GROUP_NAME,
        "count_rust_0_9a_f_0_8409775de695532f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8409775de695532f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8409775de695532f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8409775de695532f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8409775de695532f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8409775de695532f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8409775de695532f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8409775de695532f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8409775de695532f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8409775de695532f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8409775de695532f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8409775de695532f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8409775de695532f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8409775de695532f)]
    fn rust_8409775de695532f(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8409775de695532f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8409775de695532f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8409775DE695532F,
        GROUP_NAME,
        "count_rust_0_9a_f_0_8409775de695532f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8409775de695532f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8409775de695532f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8409775de695532f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8409775de695532f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8409775de695532f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8409775de695532f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8409775de695532f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8409775de695532f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8409775de695532f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8409775de695532f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8409775de695532f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8409775de695532f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8409775de695532f)]
    fn reference_8409775de695532f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8409775de695532f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c508249e566369be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C508249E566369BE,
        GROUP_NAME,
        "count_dotnet_type_w_length_d_c508249e566369be"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c508249e566369be)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c508249e566369be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c508249e566369be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c508249e566369be)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c508249e566369be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c508249e566369be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c508249e566369be)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c508249e566369be)]
    #[bench::space_run(args = (8usize), setup = setup_native_c508249e566369be)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c508249e566369be)]
    #[bench::alternating(args = (10usize), setup = setup_native_c508249e566369be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c508249e566369be)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c508249e566369be)]
    fn native_c508249e566369be(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c508249e566369be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c508249e566369be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C508249E566369BE,
        GROUP_NAME,
        "count_rust_type_w_length_d_c508249e566369be"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c508249e566369be)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c508249e566369be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c508249e566369be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c508249e566369be)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c508249e566369be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c508249e566369be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c508249e566369be)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c508249e566369be)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c508249e566369be)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c508249e566369be)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c508249e566369be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c508249e566369be)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c508249e566369be)]
    fn rust_c508249e566369be(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c508249e566369be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c508249e566369be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C508249E566369BE,
        GROUP_NAME,
        "count_rust_type_w_length_d_c508249e566369be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c508249e566369be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c508249e566369be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c508249e566369be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c508249e566369be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c508249e566369be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c508249e566369be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c508249e566369be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c508249e566369be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c508249e566369be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c508249e566369be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c508249e566369be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c508249e566369be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c508249e566369be)]
    fn reference_c508249e566369be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c508249e566369be"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9a3e2bdfb40751ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9A3E2BDFB40751AC,
        GROUP_NAME,
        "count_dotnet_key_value_9a3e2bdfb40751ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9a3e2bdfb40751ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9a3e2bdfb40751ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9a3e2bdfb40751ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9a3e2bdfb40751ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9a3e2bdfb40751ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9a3e2bdfb40751ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9a3e2bdfb40751ac)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9a3e2bdfb40751ac)]
    #[bench::space_run(args = (8usize), setup = setup_native_9a3e2bdfb40751ac)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9a3e2bdfb40751ac)]
    #[bench::alternating(args = (10usize), setup = setup_native_9a3e2bdfb40751ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9a3e2bdfb40751ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9a3e2bdfb40751ac)]
    fn native_9a3e2bdfb40751ac(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9a3e2bdfb40751ac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9a3e2bdfb40751ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9A3E2BDFB40751AC,
        GROUP_NAME,
        "count_rust_key_value_9a3e2bdfb40751ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9a3e2bdfb40751ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9a3e2bdfb40751ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9a3e2bdfb40751ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9a3e2bdfb40751ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9a3e2bdfb40751ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9a3e2bdfb40751ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9a3e2bdfb40751ac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9a3e2bdfb40751ac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9a3e2bdfb40751ac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9a3e2bdfb40751ac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9a3e2bdfb40751ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9a3e2bdfb40751ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9a3e2bdfb40751ac)]
    fn rust_9a3e2bdfb40751ac(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9a3e2bdfb40751ac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9a3e2bdfb40751ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9A3E2BDFB40751AC,
        GROUP_NAME,
        "count_rust_key_value_9a3e2bdfb40751ac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9a3e2bdfb40751ac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9a3e2bdfb40751ac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9a3e2bdfb40751ac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9a3e2bdfb40751ac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9a3e2bdfb40751ac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9a3e2bdfb40751ac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9a3e2bdfb40751ac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9a3e2bdfb40751ac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9a3e2bdfb40751ac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9a3e2bdfb40751ac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9a3e2bdfb40751ac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9a3e2bdfb40751ac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9a3e2bdfb40751ac)]
    fn reference_9a3e2bdfb40751ac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9a3e2bdfb40751ac"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cf5b1e82e3596295(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CF5B1E82E3596295,
        GROUP_NAME,
        "count_dotnet_assemblyname_w_s_version_cf5b1e82e3596295"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cf5b1e82e3596295)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cf5b1e82e3596295)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cf5b1e82e3596295)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cf5b1e82e3596295)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cf5b1e82e3596295)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cf5b1e82e3596295)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cf5b1e82e3596295)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cf5b1e82e3596295)]
    #[bench::space_run(args = (8usize), setup = setup_native_cf5b1e82e3596295)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cf5b1e82e3596295)]
    #[bench::alternating(args = (10usize), setup = setup_native_cf5b1e82e3596295)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cf5b1e82e3596295)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cf5b1e82e3596295)]
    fn native_cf5b1e82e3596295(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cf5b1e82e3596295"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf5b1e82e3596295(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CF5B1E82E3596295,
        GROUP_NAME,
        "count_rust_assemblyname_w_s_version_cf5b1e82e3596295"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cf5b1e82e3596295)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf5b1e82e3596295)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf5b1e82e3596295)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf5b1e82e3596295)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf5b1e82e3596295)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf5b1e82e3596295)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf5b1e82e3596295)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf5b1e82e3596295)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf5b1e82e3596295)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf5b1e82e3596295)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf5b1e82e3596295)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf5b1e82e3596295)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf5b1e82e3596295)]
    fn rust_cf5b1e82e3596295(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf5b1e82e3596295"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf5b1e82e3596295(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF5B1E82E3596295,
        GROUP_NAME,
        "count_rust_assemblyname_w_s_version_cf5b1e82e3596295"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf5b1e82e3596295)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf5b1e82e3596295)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf5b1e82e3596295)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf5b1e82e3596295)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf5b1e82e3596295)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf5b1e82e3596295)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf5b1e82e3596295)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf5b1e82e3596295)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf5b1e82e3596295)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf5b1e82e3596295)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf5b1e82e3596295)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf5b1e82e3596295)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf5b1e82e3596295)]
    fn reference_cf5b1e82e3596295(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf5b1e82e3596295"
        );
        std::hint::black_box(result)
    }
    fn setup_native_70fcb6d9a48ad431(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_70FCB6D9A48AD431,
        GROUP_NAME,
        "count_dotnet_s_p_cc_s_70fcb6d9a48ad431"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_70fcb6d9a48ad431)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_70fcb6d9a48ad431)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_70fcb6d9a48ad431)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_70fcb6d9a48ad431)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_70fcb6d9a48ad431)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_70fcb6d9a48ad431)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_70fcb6d9a48ad431)]
    #[bench::zero_run(args = (7usize), setup = setup_native_70fcb6d9a48ad431)]
    #[bench::space_run(args = (8usize), setup = setup_native_70fcb6d9a48ad431)]
    #[bench::newline_run(args = (9usize), setup = setup_native_70fcb6d9a48ad431)]
    #[bench::alternating(args = (10usize), setup = setup_native_70fcb6d9a48ad431)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_70fcb6d9a48ad431)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_70fcb6d9a48ad431)]
    fn native_70fcb6d9a48ad431(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_70fcb6d9a48ad431"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_70fcb6d9a48ad431(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_70FCB6D9A48AD431,
        GROUP_NAME,
        "count_rust_s_p_cc_s_70fcb6d9a48ad431"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_70fcb6d9a48ad431)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_70fcb6d9a48ad431)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_70fcb6d9a48ad431)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_70fcb6d9a48ad431)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_70fcb6d9a48ad431)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_70fcb6d9a48ad431)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_70fcb6d9a48ad431)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_70fcb6d9a48ad431)]
    #[bench::space_run(args = (8usize), setup = setup_rust_70fcb6d9a48ad431)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_70fcb6d9a48ad431)]
    #[bench::alternating(args = (10usize), setup = setup_rust_70fcb6d9a48ad431)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_70fcb6d9a48ad431)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_70fcb6d9a48ad431)]
    fn rust_70fcb6d9a48ad431(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_70fcb6d9a48ad431"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_70fcb6d9a48ad431(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_70FCB6D9A48AD431,
        GROUP_NAME,
        "count_rust_s_p_cc_s_70fcb6d9a48ad431"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_70fcb6d9a48ad431)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_70fcb6d9a48ad431)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_70fcb6d9a48ad431)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_70fcb6d9a48ad431)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_70fcb6d9a48ad431)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_70fcb6d9a48ad431)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_70fcb6d9a48ad431)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_70fcb6d9a48ad431)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_70fcb6d9a48ad431)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_70fcb6d9a48ad431)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_70fcb6d9a48ad431)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_70fcb6d9a48ad431)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_70fcb6d9a48ad431)]
    fn reference_70fcb6d9a48ad431(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_70fcb6d9a48ad431"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4da12a10275daad6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4DA12A10275DAAD6,
        GROUP_NAME,
        "count_dotnet_d_d_4da12a10275daad6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4da12a10275daad6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4da12a10275daad6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4da12a10275daad6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4da12a10275daad6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4da12a10275daad6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4da12a10275daad6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4da12a10275daad6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4da12a10275daad6)]
    #[bench::space_run(args = (8usize), setup = setup_native_4da12a10275daad6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4da12a10275daad6)]
    #[bench::alternating(args = (10usize), setup = setup_native_4da12a10275daad6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4da12a10275daad6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4da12a10275daad6)]
    fn native_4da12a10275daad6(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4da12a10275daad6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4da12a10275daad6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4DA12A10275DAAD6, GROUP_NAME, "count_rust_d_d_4da12a10275daad6")]
    #[bench::empty(args = (0usize), setup = setup_rust_4da12a10275daad6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4da12a10275daad6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4da12a10275daad6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4da12a10275daad6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4da12a10275daad6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4da12a10275daad6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4da12a10275daad6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4da12a10275daad6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4da12a10275daad6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4da12a10275daad6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4da12a10275daad6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4da12a10275daad6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4da12a10275daad6)]
    fn rust_4da12a10275daad6(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4da12a10275daad6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4da12a10275daad6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4DA12A10275DAAD6,
        GROUP_NAME,
        "count_rust_d_d_4da12a10275daad6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4da12a10275daad6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4da12a10275daad6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4da12a10275daad6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4da12a10275daad6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4da12a10275daad6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4da12a10275daad6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4da12a10275daad6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4da12a10275daad6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4da12a10275daad6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4da12a10275daad6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4da12a10275daad6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4da12a10275daad6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4da12a10275daad6)]
    fn reference_4da12a10275daad6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4da12a10275daad6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d732eb6d3719309a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D732EB6D3719309A,
        GROUP_NAME,
        "count_dotnet_w_w_d732eb6d3719309a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d732eb6d3719309a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d732eb6d3719309a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d732eb6d3719309a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d732eb6d3719309a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d732eb6d3719309a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d732eb6d3719309a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d732eb6d3719309a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d732eb6d3719309a)]
    #[bench::space_run(args = (8usize), setup = setup_native_d732eb6d3719309a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d732eb6d3719309a)]
    #[bench::alternating(args = (10usize), setup = setup_native_d732eb6d3719309a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d732eb6d3719309a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d732eb6d3719309a)]
    fn native_d732eb6d3719309a(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d732eb6d3719309a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d732eb6d3719309a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D732EB6D3719309A, GROUP_NAME, "count_rust_w_w_d732eb6d3719309a")]
    #[bench::empty(args = (0usize), setup = setup_rust_d732eb6d3719309a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d732eb6d3719309a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d732eb6d3719309a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d732eb6d3719309a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d732eb6d3719309a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d732eb6d3719309a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d732eb6d3719309a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d732eb6d3719309a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d732eb6d3719309a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d732eb6d3719309a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d732eb6d3719309a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d732eb6d3719309a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d732eb6d3719309a)]
    fn rust_d732eb6d3719309a(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d732eb6d3719309a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d732eb6d3719309a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D732EB6D3719309A,
        GROUP_NAME,
        "count_rust_w_w_d732eb6d3719309a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d732eb6d3719309a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d732eb6d3719309a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d732eb6d3719309a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d732eb6d3719309a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d732eb6d3719309a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d732eb6d3719309a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d732eb6d3719309a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d732eb6d3719309a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d732eb6d3719309a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d732eb6d3719309a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d732eb6d3719309a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d732eb6d3719309a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d732eb6d3719309a)]
    fn reference_d732eb6d3719309a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d732eb6d3719309a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0627f120fb58eb34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0627F120FB58EB34,
        GROUP_NAME,
        "count_dotnet_scheme_username_password_hos_0627f120fb58eb34"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0627f120fb58eb34)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0627f120fb58eb34)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0627f120fb58eb34)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0627f120fb58eb34)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0627f120fb58eb34)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0627f120fb58eb34)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0627f120fb58eb34)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0627f120fb58eb34)]
    #[bench::space_run(args = (8usize), setup = setup_native_0627f120fb58eb34)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0627f120fb58eb34)]
    #[bench::alternating(args = (10usize), setup = setup_native_0627f120fb58eb34)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0627f120fb58eb34)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0627f120fb58eb34)]
    fn native_0627f120fb58eb34(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0627f120fb58eb34"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0627f120fb58eb34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0627F120FB58EB34,
        GROUP_NAME,
        "count_rust_scheme_username_password_hos_0627f120fb58eb34"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0627f120fb58eb34)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0627f120fb58eb34)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0627f120fb58eb34)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0627f120fb58eb34)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0627f120fb58eb34)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0627f120fb58eb34)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0627f120fb58eb34)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0627f120fb58eb34)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0627f120fb58eb34)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0627f120fb58eb34)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0627f120fb58eb34)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0627f120fb58eb34)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0627f120fb58eb34)]
    fn rust_0627f120fb58eb34(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0627f120fb58eb34"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0627f120fb58eb34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0627F120FB58EB34,
        GROUP_NAME,
        "count_rust_scheme_username_password_hos_0627f120fb58eb34"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0627f120fb58eb34)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0627f120fb58eb34)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0627f120fb58eb34)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0627f120fb58eb34)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0627f120fb58eb34)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0627f120fb58eb34)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0627f120fb58eb34)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0627f120fb58eb34)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0627f120fb58eb34)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0627f120fb58eb34)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0627f120fb58eb34)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0627f120fb58eb34)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0627f120fb58eb34)]
    fn reference_0627f120fb58eb34(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0627f120fb58eb34"
        );
        std::hint::black_box(result)
    }
    fn setup_native_17ea1aeaa97e3612(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_17EA1AEAA97E3612,
        GROUP_NAME,
        "count_dotnet_operations_id_a_f0_17ea1aeaa97e3612"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_17ea1aeaa97e3612)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_17ea1aeaa97e3612)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_17ea1aeaa97e3612)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_17ea1aeaa97e3612)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_17ea1aeaa97e3612)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_17ea1aeaa97e3612)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_17ea1aeaa97e3612)]
    #[bench::zero_run(args = (7usize), setup = setup_native_17ea1aeaa97e3612)]
    #[bench::space_run(args = (8usize), setup = setup_native_17ea1aeaa97e3612)]
    #[bench::newline_run(args = (9usize), setup = setup_native_17ea1aeaa97e3612)]
    #[bench::alternating(args = (10usize), setup = setup_native_17ea1aeaa97e3612)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_17ea1aeaa97e3612)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_17ea1aeaa97e3612)]
    fn native_17ea1aeaa97e3612(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_17ea1aeaa97e3612"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_17ea1aeaa97e3612(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_17EA1AEAA97E3612,
        GROUP_NAME,
        "count_rust_operations_id_a_f0_17ea1aeaa97e3612"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_17ea1aeaa97e3612)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_17ea1aeaa97e3612)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_17ea1aeaa97e3612)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_17ea1aeaa97e3612)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_17ea1aeaa97e3612)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_17ea1aeaa97e3612)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_17ea1aeaa97e3612)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_17ea1aeaa97e3612)]
    #[bench::space_run(args = (8usize), setup = setup_rust_17ea1aeaa97e3612)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_17ea1aeaa97e3612)]
    #[bench::alternating(args = (10usize), setup = setup_rust_17ea1aeaa97e3612)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_17ea1aeaa97e3612)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_17ea1aeaa97e3612)]
    fn rust_17ea1aeaa97e3612(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_17ea1aeaa97e3612"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_17ea1aeaa97e3612(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_17EA1AEAA97E3612,
        GROUP_NAME,
        "count_rust_operations_id_a_f0_17ea1aeaa97e3612"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_17ea1aeaa97e3612)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_17ea1aeaa97e3612)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_17ea1aeaa97e3612)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_17ea1aeaa97e3612)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_17ea1aeaa97e3612)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_17ea1aeaa97e3612)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_17ea1aeaa97e3612)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_17ea1aeaa97e3612)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_17ea1aeaa97e3612)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_17ea1aeaa97e3612)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_17ea1aeaa97e3612)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_17ea1aeaa97e3612)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_17ea1aeaa97e3612)]
    fn reference_17ea1aeaa97e3612(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_17ea1aeaa97e3612"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1f309b4ea95096f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1F309B4EA95096F2,
        GROUP_NAME,
        "count_dotnet_d_d_d_e_1f309b4ea95096f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1f309b4ea95096f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1f309b4ea95096f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1f309b4ea95096f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1f309b4ea95096f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1f309b4ea95096f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1f309b4ea95096f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1f309b4ea95096f2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1f309b4ea95096f2)]
    #[bench::space_run(args = (8usize), setup = setup_native_1f309b4ea95096f2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1f309b4ea95096f2)]
    #[bench::alternating(args = (10usize), setup = setup_native_1f309b4ea95096f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1f309b4ea95096f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1f309b4ea95096f2)]
    fn native_1f309b4ea95096f2(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1f309b4ea95096f2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1f309b4ea95096f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1F309B4EA95096F2,
        GROUP_NAME,
        "count_rust_d_d_d_e_1f309b4ea95096f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1f309b4ea95096f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1f309b4ea95096f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1f309b4ea95096f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1f309b4ea95096f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1f309b4ea95096f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1f309b4ea95096f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1f309b4ea95096f2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1f309b4ea95096f2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1f309b4ea95096f2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1f309b4ea95096f2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1f309b4ea95096f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1f309b4ea95096f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1f309b4ea95096f2)]
    fn rust_1f309b4ea95096f2(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1f309b4ea95096f2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1f309b4ea95096f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1F309B4EA95096F2,
        GROUP_NAME,
        "count_rust_d_d_d_e_1f309b4ea95096f2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1f309b4ea95096f2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1f309b4ea95096f2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1f309b4ea95096f2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1f309b4ea95096f2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1f309b4ea95096f2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1f309b4ea95096f2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1f309b4ea95096f2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1f309b4ea95096f2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1f309b4ea95096f2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1f309b4ea95096f2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1f309b4ea95096f2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1f309b4ea95096f2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1f309b4ea95096f2)]
    fn reference_1f309b4ea95096f2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1f309b4ea95096f2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7ff65c6faf6b84bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7FF65C6FAF6B84BC,
        GROUP_NAME,
        "count_rust_r_n_installer_hashes_7ff65c6faf6b84bc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7ff65c6faf6b84bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7ff65c6faf6b84bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7ff65c6faf6b84bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7ff65c6faf6b84bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7ff65c6faf6b84bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7ff65c6faf6b84bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7ff65c6faf6b84bc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7ff65c6faf6b84bc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7ff65c6faf6b84bc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7ff65c6faf6b84bc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7ff65c6faf6b84bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7ff65c6faf6b84bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7ff65c6faf6b84bc)]
    fn rust_7ff65c6faf6b84bc(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7ff65c6faf6b84bc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7ff65c6faf6b84bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7FF65C6FAF6B84BC,
        GROUP_NAME,
        "count_rust_r_n_installer_hashes_7ff65c6faf6b84bc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7ff65c6faf6b84bc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7ff65c6faf6b84bc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7ff65c6faf6b84bc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7ff65c6faf6b84bc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7ff65c6faf6b84bc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7ff65c6faf6b84bc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7ff65c6faf6b84bc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7ff65c6faf6b84bc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7ff65c6faf6b84bc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7ff65c6faf6b84bc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7ff65c6faf6b84bc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7ff65c6faf6b84bc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7ff65c6faf6b84bc)]
    fn reference_7ff65c6faf6b84bc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7ff65c6faf6b84bc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8fd03269de2a8365(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8FD03269DE2A8365,
        GROUP_NAME,
        "count_dotnet_episodes_s_s_s_8fd03269de2a8365"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8fd03269de2a8365)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8fd03269de2a8365)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8fd03269de2a8365)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8fd03269de2a8365)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8fd03269de2a8365)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8fd03269de2a8365)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8fd03269de2a8365)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8fd03269de2a8365)]
    #[bench::space_run(args = (8usize), setup = setup_native_8fd03269de2a8365)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8fd03269de2a8365)]
    #[bench::alternating(args = (10usize), setup = setup_native_8fd03269de2a8365)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8fd03269de2a8365)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8fd03269de2a8365)]
    fn native_8fd03269de2a8365(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8fd03269de2a8365"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8fd03269de2a8365(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8FD03269DE2A8365,
        GROUP_NAME,
        "count_rust_episodes_s_s_s_8fd03269de2a8365"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8fd03269de2a8365)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8fd03269de2a8365)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8fd03269de2a8365)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8fd03269de2a8365)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8fd03269de2a8365)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8fd03269de2a8365)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8fd03269de2a8365)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8fd03269de2a8365)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8fd03269de2a8365)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8fd03269de2a8365)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8fd03269de2a8365)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8fd03269de2a8365)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8fd03269de2a8365)]
    fn rust_8fd03269de2a8365(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8fd03269de2a8365"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8fd03269de2a8365(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8FD03269DE2A8365,
        GROUP_NAME,
        "count_rust_episodes_s_s_s_8fd03269de2a8365"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8fd03269de2a8365)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8fd03269de2a8365)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8fd03269de2a8365)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8fd03269de2a8365)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8fd03269de2a8365)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8fd03269de2a8365)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8fd03269de2a8365)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8fd03269de2a8365)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8fd03269de2a8365)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8fd03269de2a8365)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8fd03269de2a8365)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8fd03269de2a8365)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8fd03269de2a8365)]
    fn reference_8fd03269de2a8365(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8fd03269de2a8365"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c4aed21f813382a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C4AED21F813382A5,
        GROUP_NAME,
        "count_dotnet_episodes_s_s_d_c4aed21f813382a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c4aed21f813382a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c4aed21f813382a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c4aed21f813382a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c4aed21f813382a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c4aed21f813382a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c4aed21f813382a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c4aed21f813382a5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c4aed21f813382a5)]
    #[bench::space_run(args = (8usize), setup = setup_native_c4aed21f813382a5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c4aed21f813382a5)]
    #[bench::alternating(args = (10usize), setup = setup_native_c4aed21f813382a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c4aed21f813382a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c4aed21f813382a5)]
    fn native_c4aed21f813382a5(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c4aed21f813382a5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c4aed21f813382a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C4AED21F813382A5,
        GROUP_NAME,
        "count_rust_episodes_s_s_d_c4aed21f813382a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c4aed21f813382a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c4aed21f813382a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c4aed21f813382a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c4aed21f813382a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c4aed21f813382a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c4aed21f813382a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c4aed21f813382a5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c4aed21f813382a5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c4aed21f813382a5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c4aed21f813382a5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c4aed21f813382a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c4aed21f813382a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c4aed21f813382a5)]
    fn rust_c4aed21f813382a5(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c4aed21f813382a5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c4aed21f813382a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C4AED21F813382A5,
        GROUP_NAME,
        "count_rust_episodes_s_s_d_c4aed21f813382a5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c4aed21f813382a5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c4aed21f813382a5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c4aed21f813382a5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c4aed21f813382a5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c4aed21f813382a5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c4aed21f813382a5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c4aed21f813382a5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c4aed21f813382a5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c4aed21f813382a5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c4aed21f813382a5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c4aed21f813382a5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c4aed21f813382a5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c4aed21f813382a5)]
    fn reference_c4aed21f813382a5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c4aed21f813382a5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9320bebec733d35b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9320BEBEC733D35B,
        GROUP_NAME,
        "count_dotnet_d_d_9320bebec733d35b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9320bebec733d35b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9320bebec733d35b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9320bebec733d35b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9320bebec733d35b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9320bebec733d35b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9320bebec733d35b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9320bebec733d35b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9320bebec733d35b)]
    #[bench::space_run(args = (8usize), setup = setup_native_9320bebec733d35b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9320bebec733d35b)]
    #[bench::alternating(args = (10usize), setup = setup_native_9320bebec733d35b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9320bebec733d35b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9320bebec733d35b)]
    fn native_9320bebec733d35b(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9320bebec733d35b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9320bebec733d35b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9320BEBEC733D35B, GROUP_NAME, "count_rust_d_d_9320bebec733d35b")]
    #[bench::empty(args = (0usize), setup = setup_rust_9320bebec733d35b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9320bebec733d35b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9320bebec733d35b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9320bebec733d35b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9320bebec733d35b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9320bebec733d35b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9320bebec733d35b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9320bebec733d35b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9320bebec733d35b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9320bebec733d35b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9320bebec733d35b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9320bebec733d35b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9320bebec733d35b)]
    fn rust_9320bebec733d35b(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9320bebec733d35b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9320bebec733d35b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9320BEBEC733D35B,
        GROUP_NAME,
        "count_rust_d_d_9320bebec733d35b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9320bebec733d35b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9320bebec733d35b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9320bebec733d35b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9320bebec733d35b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9320bebec733d35b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9320bebec733d35b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9320bebec733d35b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9320bebec733d35b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9320bebec733d35b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9320bebec733d35b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9320bebec733d35b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9320bebec733d35b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9320bebec733d35b)]
    fn reference_9320bebec733d35b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9320bebec733d35b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b0e173274f5ede81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B0E173274F5EDE81,
        GROUP_NAME,
        "count_dotnet_d_d_b0e173274f5ede81"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b0e173274f5ede81)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b0e173274f5ede81)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b0e173274f5ede81)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b0e173274f5ede81)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b0e173274f5ede81)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b0e173274f5ede81)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b0e173274f5ede81)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b0e173274f5ede81)]
    #[bench::space_run(args = (8usize), setup = setup_native_b0e173274f5ede81)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b0e173274f5ede81)]
    #[bench::alternating(args = (10usize), setup = setup_native_b0e173274f5ede81)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b0e173274f5ede81)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b0e173274f5ede81)]
    fn native_b0e173274f5ede81(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b0e173274f5ede81"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b0e173274f5ede81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B0E173274F5EDE81, GROUP_NAME, "count_rust_d_d_b0e173274f5ede81")]
    #[bench::empty(args = (0usize), setup = setup_rust_b0e173274f5ede81)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b0e173274f5ede81)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b0e173274f5ede81)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b0e173274f5ede81)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b0e173274f5ede81)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b0e173274f5ede81)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b0e173274f5ede81)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b0e173274f5ede81)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b0e173274f5ede81)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b0e173274f5ede81)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b0e173274f5ede81)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b0e173274f5ede81)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b0e173274f5ede81)]
    fn rust_b0e173274f5ede81(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b0e173274f5ede81"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b0e173274f5ede81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B0E173274F5EDE81,
        GROUP_NAME,
        "count_rust_d_d_b0e173274f5ede81"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b0e173274f5ede81)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b0e173274f5ede81)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b0e173274f5ede81)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b0e173274f5ede81)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b0e173274f5ede81)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b0e173274f5ede81)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b0e173274f5ede81)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b0e173274f5ede81)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b0e173274f5ede81)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b0e173274f5ede81)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b0e173274f5ede81)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b0e173274f5ede81)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b0e173274f5ede81)]
    fn reference_b0e173274f5ede81(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b0e173274f5ede81"
        );
        std::hint::black_box(result)
    }
    fn setup_native_20c182a31b919d3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_20C182A31B919D3F,
        GROUP_NAME,
        "count_dotnet_d_d_20c182a31b919d3f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_20c182a31b919d3f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_20c182a31b919d3f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_20c182a31b919d3f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_20c182a31b919d3f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_20c182a31b919d3f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_20c182a31b919d3f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_20c182a31b919d3f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_20c182a31b919d3f)]
    #[bench::space_run(args = (8usize), setup = setup_native_20c182a31b919d3f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_20c182a31b919d3f)]
    #[bench::alternating(args = (10usize), setup = setup_native_20c182a31b919d3f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_20c182a31b919d3f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_20c182a31b919d3f)]
    fn native_20c182a31b919d3f(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_20c182a31b919d3f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_20c182a31b919d3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_20C182A31B919D3F, GROUP_NAME, "count_rust_d_d_20c182a31b919d3f")]
    #[bench::empty(args = (0usize), setup = setup_rust_20c182a31b919d3f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_20c182a31b919d3f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_20c182a31b919d3f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_20c182a31b919d3f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_20c182a31b919d3f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_20c182a31b919d3f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_20c182a31b919d3f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_20c182a31b919d3f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_20c182a31b919d3f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_20c182a31b919d3f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_20c182a31b919d3f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_20c182a31b919d3f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_20c182a31b919d3f)]
    fn rust_20c182a31b919d3f(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_20c182a31b919d3f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_20c182a31b919d3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_20C182A31B919D3F,
        GROUP_NAME,
        "count_rust_d_d_20c182a31b919d3f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_20c182a31b919d3f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_20c182a31b919d3f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_20c182a31b919d3f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_20c182a31b919d3f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_20c182a31b919d3f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_20c182a31b919d3f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_20c182a31b919d3f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_20c182a31b919d3f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_20c182a31b919d3f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_20c182a31b919d3f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_20c182a31b919d3f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_20c182a31b919d3f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_20c182a31b919d3f)]
    fn reference_20c182a31b919d3f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_20c182a31b919d3f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_09a2f449d4c09641(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_09A2F449D4C09641,
        GROUP_NAME,
        "count_dotnet_s_s_d_d_09a2f449d4c09641"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_09a2f449d4c09641)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_09a2f449d4c09641)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_09a2f449d4c09641)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_09a2f449d4c09641)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_09a2f449d4c09641)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_09a2f449d4c09641)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_09a2f449d4c09641)]
    #[bench::zero_run(args = (7usize), setup = setup_native_09a2f449d4c09641)]
    #[bench::space_run(args = (8usize), setup = setup_native_09a2f449d4c09641)]
    #[bench::newline_run(args = (9usize), setup = setup_native_09a2f449d4c09641)]
    #[bench::alternating(args = (10usize), setup = setup_native_09a2f449d4c09641)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_09a2f449d4c09641)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_09a2f449d4c09641)]
    fn native_09a2f449d4c09641(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_09a2f449d4c09641"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09a2f449d4c09641(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_09A2F449D4C09641,
        GROUP_NAME,
        "count_rust_s_s_d_d_09a2f449d4c09641"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_09a2f449d4c09641)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09a2f449d4c09641)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09a2f449d4c09641)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09a2f449d4c09641)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09a2f449d4c09641)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09a2f449d4c09641)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09a2f449d4c09641)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09a2f449d4c09641)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09a2f449d4c09641)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09a2f449d4c09641)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09a2f449d4c09641)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09a2f449d4c09641)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09a2f449d4c09641)]
    fn rust_09a2f449d4c09641(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09a2f449d4c09641"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09a2f449d4c09641(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09A2F449D4C09641,
        GROUP_NAME,
        "count_rust_s_s_d_d_09a2f449d4c09641"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09a2f449d4c09641)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09a2f449d4c09641)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09a2f449d4c09641)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09a2f449d4c09641)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09a2f449d4c09641)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09a2f449d4c09641)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09a2f449d4c09641)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09a2f449d4c09641)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09a2f449d4c09641)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09a2f449d4c09641)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09a2f449d4c09641)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09a2f449d4c09641)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09a2f449d4c09641)]
    fn reference_09a2f449d4c09641(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09a2f449d4c09641"
        );
        std::hint::black_box(result)
    }
    fn setup_native_64cbddbee0f8ba7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_64CBDDBEE0F8BA7B,
        GROUP_NAME,
        "count_dotnet_s_s_d_d_64cbddbee0f8ba7b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_64cbddbee0f8ba7b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_64cbddbee0f8ba7b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_64cbddbee0f8ba7b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_64cbddbee0f8ba7b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_64cbddbee0f8ba7b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_64cbddbee0f8ba7b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_64cbddbee0f8ba7b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_64cbddbee0f8ba7b)]
    #[bench::space_run(args = (8usize), setup = setup_native_64cbddbee0f8ba7b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_64cbddbee0f8ba7b)]
    #[bench::alternating(args = (10usize), setup = setup_native_64cbddbee0f8ba7b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_64cbddbee0f8ba7b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_64cbddbee0f8ba7b)]
    fn native_64cbddbee0f8ba7b(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_64cbddbee0f8ba7b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_64cbddbee0f8ba7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_64CBDDBEE0F8BA7B,
        GROUP_NAME,
        "count_rust_s_s_d_d_64cbddbee0f8ba7b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_64cbddbee0f8ba7b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_64cbddbee0f8ba7b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_64cbddbee0f8ba7b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_64cbddbee0f8ba7b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_64cbddbee0f8ba7b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_64cbddbee0f8ba7b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_64cbddbee0f8ba7b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_64cbddbee0f8ba7b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_64cbddbee0f8ba7b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_64cbddbee0f8ba7b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_64cbddbee0f8ba7b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_64cbddbee0f8ba7b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_64cbddbee0f8ba7b)]
    fn rust_64cbddbee0f8ba7b(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_64cbddbee0f8ba7b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_64cbddbee0f8ba7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_64CBDDBEE0F8BA7B,
        GROUP_NAME,
        "count_rust_s_s_d_d_64cbddbee0f8ba7b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_64cbddbee0f8ba7b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_64cbddbee0f8ba7b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_64cbddbee0f8ba7b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_64cbddbee0f8ba7b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_64cbddbee0f8ba7b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_64cbddbee0f8ba7b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_64cbddbee0f8ba7b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_64cbddbee0f8ba7b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_64cbddbee0f8ba7b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_64cbddbee0f8ba7b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_64cbddbee0f8ba7b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_64cbddbee0f8ba7b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_64cbddbee0f8ba7b)]
    fn reference_64cbddbee0f8ba7b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_64cbddbee0f8ba7b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_052a1c932c833ec2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_052A1C932C833EC2,
        GROUP_NAME,
        "count_dotnet_s_s_d_d_052a1c932c833ec2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_052a1c932c833ec2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_052a1c932c833ec2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_052a1c932c833ec2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_052a1c932c833ec2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_052a1c932c833ec2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_052a1c932c833ec2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_052a1c932c833ec2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_052a1c932c833ec2)]
    #[bench::space_run(args = (8usize), setup = setup_native_052a1c932c833ec2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_052a1c932c833ec2)]
    #[bench::alternating(args = (10usize), setup = setup_native_052a1c932c833ec2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_052a1c932c833ec2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_052a1c932c833ec2)]
    fn native_052a1c932c833ec2(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_052a1c932c833ec2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_052a1c932c833ec2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_052A1C932C833EC2,
        GROUP_NAME,
        "count_rust_s_s_d_d_052a1c932c833ec2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_052a1c932c833ec2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_052a1c932c833ec2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_052a1c932c833ec2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_052a1c932c833ec2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_052a1c932c833ec2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_052a1c932c833ec2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_052a1c932c833ec2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_052a1c932c833ec2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_052a1c932c833ec2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_052a1c932c833ec2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_052a1c932c833ec2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_052a1c932c833ec2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_052a1c932c833ec2)]
    fn rust_052a1c932c833ec2(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_052a1c932c833ec2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_052a1c932c833ec2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_052A1C932C833EC2,
        GROUP_NAME,
        "count_rust_s_s_d_d_052a1c932c833ec2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_052a1c932c833ec2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_052a1c932c833ec2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_052a1c932c833ec2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_052a1c932c833ec2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_052a1c932c833ec2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_052a1c932c833ec2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_052a1c932c833ec2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_052a1c932c833ec2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_052a1c932c833ec2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_052a1c932c833ec2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_052a1c932c833ec2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_052a1c932c833ec2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_052a1c932c833ec2)]
    fn reference_052a1c932c833ec2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_052a1c932c833ec2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_592ce8b761885b9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_592CE8B761885B9E,
        GROUP_NAME,
        "count_dotnet_s_s_d_d_592ce8b761885b9e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_592ce8b761885b9e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_592ce8b761885b9e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_592ce8b761885b9e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_592ce8b761885b9e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_592ce8b761885b9e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_592ce8b761885b9e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_592ce8b761885b9e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_592ce8b761885b9e)]
    #[bench::space_run(args = (8usize), setup = setup_native_592ce8b761885b9e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_592ce8b761885b9e)]
    #[bench::alternating(args = (10usize), setup = setup_native_592ce8b761885b9e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_592ce8b761885b9e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_592ce8b761885b9e)]
    fn native_592ce8b761885b9e(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_592ce8b761885b9e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_592ce8b761885b9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_592CE8B761885B9E,
        GROUP_NAME,
        "count_rust_s_s_d_d_592ce8b761885b9e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_592ce8b761885b9e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_592ce8b761885b9e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_592ce8b761885b9e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_592ce8b761885b9e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_592ce8b761885b9e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_592ce8b761885b9e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_592ce8b761885b9e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_592ce8b761885b9e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_592ce8b761885b9e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_592ce8b761885b9e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_592ce8b761885b9e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_592ce8b761885b9e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_592ce8b761885b9e)]
    fn rust_592ce8b761885b9e(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_592ce8b761885b9e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_592ce8b761885b9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_592CE8B761885B9E,
        GROUP_NAME,
        "count_rust_s_s_d_d_592ce8b761885b9e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_592ce8b761885b9e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_592ce8b761885b9e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_592ce8b761885b9e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_592ce8b761885b9e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_592ce8b761885b9e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_592ce8b761885b9e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_592ce8b761885b9e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_592ce8b761885b9e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_592ce8b761885b9e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_592ce8b761885b9e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_592ce8b761885b9e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_592ce8b761885b9e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_592ce8b761885b9e)]
    fn reference_592ce8b761885b9e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_592ce8b761885b9e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aaa750dbf1b47004(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AAA750DBF1B47004,
        GROUP_NAME,
        "count_rust_ssee_d_2_4_aaa750dbf1b47004"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aaa750dbf1b47004)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aaa750dbf1b47004)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aaa750dbf1b47004)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aaa750dbf1b47004)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aaa750dbf1b47004)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aaa750dbf1b47004)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aaa750dbf1b47004)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aaa750dbf1b47004)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aaa750dbf1b47004)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aaa750dbf1b47004)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aaa750dbf1b47004)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aaa750dbf1b47004)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aaa750dbf1b47004)]
    fn rust_aaa750dbf1b47004(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aaa750dbf1b47004"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aaa750dbf1b47004(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AAA750DBF1B47004,
        GROUP_NAME,
        "count_rust_ssee_d_2_4_aaa750dbf1b47004"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aaa750dbf1b47004)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aaa750dbf1b47004)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aaa750dbf1b47004)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aaa750dbf1b47004)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aaa750dbf1b47004)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aaa750dbf1b47004)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aaa750dbf1b47004)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aaa750dbf1b47004)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aaa750dbf1b47004)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aaa750dbf1b47004)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aaa750dbf1b47004)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aaa750dbf1b47004)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aaa750dbf1b47004)]
    fn reference_aaa750dbf1b47004(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aaa750dbf1b47004"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b471797d62279e8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B471797D62279E8D,
        GROUP_NAME,
        "count_dotnet_nettypename_cimclassname_b471797d62279e8d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b471797d62279e8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b471797d62279e8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b471797d62279e8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b471797d62279e8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b471797d62279e8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b471797d62279e8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b471797d62279e8d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b471797d62279e8d)]
    #[bench::space_run(args = (8usize), setup = setup_native_b471797d62279e8d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b471797d62279e8d)]
    #[bench::alternating(args = (10usize), setup = setup_native_b471797d62279e8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b471797d62279e8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b471797d62279e8d)]
    fn native_b471797d62279e8d(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b471797d62279e8d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b471797d62279e8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B471797D62279E8D,
        GROUP_NAME,
        "count_rust_nettypename_cimclassname_b471797d62279e8d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b471797d62279e8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b471797d62279e8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b471797d62279e8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b471797d62279e8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b471797d62279e8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b471797d62279e8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b471797d62279e8d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b471797d62279e8d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b471797d62279e8d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b471797d62279e8d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b471797d62279e8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b471797d62279e8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b471797d62279e8d)]
    fn rust_b471797d62279e8d(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b471797d62279e8d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b471797d62279e8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B471797D62279E8D,
        GROUP_NAME,
        "count_rust_nettypename_cimclassname_b471797d62279e8d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b471797d62279e8d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b471797d62279e8d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b471797d62279e8d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b471797d62279e8d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b471797d62279e8d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b471797d62279e8d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b471797d62279e8d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b471797d62279e8d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b471797d62279e8d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b471797d62279e8d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b471797d62279e8d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b471797d62279e8d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b471797d62279e8d)]
    fn reference_b471797d62279e8d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b471797d62279e8d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a483acda3c24d836(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A483ACDA3C24D836,
        GROUP_NAME,
        "count_dotnet_prefix_w_equals_paramname_a483acda3c24d836"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a483acda3c24d836)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a483acda3c24d836)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a483acda3c24d836)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a483acda3c24d836)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a483acda3c24d836)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a483acda3c24d836)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a483acda3c24d836)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a483acda3c24d836)]
    #[bench::space_run(args = (8usize), setup = setup_native_a483acda3c24d836)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a483acda3c24d836)]
    #[bench::alternating(args = (10usize), setup = setup_native_a483acda3c24d836)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a483acda3c24d836)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a483acda3c24d836)]
    fn native_a483acda3c24d836(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a483acda3c24d836"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a483acda3c24d836(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A483ACDA3C24D836,
        GROUP_NAME,
        "count_rust_prefix_w_equals_paramname_a483acda3c24d836"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a483acda3c24d836)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a483acda3c24d836)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a483acda3c24d836)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a483acda3c24d836)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a483acda3c24d836)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a483acda3c24d836)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a483acda3c24d836)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a483acda3c24d836)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a483acda3c24d836)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a483acda3c24d836)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a483acda3c24d836)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a483acda3c24d836)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a483acda3c24d836)]
    fn rust_a483acda3c24d836(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a483acda3c24d836"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a483acda3c24d836(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A483ACDA3C24D836,
        GROUP_NAME,
        "count_rust_prefix_w_equals_paramname_a483acda3c24d836"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a483acda3c24d836)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a483acda3c24d836)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a483acda3c24d836)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a483acda3c24d836)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a483acda3c24d836)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a483acda3c24d836)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a483acda3c24d836)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a483acda3c24d836)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a483acda3c24d836)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a483acda3c24d836)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a483acda3c24d836)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a483acda3c24d836)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a483acda3c24d836)]
    fn reference_a483acda3c24d836(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a483acda3c24d836"
        );
        std::hint::black_box(result)
    }
    fn setup_native_df7f06610e63120a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DF7F06610E63120A,
        GROUP_NAME,
        "count_dotnet_d_d_s_s_df7f06610e63120a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_df7f06610e63120a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_df7f06610e63120a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_df7f06610e63120a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_df7f06610e63120a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_df7f06610e63120a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_df7f06610e63120a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_df7f06610e63120a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_df7f06610e63120a)]
    #[bench::space_run(args = (8usize), setup = setup_native_df7f06610e63120a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_df7f06610e63120a)]
    #[bench::alternating(args = (10usize), setup = setup_native_df7f06610e63120a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_df7f06610e63120a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_df7f06610e63120a)]
    fn native_df7f06610e63120a(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_df7f06610e63120a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_df7f06610e63120a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DF7F06610E63120A,
        GROUP_NAME,
        "count_rust_d_d_s_s_df7f06610e63120a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_df7f06610e63120a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_df7f06610e63120a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_df7f06610e63120a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_df7f06610e63120a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_df7f06610e63120a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_df7f06610e63120a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_df7f06610e63120a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_df7f06610e63120a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_df7f06610e63120a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_df7f06610e63120a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_df7f06610e63120a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_df7f06610e63120a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_df7f06610e63120a)]
    fn rust_df7f06610e63120a(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_df7f06610e63120a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df7f06610e63120a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF7F06610E63120A,
        GROUP_NAME,
        "count_rust_d_d_s_s_df7f06610e63120a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df7f06610e63120a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df7f06610e63120a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df7f06610e63120a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df7f06610e63120a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df7f06610e63120a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df7f06610e63120a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df7f06610e63120a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df7f06610e63120a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df7f06610e63120a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df7f06610e63120a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df7f06610e63120a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df7f06610e63120a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df7f06610e63120a)]
    fn reference_df7f06610e63120a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df7f06610e63120a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5c1059360e78ce50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5C1059360E78CE50,
        GROUP_NAME,
        "count_rust_hyperv_id_0_9a_5c1059360e78ce50"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5c1059360e78ce50)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5c1059360e78ce50)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5c1059360e78ce50)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5c1059360e78ce50)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5c1059360e78ce50)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5c1059360e78ce50)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5c1059360e78ce50)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5c1059360e78ce50)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5c1059360e78ce50)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5c1059360e78ce50)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5c1059360e78ce50)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5c1059360e78ce50)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5c1059360e78ce50)]
    fn rust_5c1059360e78ce50(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5c1059360e78ce50"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5c1059360e78ce50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5C1059360E78CE50,
        GROUP_NAME,
        "count_rust_hyperv_id_0_9a_5c1059360e78ce50"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5c1059360e78ce50)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5c1059360e78ce50)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5c1059360e78ce50)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5c1059360e78ce50)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5c1059360e78ce50)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5c1059360e78ce50)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5c1059360e78ce50)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5c1059360e78ce50)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5c1059360e78ce50)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5c1059360e78ce50)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5c1059360e78ce50)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5c1059360e78ce50)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5c1059360e78ce50)]
    fn reference_5c1059360e78ce50(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5c1059360e78ce50"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ee4ffaf9d203d86d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EE4FFAF9D203D86D,
        GROUP_NAME,
        "count_dotnet_r_g_b_1_ee4ffaf9d203d86d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ee4ffaf9d203d86d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ee4ffaf9d203d86d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ee4ffaf9d203d86d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ee4ffaf9d203d86d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ee4ffaf9d203d86d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ee4ffaf9d203d86d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ee4ffaf9d203d86d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ee4ffaf9d203d86d)]
    #[bench::space_run(args = (8usize), setup = setup_native_ee4ffaf9d203d86d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ee4ffaf9d203d86d)]
    #[bench::alternating(args = (10usize), setup = setup_native_ee4ffaf9d203d86d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ee4ffaf9d203d86d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ee4ffaf9d203d86d)]
    fn native_ee4ffaf9d203d86d(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ee4ffaf9d203d86d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ee4ffaf9d203d86d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EE4FFAF9D203D86D,
        GROUP_NAME,
        "count_rust_r_g_b_1_ee4ffaf9d203d86d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ee4ffaf9d203d86d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ee4ffaf9d203d86d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ee4ffaf9d203d86d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ee4ffaf9d203d86d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ee4ffaf9d203d86d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ee4ffaf9d203d86d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ee4ffaf9d203d86d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ee4ffaf9d203d86d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ee4ffaf9d203d86d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ee4ffaf9d203d86d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ee4ffaf9d203d86d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ee4ffaf9d203d86d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ee4ffaf9d203d86d)]
    fn rust_ee4ffaf9d203d86d(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ee4ffaf9d203d86d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ee4ffaf9d203d86d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EE4FFAF9D203D86D,
        GROUP_NAME,
        "count_rust_r_g_b_1_ee4ffaf9d203d86d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ee4ffaf9d203d86d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ee4ffaf9d203d86d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ee4ffaf9d203d86d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ee4ffaf9d203d86d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ee4ffaf9d203d86d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ee4ffaf9d203d86d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ee4ffaf9d203d86d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ee4ffaf9d203d86d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ee4ffaf9d203d86d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ee4ffaf9d203d86d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ee4ffaf9d203d86d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ee4ffaf9d203d86d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ee4ffaf9d203d86d)]
    fn reference_ee4ffaf9d203d86d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ee4ffaf9d203d86d"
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
                criterion::BenchmarkId::new(NATIVE_EB1B039A3254ABFE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eb1b039a3254abfe(regime);
                    bencher.iter(|| native_eb1b039a3254abfe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EB1B039A3254ABFE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eb1b039a3254abfe(regime);
                    bencher.iter(|| rust_eb1b039a3254abfe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EB1B039A3254ABFE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eb1b039a3254abfe(regime);
                    bencher.iter(|| reference_eb1b039a3254abfe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FE2139FD01086408.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fe2139fd01086408(regime);
                    bencher.iter(|| native_fe2139fd01086408(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FE2139FD01086408.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fe2139fd01086408(regime);
                    bencher.iter(|| rust_fe2139fd01086408(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FE2139FD01086408.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fe2139fd01086408(regime);
                    bencher.iter(|| reference_fe2139fd01086408(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DD6E149CB1C93453.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dd6e149cb1c93453(regime);
                    bencher.iter(|| native_dd6e149cb1c93453(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DD6E149CB1C93453.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dd6e149cb1c93453(regime);
                    bencher.iter(|| rust_dd6e149cb1c93453(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DD6E149CB1C93453.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dd6e149cb1c93453(regime);
                    bencher.iter(|| reference_dd6e149cb1c93453(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C3CE1652EB86D8D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c3ce1652eb86d8d3(regime);
                    bencher.iter(|| native_c3ce1652eb86d8d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C3CE1652EB86D8D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c3ce1652eb86d8d3(regime);
                    bencher.iter(|| rust_c3ce1652eb86d8d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C3CE1652EB86D8D3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c3ce1652eb86d8d3(regime);
                    bencher.iter(|| reference_c3ce1652eb86d8d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E951EFA1FF1EF703.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e951efa1ff1ef703(regime);
                    bencher.iter(|| native_e951efa1ff1ef703(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E951EFA1FF1EF703.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e951efa1ff1ef703(regime);
                    bencher.iter(|| rust_e951efa1ff1ef703(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E951EFA1FF1EF703.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e951efa1ff1ef703(regime);
                    bencher.iter(|| reference_e951efa1ff1ef703(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D4961B0D61607C26.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d4961b0d61607c26(regime);
                    bencher.iter(|| native_d4961b0d61607c26(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D4961B0D61607C26.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d4961b0d61607c26(regime);
                    bencher.iter(|| rust_d4961b0d61607c26(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D4961B0D61607C26.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d4961b0d61607c26(regime);
                    bencher.iter(|| reference_d4961b0d61607c26(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8409775DE695532F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8409775de695532f(regime);
                    bencher.iter(|| native_8409775de695532f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8409775DE695532F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8409775de695532f(regime);
                    bencher.iter(|| rust_8409775de695532f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8409775DE695532F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8409775de695532f(regime);
                    bencher.iter(|| reference_8409775de695532f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C508249E566369BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c508249e566369be(regime);
                    bencher.iter(|| native_c508249e566369be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C508249E566369BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c508249e566369be(regime);
                    bencher.iter(|| rust_c508249e566369be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C508249E566369BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c508249e566369be(regime);
                    bencher.iter(|| reference_c508249e566369be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9A3E2BDFB40751AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9a3e2bdfb40751ac(regime);
                    bencher.iter(|| native_9a3e2bdfb40751ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9A3E2BDFB40751AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9a3e2bdfb40751ac(regime);
                    bencher.iter(|| rust_9a3e2bdfb40751ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9A3E2BDFB40751AC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9a3e2bdfb40751ac(regime);
                    bencher.iter(|| reference_9a3e2bdfb40751ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CF5B1E82E3596295.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cf5b1e82e3596295(regime);
                    bencher.iter(|| native_cf5b1e82e3596295(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF5B1E82E3596295.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf5b1e82e3596295(regime);
                    bencher.iter(|| rust_cf5b1e82e3596295(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF5B1E82E3596295.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf5b1e82e3596295(regime);
                    bencher.iter(|| reference_cf5b1e82e3596295(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_70FCB6D9A48AD431.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_70fcb6d9a48ad431(regime);
                    bencher.iter(|| native_70fcb6d9a48ad431(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_70FCB6D9A48AD431.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_70fcb6d9a48ad431(regime);
                    bencher.iter(|| rust_70fcb6d9a48ad431(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_70FCB6D9A48AD431.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_70fcb6d9a48ad431(regime);
                    bencher.iter(|| reference_70fcb6d9a48ad431(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4DA12A10275DAAD6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4da12a10275daad6(regime);
                    bencher.iter(|| native_4da12a10275daad6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4DA12A10275DAAD6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4da12a10275daad6(regime);
                    bencher.iter(|| rust_4da12a10275daad6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4DA12A10275DAAD6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4da12a10275daad6(regime);
                    bencher.iter(|| reference_4da12a10275daad6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D732EB6D3719309A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d732eb6d3719309a(regime);
                    bencher.iter(|| native_d732eb6d3719309a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D732EB6D3719309A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d732eb6d3719309a(regime);
                    bencher.iter(|| rust_d732eb6d3719309a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D732EB6D3719309A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d732eb6d3719309a(regime);
                    bencher.iter(|| reference_d732eb6d3719309a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0627F120FB58EB34.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0627f120fb58eb34(regime);
                    bencher.iter(|| native_0627f120fb58eb34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0627F120FB58EB34.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0627f120fb58eb34(regime);
                    bencher.iter(|| rust_0627f120fb58eb34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0627F120FB58EB34.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0627f120fb58eb34(regime);
                    bencher.iter(|| reference_0627f120fb58eb34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_17EA1AEAA97E3612.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_17ea1aeaa97e3612(regime);
                    bencher.iter(|| native_17ea1aeaa97e3612(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_17EA1AEAA97E3612.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_17ea1aeaa97e3612(regime);
                    bencher.iter(|| rust_17ea1aeaa97e3612(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_17EA1AEAA97E3612.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_17ea1aeaa97e3612(regime);
                    bencher.iter(|| reference_17ea1aeaa97e3612(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1F309B4EA95096F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1f309b4ea95096f2(regime);
                    bencher.iter(|| native_1f309b4ea95096f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1F309B4EA95096F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1f309b4ea95096f2(regime);
                    bencher.iter(|| rust_1f309b4ea95096f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1F309B4EA95096F2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1f309b4ea95096f2(regime);
                    bencher.iter(|| reference_1f309b4ea95096f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7FF65C6FAF6B84BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7ff65c6faf6b84bc(regime);
                    bencher.iter(|| rust_7ff65c6faf6b84bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7FF65C6FAF6B84BC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7ff65c6faf6b84bc(regime);
                    bencher.iter(|| reference_7ff65c6faf6b84bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8FD03269DE2A8365.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8fd03269de2a8365(regime);
                    bencher.iter(|| native_8fd03269de2a8365(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8FD03269DE2A8365.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8fd03269de2a8365(regime);
                    bencher.iter(|| rust_8fd03269de2a8365(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8FD03269DE2A8365.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8fd03269de2a8365(regime);
                    bencher.iter(|| reference_8fd03269de2a8365(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C4AED21F813382A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c4aed21f813382a5(regime);
                    bencher.iter(|| native_c4aed21f813382a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C4AED21F813382A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c4aed21f813382a5(regime);
                    bencher.iter(|| rust_c4aed21f813382a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C4AED21F813382A5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c4aed21f813382a5(regime);
                    bencher.iter(|| reference_c4aed21f813382a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9320BEBEC733D35B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9320bebec733d35b(regime);
                    bencher.iter(|| native_9320bebec733d35b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9320BEBEC733D35B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9320bebec733d35b(regime);
                    bencher.iter(|| rust_9320bebec733d35b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9320BEBEC733D35B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9320bebec733d35b(regime);
                    bencher.iter(|| reference_9320bebec733d35b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B0E173274F5EDE81.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b0e173274f5ede81(regime);
                    bencher.iter(|| native_b0e173274f5ede81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B0E173274F5EDE81.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b0e173274f5ede81(regime);
                    bencher.iter(|| rust_b0e173274f5ede81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B0E173274F5EDE81.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b0e173274f5ede81(regime);
                    bencher.iter(|| reference_b0e173274f5ede81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_20C182A31B919D3F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_20c182a31b919d3f(regime);
                    bencher.iter(|| native_20c182a31b919d3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_20C182A31B919D3F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_20c182a31b919d3f(regime);
                    bencher.iter(|| rust_20c182a31b919d3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_20C182A31B919D3F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_20c182a31b919d3f(regime);
                    bencher.iter(|| reference_20c182a31b919d3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_09A2F449D4C09641.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_09a2f449d4c09641(regime);
                    bencher.iter(|| native_09a2f449d4c09641(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09A2F449D4C09641.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09a2f449d4c09641(regime);
                    bencher.iter(|| rust_09a2f449d4c09641(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09A2F449D4C09641.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09a2f449d4c09641(regime);
                    bencher.iter(|| reference_09a2f449d4c09641(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_64CBDDBEE0F8BA7B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_64cbddbee0f8ba7b(regime);
                    bencher.iter(|| native_64cbddbee0f8ba7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_64CBDDBEE0F8BA7B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_64cbddbee0f8ba7b(regime);
                    bencher.iter(|| rust_64cbddbee0f8ba7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_64CBDDBEE0F8BA7B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_64cbddbee0f8ba7b(regime);
                    bencher.iter(|| reference_64cbddbee0f8ba7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_052A1C932C833EC2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_052a1c932c833ec2(regime);
                    bencher.iter(|| native_052a1c932c833ec2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_052A1C932C833EC2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_052a1c932c833ec2(regime);
                    bencher.iter(|| rust_052a1c932c833ec2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_052A1C932C833EC2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_052a1c932c833ec2(regime);
                    bencher.iter(|| reference_052a1c932c833ec2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_592CE8B761885B9E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_592ce8b761885b9e(regime);
                    bencher.iter(|| native_592ce8b761885b9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_592CE8B761885B9E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_592ce8b761885b9e(regime);
                    bencher.iter(|| rust_592ce8b761885b9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_592CE8B761885B9E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_592ce8b761885b9e(regime);
                    bencher.iter(|| reference_592ce8b761885b9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AAA750DBF1B47004.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aaa750dbf1b47004(regime);
                    bencher.iter(|| rust_aaa750dbf1b47004(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AAA750DBF1B47004.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aaa750dbf1b47004(regime);
                    bencher.iter(|| reference_aaa750dbf1b47004(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B471797D62279E8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b471797d62279e8d(regime);
                    bencher.iter(|| native_b471797d62279e8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B471797D62279E8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b471797d62279e8d(regime);
                    bencher.iter(|| rust_b471797d62279e8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B471797D62279E8D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b471797d62279e8d(regime);
                    bencher.iter(|| reference_b471797d62279e8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A483ACDA3C24D836.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a483acda3c24d836(regime);
                    bencher.iter(|| native_a483acda3c24d836(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A483ACDA3C24D836.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a483acda3c24d836(regime);
                    bencher.iter(|| rust_a483acda3c24d836(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A483ACDA3C24D836.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a483acda3c24d836(regime);
                    bencher.iter(|| reference_a483acda3c24d836(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DF7F06610E63120A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_df7f06610e63120a(regime);
                    bencher.iter(|| native_df7f06610e63120a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DF7F06610E63120A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_df7f06610e63120a(regime);
                    bencher.iter(|| rust_df7f06610e63120a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF7F06610E63120A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df7f06610e63120a(regime);
                    bencher.iter(|| reference_df7f06610e63120a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5C1059360E78CE50.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5c1059360e78ce50(regime);
                    bencher.iter(|| rust_5c1059360e78ce50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5C1059360E78CE50.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5c1059360e78ce50(regime);
                    bencher.iter(|| reference_5c1059360e78ce50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EE4FFAF9D203D86D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ee4ffaf9d203d86d(regime);
                    bencher.iter(|| native_ee4ffaf9d203d86d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EE4FFAF9D203D86D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ee4ffaf9d203d86d(regime);
                    bencher.iter(|| rust_ee4ffaf9d203d86d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EE4FFAF9D203D86D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ee4ffaf9d203d86d(regime);
                    bencher.iter(|| reference_ee4ffaf9d203d86d(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_EB1B039A3254ABFE , RUST_EB1B039A3254ABFE , REFERENCE_EB1B039A3254ABFE , NATIVE_FE2139FD01086408 , RUST_FE2139FD01086408 , REFERENCE_FE2139FD01086408 , NATIVE_DD6E149CB1C93453 , RUST_DD6E149CB1C93453 , REFERENCE_DD6E149CB1C93453 , NATIVE_C3CE1652EB86D8D3 , RUST_C3CE1652EB86D8D3 , REFERENCE_C3CE1652EB86D8D3 , NATIVE_E951EFA1FF1EF703 , RUST_E951EFA1FF1EF703 , REFERENCE_E951EFA1FF1EF703 , NATIVE_D4961B0D61607C26 , RUST_D4961B0D61607C26 , REFERENCE_D4961B0D61607C26 , NATIVE_8409775DE695532F , RUST_8409775DE695532F , REFERENCE_8409775DE695532F , NATIVE_C508249E566369BE , RUST_C508249E566369BE , REFERENCE_C508249E566369BE , NATIVE_9A3E2BDFB40751AC , RUST_9A3E2BDFB40751AC , REFERENCE_9A3E2BDFB40751AC , NATIVE_CF5B1E82E3596295 , RUST_CF5B1E82E3596295 , REFERENCE_CF5B1E82E3596295 , NATIVE_70FCB6D9A48AD431 , RUST_70FCB6D9A48AD431 , REFERENCE_70FCB6D9A48AD431 , NATIVE_4DA12A10275DAAD6 , RUST_4DA12A10275DAAD6 , REFERENCE_4DA12A10275DAAD6 , NATIVE_D732EB6D3719309A , RUST_D732EB6D3719309A , REFERENCE_D732EB6D3719309A , NATIVE_0627F120FB58EB34 , RUST_0627F120FB58EB34 , REFERENCE_0627F120FB58EB34 , NATIVE_17EA1AEAA97E3612 , RUST_17EA1AEAA97E3612 , REFERENCE_17EA1AEAA97E3612 , NATIVE_1F309B4EA95096F2 , RUST_1F309B4EA95096F2 , REFERENCE_1F309B4EA95096F2 , RUST_7FF65C6FAF6B84BC , REFERENCE_7FF65C6FAF6B84BC , NATIVE_8FD03269DE2A8365 , RUST_8FD03269DE2A8365 , REFERENCE_8FD03269DE2A8365 , NATIVE_C4AED21F813382A5 , RUST_C4AED21F813382A5 , REFERENCE_C4AED21F813382A5 , NATIVE_9320BEBEC733D35B , RUST_9320BEBEC733D35B , REFERENCE_9320BEBEC733D35B , NATIVE_B0E173274F5EDE81 , RUST_B0E173274F5EDE81 , REFERENCE_B0E173274F5EDE81 , NATIVE_20C182A31B919D3F , RUST_20C182A31B919D3F , REFERENCE_20C182A31B919D3F , NATIVE_09A2F449D4C09641 , RUST_09A2F449D4C09641 , REFERENCE_09A2F449D4C09641 , NATIVE_64CBDDBEE0F8BA7B , RUST_64CBDDBEE0F8BA7B , REFERENCE_64CBDDBEE0F8BA7B , NATIVE_052A1C932C833EC2 , RUST_052A1C932C833EC2 , REFERENCE_052A1C932C833EC2 , NATIVE_592CE8B761885B9E , RUST_592CE8B761885B9E , REFERENCE_592CE8B761885B9E , RUST_AAA750DBF1B47004 , REFERENCE_AAA750DBF1B47004 , NATIVE_B471797D62279E8D , RUST_B471797D62279E8D , REFERENCE_B471797D62279E8D , NATIVE_A483ACDA3C24D836 , RUST_A483ACDA3C24D836 , REFERENCE_A483ACDA3C24D836 , NATIVE_DF7F06610E63120A , RUST_DF7F06610E63120A , REFERENCE_DF7F06610E63120A , RUST_5C1059360E78CE50 , REFERENCE_5C1059360E78CE50 , NATIVE_EE4FFAF9D203D86D , RUST_EE4FFAF9D203D86D , REFERENCE_EE4FFAF9D203D86D] , } , } ,);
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
