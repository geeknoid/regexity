//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_lookbehind_001";
regexity::regex!(Native0, "(?<!^)[A-Z]", dialect = DotNet);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "(?<=(?<!\\{)\\{)[^{}]*(?=\\}(?!\\}))",
    dialect = DotNet
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "(?<=.+)( \\([A-Z]{2}\\)| \\(\\d{4}\\)| \\([A-Z]{2}\\) \\(\\d{4}\\))$",
    dialect = DotNet
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "(?<=[?& ;])[^=]*?(_?(?<!use|get_)token|username|passwo?rd)=(?<secret>[^&=]+?)(?= |&|$|;)",
    dialect = DotNet
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "(?<=[?& ;])[^=]*?(pid)=(?<secret>[a-z0-9]{32}[^&=]+?)(?= |&|$|;)",
    dialect = DotNet
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "(?<=[?&: ;])(apikey|api_key|(?:(?:access|api)[-_]?)?token|pass(?:key|wd)?|auth|authkey|rsskey|user|u?id|api|[a-z_]*apikey|account|pwd)=(?<secret>[^&=\"]+?)(?=[ \"&=]|$)",
    dialect = DotNet
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "(?<=[_.-])(?<airdate>(?<!\\d)(?<airyear>[1-9]\\d{1})(?<airmonth>[0-1][0-9])(?<airday>[0-3][0-9]))(?=[_.-])",
    dialect = DotNet
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "(?<=[a-z0-9-]+\\.[a-z]+/torrent/download/\\d+\\.)(?<secret>[^&=][a-z0-9]+)",
    dialect = DotNet
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "(?<=[I])(?=[A-Z]) &\n(?<=[A-Z])(?=[A-Z][a-z]) |\n(?<=[^A-Z])(?=[A-Z]) |\n(?<=[A-Za-z])(?=[^A-Za-z])",
    dialect = DotNet
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "(?<=\\?|&|;|=)(authkey|torrent_pass|torrents_notify)[_=](?<secret>[^&=]+?)(?=\"|&|$)",
    dialect = DotNet
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "(?<=\\W|^)(?<version>\\d+\\.\\d+(\\.\\d+)?(\\.\\d+)?)(?=\\W)",
    dialect = DotNet
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "(?<=\\[\\<)(?<attribute>(.*?))(?=\\>\\])",
    dialect = DotNet
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "(?<=\\[default:\\s).*(?=])", dialect = DotNet);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "(?<=\\b\\d+)%", dialect = DotNet);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "(?<=\\d)(?![,.\\-])(?=[\\D])|(?<=[\\D])(?<![,.\\-])(?=\\d)",
    dialect = DotNet
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Native15, "(?<=\\p{L})\\.(?!\\s|$)", dialect = DotNet);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Native16,
    "(?<=\\s)(,|<|>|\\/|\\\\|;|:|'|\"|\\||`|’|~|!|\\?|@|$|%|^|\\*|-|_|=){1}(?=\\s)|('|`|’|:|\\?|,)(?=(?:(?:s|m|t|ve|ll|d|re)\\s)|\\s|$)|(\\(|\\)|\\[|\\]|\\{|\\})",
    dialect = DotNet
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Native17,
    "(?<=\\s+)([^\"'>/=\\s\\p{Cc}]+(\\s*=\\s*(?:\".*?\"|'.*?'|[^'\">\\s]+))?)",
    dialect = DotNet
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Native18,
    "(?<=^:)\\w+(?=\\s+(do|switch)\\b(?!-))",
    dialect = DotNet
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Native19,
    "(?<=^[^\\.]+\\.)([^\\:]+)(?=\\:\\d+)?$",
    dialect = DotNet
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Native20,
    "(?<=^\\s*,?\\s+|^\\s*at\\s*|^\\s*[T\\-]\\s*)(?'hour'\\d{2})\\s*:\\s*(?'minute'\\d{2})\\s*:\\s*(?'second'\\d{2})\\s+(?'offset_sign'[\\+\\-])(?'offset_hh'\\d{2}):?(?'offset_mm'\\d{2})(?=$|[^\\d\\w])",
    dialect = DotNet
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Native21,
    "(?<=^|[^\\d])(?'day'\\d{1,2})\\s*(?'separator'[\\\\/\\.])+\\s*(?'month'\\d{1,2})\\s*\\'separator'+\\s*(?'year'\\d{2}|\\d{4})(?=$|[^\\d])",
    dialect = DotNet
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Native22,
    "(?<=^|[^\\d])(?'year'\\d{2}|\\d{4})\\s*(?'separator'[\\-])\\s*(?'month'\\d{1,2})\\s*\\'separator'+\\s*(?'day'\\d{1,2})(?=$|[^\\d])",
    dialect = DotNet
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "(?<=^|\\s+|\\s*T\\s*)(?'hour'\\d{2})\\s*:\\s*(?'minute'\\d{2})\\s*:\\s*(?'second'\\d{2})\\s+(?'offset_sign'[\\+\\-])(?'offset_hh'\\d{2}):?(?'offset_mm'\\d{2})?(?=$|[^\\d\\w])",
    dialect = DotNet
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Native24,
    "(?<=authkey = \")(?<secret>[^&=]+?)(?=\")",
    dialect = DotNet
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Native25,
    "(?<=beyond-hd\\.[a-z]+/api/torrents/)(?<secret>[^&=][a-z0-9]+)",
    dialect = DotNet
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Native26,
    "(?<=beyond-hd\\.[a-z]+/torrent/download/[\\w\\d-]+[.]\\d+[.])(?<secret>[a-z0-9]+)",
    dialect = DotNet
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Native27, "(?<=ca/view/).+(?=\\.html'>)", dialect = DotNet);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Native28,
    "(?<=value=\")http:.+?(?=\".*></td>)",
    dialect = DotNet
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Native29, "(?<=S\\d+)E\\d{2,3}", dialect = DotNet);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Native30,
    "(?<value>(?<!\\.\\d*)(?:\\d+,)*\\d+(?:\\.\\d{1,3})?)\\W?(?<unit>[KMG]i?B)(?![\\w/])",
    dialect = DotNet
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Native31,
    "(?<arg>(?<=\\s|^)(\"(?<value>[^\"\\\\]*(?:\\\\.[^\"\\\\]*)*)\"|'(?<value>[^'\\\\]*(?:\\\\.[^'\\\\]*)*)'|(?<value>[^\\s]+))\\s?)",
    dialect = DotNet
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 1215usize,
        id: "4f5fb1efd0be44d8",
        pattern: "(?<!^)[A-Z]",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Common/Extensions/StringExtensions.cs",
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
            "regex parse error:\n    (?<!^)[A-Z]\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 1227usize,
        id: "ba8d440f41df0b17",
        pattern: "(?<=(?<!\\{)\\{)[^{}]*(?=\\}(?!\\}))",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/runtime/blob/cd254340926a9de135f596224d5d4daff12c2395/src/mono/wasm/host/Options.cs",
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
            "regex parse error:\n    (?<=(?<!\\{)\\{)[^{}]*(?=\\}(?!\\}))\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 1231usize,
        id: "7ef1f8c166caf956",
        pattern: "(?<=.+)( \\([A-Z]{2}\\)| \\(\\d{4}\\)| \\([A-Z]{2}\\) \\(\\d{4}\\))$",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/MetadataSource/SearchSeriesComparer.cs",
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
            "regex parse error:\n    (?<=.+)( \\([A-Z]{2}\\)| \\(\\d{4}\\)| \\([A-Z]{2}\\) \\(\\d{4}\\))$\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 1241usize,
        id: "89e6b431ba1b0bbd",
        pattern: "(?<=[?& ;])[^=]*?(_?(?<!use|get_)token|username|passwo?rd)=(?<secret>[^&=]+?)(?= |&|$|;)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Utils/Logging/CleanseLogMessage.cs",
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
            "regex parse error:\n    (?<=[?& ;])[^=]*?(_?(?<!use|get_)token|username|passwo?rd)=(?<secret>[^&=]+?)(?= |&|$|;)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 1242usize,
        id: "596b50204b1eb1bb",
        pattern: "(?<=[?& ;])[^=]*?(pid)=(?<secret>[a-z0-9]{32}[^&=]+?)(?= |&|$|;)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Utils/Logging/CleanseLogMessage.cs",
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
            "regex parse error:\n    (?<=[?& ;])[^=]*?(pid)=(?<secret>[a-z0-9]{32}[^&=]+?)(?= |&|$|;)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 1243usize,
        id: "5ed5a14d074f4343",
        pattern: "(?<=[?&: ;])(apikey|api_key|(?:(?:access|api)[-_]?)?token|pass(?:key|wd)?|auth|authkey|rsskey|user|u?id|api|[a-z_]*apikey|account|pwd)=(?<secret>[^&=\"]+?)(?=[ \"&=]|$)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Utils/Logging/CleanseLogMessage.cs",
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
            "regex parse error:\n    (?<=[?&: ;])(apikey|api_key|(?:(?:access|api)[-_]?)?token|pass(?:key|wd)?|auth|authkey|rsskey|user|u?id|api|[a-z_]*apikey|account|pwd)=(?<secret>[^&=\"]+?)(?=[ \"&=]|$)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 1250usize,
        id: "47e69f50956ce84f",
        pattern: "(?<=[_.-])(?<airdate>(?<!\\d)(?<airyear>[1-9]\\d{1})(?<airmonth>[0-1][0-9])(?<airday>[0-3][0-9]))(?=[_.-])",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    (?<=[_.-])(?<airdate>(?<!\\d)(?<airyear>[1-9]\\d{1})(?<airmonth>[0-1][0-9])(?<airday>[0-3][0-9]))(?=[_.-])\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 1251usize,
        id: "19f92c62921cc813",
        pattern: "(?<=[a-z0-9-]+\\.[a-z]+/torrent/download/\\d+\\.)(?<secret>[^&=][a-z0-9]+)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Utils/Logging/CleanseLogMessage.cs",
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
            "regex parse error:\n    (?<=[a-z0-9-]+\\.[a-z]+/torrent/download/\\d+\\.)(?<secret>[^&=][a-z0-9]+)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 1248usize,
        id: "e1dd23350193b76a",
        pattern: "(?<=[I])(?=[A-Z]) &\n(?<=[A-Z])(?=[A-Z][a-z]) |\n(?<=[^A-Z])(?=[A-Z]) |\n(?<=[A-Za-z])(?=[^A-Za-z])",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/roslyn/blob/db9d3ac1849fe38e93508992e76309063da6ed4c/src/Tools/BuildActionTelemetryTable/Program.cs",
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
            "regex parse error:\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\n1: (?<=[I])(?=[A-Z]) &\n   ^^^^\n2: (?<=[A-Z])(?=[A-Z][a-z]) |\n3: (?<=[^A-Z])(?=[A-Z]) |\n4: (?<=[A-Za-z])(?=[^A-Za-z])\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 1257usize,
        id: "69d10c1ded6c9be4",
        pattern: "(?<=\\?|&|;|=)(authkey|torrent_pass|torrents_notify)[_=](?<secret>[^&=]+?)(?=\"|&|$)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Utils/Logging/CleanseLogMessage.cs",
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
            "regex parse error:\n    (?<=\\?|&|;|=)(authkey|torrent_pass|torrents_notify)[_=](?<secret>[^&=]+?)(?=\"|&|$)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 1259usize,
        id: "c3eb13c403346eb7",
        pattern: "(?<=\\W|^)(?<version>\\d+\\.\\d+(\\.\\d+)?(\\.\\d+)?)(?=\\W)",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/Sonarr.RuntimePatches/MonoRuntimePatchBase.cs",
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
            "regex parse error:\n    (?<=\\W|^)(?<version>\\d+\\.\\d+(\\.\\d+)?(\\.\\d+)?)(?=\\W)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 1260usize,
        id: "2aceda2a73c17409",
        pattern: "(?<=\\[\\<)(?<attribute>(.*?))(?=\\>\\])",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/fsharp/blob/c251d06dc38db89fa6df30b0b17a233e0ffe403d/src/Compiler/Service/ServiceParsedInputOps.fs",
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
            "regex parse error:\n    (?<=\\[\\<)(?<attribute>(.*?))(?=\\>\\])\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 1261usize,
        id: "91805b9a88787899",
        pattern: "(?<=\\[default:\\s).*(?=])",
        engine: ".NET Regex",
        url: "https://github.com/fsprojects/FAKE/blob/e8e1cae79e3573167d7421c622b51adc8c536004/src/app/Fake.Core.CommandLineParsing/docopt.fs/Docopt/OptionsParser.fs",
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
            "regex parse error:\n    (?<=\\[default:\\s).*(?=])\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 1262usize,
        id: "708fd880dd659f04",
        pattern: "(?<=\\b\\d+)%",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    (?<=\\b\\d+)%\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 1263usize,
        id: "84eddc66e3e1c411",
        pattern: "(?<=\\d)(?![,.\\-])(?=[\\D])|(?<=[\\D])(?<![,.\\-])(?=\\d)",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/launcher/Plugins/Community.PowerToys.Run.Plugin.UnitConverter/InputInterpreter.cs",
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
            "regex parse error:\n    (?<=\\d)(?![,.\\-])(?=[\\D])|(?<=[\\D])(?<![,.\\-])(?=\\d)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 1270usize,
        id: "346cce293ea64ca4",
        pattern: "(?<=\\p{L})\\.(?!\\s|$)",
        engine: ".NET Regex",
        url: "https://github.com/jellyfin/jellyfin/blob/904699ba21be3479f6133f3903f87f8adfe81c53/MediaBrowser.Providers/Books/OpenPackagingFormat/OpfReader.cs",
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
            "regex parse error:\n    (?<=\\p{L})\\.(?!\\s|$)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 1271usize,
        id: "67b79a7950768c1c",
        pattern: "(?<=\\s)(,|<|>|\\/|\\\\|;|:|'|\"|\\||`|’|~|!|\\?|@|$|%|^|\\*|-|_|=){1}(?=\\s)|('|`|’|:|\\?|,)(?=(?:(?:s|m|t|ve|ll|d|re)\\s)|\\s|$)|(\\(|\\)|\\[|\\]|\\{|\\})",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Organizer/FileNameBuilder.cs",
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
            "regex parse error:\n    (?<=\\s)(,|<|>|\\/|\\\\|;|:|'|\"|\\||`|’|~|!|\\?|@|$|%|^|\\*|-|_|=){1}(?=\\s)|('|`|’|:|\\?|,)(?=(?:(?:s|m|t|ve|ll|d|re)\\s)|\\s|$)|(\\(|\\)|\\[|\\]|\\{|\\})\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 1272usize,
        id: "6dbad74bd236d8a2",
        pattern: "(?<=\\s+)([^\"'>/=\\s\\p{Cc}]+(\\s*=\\s*(?:\".*?\"|'.*?'|[^'\">\\s]+))?)",
        engine: ".NET Regex",
        url: "https://github.com/PowerShell/PowerShell/blob/5e7d60bac8b5cfe798e92188882a774d19cf1642/src/Microsoft.PowerShell.Commands.Utility/commands/utility/WebCmdlet/Common/BasicHtmlWebResponseObject.Common.cs",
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
            "regex parse error:\n    (?<=\\s+)([^\"'>/=\\s\\p{Cc}]+(\\s*=\\s*(?:\".*?\"|'.*?'|[^'\">\\s]+))?)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 1278usize,
        id: "f214b701ec36ab5f",
        pattern: "(?<=^:)\\w+(?=\\s+(do|switch)\\b(?!-))",
        engine: ".NET Regex",
        url: "https://github.com/PowerShell/PowerShell/blob/5e7d60bac8b5cfe798e92188882a774d19cf1642/src/System.Management.Automation/engine/CommandCompletion/CompletionAnalysis.cs",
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
            "regex parse error:\n    (?<=^:)\\w+(?=\\s+(do|switch)\\b(?!-))\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 1282usize,
        id: "5dfa62a830f9700c",
        pattern: "(?<=^[^\\.]+\\.)([^\\:]+)(?=\\:\\d+)?$",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Accounts/Accounts/CommonModule/EnvironmentExtensions.cs",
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
            "regex parse error:\n    (?<=^[^\\.]+\\.)([^\\:]+)(?=\\:\\d+)?$\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 1284usize,
        id: "6f4e24ca50c909c4",
        pattern: "(?<=^\\s*,?\\s+|^\\s*at\\s*|^\\s*[T\\-]\\s*)(?'hour'\\d{2})\\s*:\\s*(?'minute'\\d{2})\\s*:\\s*(?'second'\\d{2})\\s+(?'offset_sign'[\\+\\-])(?'offset_hh'\\d{2}):?(?'offset_mm'\\d{2})(?=$|[^\\d\\w])",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/DateTimeRoutines/DateTimeRoutines.cs",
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
            "regex parse error:\n    (?<=^\\s*,?\\s+|^\\s*at\\s*|^\\s*[T\\-]\\s*)(?'hour'\\d{2})\\s*:\\s*(?'minute'\\d{2})\\s*:\\s*(?'second'\\d{2})\\s+(?'offset_sign'[\\+\\-])(?'offset_hh'\\d{2}):?(?'offset_mm'\\d{2})(?=$|[^\\d\\w])\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 1287usize,
        id: "23df7004ac94b519",
        pattern: "(?<=^|[^\\d])(?'day'\\d{1,2})\\s*(?'separator'[\\\\/\\.])+\\s*(?'month'\\d{1,2})\\s*\\'separator'+\\s*(?'year'\\d{2}|\\d{4})(?=$|[^\\d])",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/DateTimeRoutines/DateTimeRoutines.cs",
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
            "regex parse error:\n    (?<=^|[^\\d])(?'day'\\d{1,2})\\s*(?'separator'[\\\\/\\.])+\\s*(?'month'\\d{1,2})\\s*\\'separator'+\\s*(?'year'\\d{2}|\\d{4})(?=$|[^\\d])\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 22usize,
        index: 1288usize,
        id: "77877611ef501ad6",
        pattern: "(?<=^|[^\\d])(?'year'\\d{2}|\\d{4})\\s*(?'separator'[\\-])\\s*(?'month'\\d{1,2})\\s*\\'separator'+\\s*(?'day'\\d{1,2})(?=$|[^\\d])",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/DateTimeRoutines/DateTimeRoutines.cs",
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
            "regex parse error:\n    (?<=^|[^\\d])(?'year'\\d{2}|\\d{4})\\s*(?'separator'[\\-])\\s*(?'month'\\d{1,2})\\s*\\'separator'+\\s*(?'day'\\d{1,2})(?=$|[^\\d])\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 23usize,
        index: 1291usize,
        id: "f03988cb984c84f3",
        pattern: "(?<=^|\\s+|\\s*T\\s*)(?'hour'\\d{2})\\s*:\\s*(?'minute'\\d{2})\\s*:\\s*(?'second'\\d{2})\\s+(?'offset_sign'[\\+\\-])(?'offset_hh'\\d{2}):?(?'offset_mm'\\d{2})?(?=$|[^\\d\\w])",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/DateTimeRoutines/DateTimeRoutines.cs",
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
            "regex parse error:\n    (?<=^|\\s+|\\s*T\\s*)(?'hour'\\d{2})\\s*:\\s*(?'minute'\\d{2})\\s*:\\s*(?'second'\\d{2})\\s+(?'offset_sign'[\\+\\-])(?'offset_hh'\\d{2}):?(?'offset_mm'\\d{2})?(?=$|[^\\d\\w])\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 24usize,
        index: 1298usize,
        id: "880aff3aece5a664",
        pattern: "(?<=authkey = \")(?<secret>[^&=]+?)(?=\")",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Utils/Logging/CleanseLogMessage.cs",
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
            "regex parse error:\n    (?<=authkey = \")(?<secret>[^&=]+?)(?=\")\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 25usize,
        index: 1299usize,
        id: "837ccc3bb2effaff",
        pattern: "(?<=beyond-hd\\.[a-z]+/api/torrents/)(?<secret>[^&=][a-z0-9]+)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Utils/Logging/CleanseLogMessage.cs",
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
            "regex parse error:\n    (?<=beyond-hd\\.[a-z]+/api/torrents/)(?<secret>[^&=][a-z0-9]+)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 26usize,
        index: 1300usize,
        id: "177e95facf7f86a1",
        pattern: "(?<=beyond-hd\\.[a-z]+/torrent/download/[\\w\\d-]+[.]\\d+[.])(?<secret>[a-z0-9]+)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Utils/Logging/CleanseLogMessage.cs",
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
            "regex parse error:\n    (?<=beyond-hd\\.[a-z]+/torrent/download/[\\w\\d-]+[.]\\d+[.])(?<secret>[a-z0-9]+)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 27usize,
        index: 1301usize,
        id: "6d2e80e2a8c21fc3",
        pattern: "(?<=ca/view/).+(?=\\.html'>)",
        engine: ".NET Regex",
        url: "https://github.com/ShareX/ShareX/blob/20048db1370f59cf26d6aa86fa7bee4ee8ec49aa/ShareX.UploadersLib/ImageUploaders/ImageBin.cs",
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
            "regex parse error:\n    (?<=ca/view/).+(?=\\.html'>)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 28usize,
        index: 1304usize,
        id: "947e0020628019c0",
        pattern: "(?<=value=\")http:.+?(?=\".*></td>)",
        engine: ".NET Regex",
        url: "https://github.com/ShareX/ShareX/blob/20048db1370f59cf26d6aa86fa7bee4ee8ec49aa/ShareX.UploadersLib/FileUploaders/ShareCX.cs",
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
            "regex parse error:\n    (?<=value=\")http:.+?(?=\".*></td>)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 29usize,
        index: 1234usize,
        id: "15d3952cf32b23aa",
        pattern: "(?<=S\\d+)E\\d{2,3}",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/TVStore.cs",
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
            "regex parse error:\n    (?<=S\\d+)E\\d{2,3}\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 30usize,
        index: 1375usize,
        id: "3426563b5b06925e",
        pattern: "(?<value>(?<!\\.\\d*)(?:\\d+,)*\\d+(?:\\.\\d{1,3})?)\\W?(?<unit>[KMG]i?B)(?![\\w/])",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Indexers/RssParser.cs",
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
            "regex parse error:\n    (?<value>(?<!\\.\\d*)(?:\\d+,)*\\d+(?:\\.\\d{1,3})?)\\W?(?<unit>[KMG]i?B)(?![\\w/])\n             ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 31usize,
        index: 1314usize,
        id: "924e7bc0f102d449",
        pattern: "(?<arg>(?<=\\s|^)(\"(?<value>[^\"\\\\]*(?:\\\\.[^\"\\\\]*)*)\"|'(?<value>[^'\\\\]*(?:\\\\.[^'\\\\]*)*)'|(?<value>[^\\s]+))\\s?)",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/Duplicati/Library/Modules/Builtin/RunScript.cs",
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
            "regex parse error:\n    (?<arg>(?<=\\s|^)(\"(?<value>[^\"\\\\]*(?:\\\\.[^\"\\\\]*)*)\"|'(?<value>[^'\\\\]*(?:\\\\.[^'\\\\]*)*)'|(?<value>[^\\s]+))\\s?)\n           ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_4f5fb1efd0be44d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4F5FB1EFD0BE44D8,
        GROUP_NAME,
        "count_dotnet_a_z_4f5fb1efd0be44d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4f5fb1efd0be44d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4f5fb1efd0be44d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4f5fb1efd0be44d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4f5fb1efd0be44d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4f5fb1efd0be44d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4f5fb1efd0be44d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4f5fb1efd0be44d8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4f5fb1efd0be44d8)]
    #[bench::space_run(args = (8usize), setup = setup_native_4f5fb1efd0be44d8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4f5fb1efd0be44d8)]
    #[bench::alternating(args = (10usize), setup = setup_native_4f5fb1efd0be44d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4f5fb1efd0be44d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4f5fb1efd0be44d8)]
    fn native_4f5fb1efd0be44d8(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4f5fb1efd0be44d8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ba8d440f41df0b17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BA8D440F41DF0B17,
        GROUP_NAME,
        "count_dotnet_pattern_ba8d440f41df0b17"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ba8d440f41df0b17)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ba8d440f41df0b17)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ba8d440f41df0b17)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ba8d440f41df0b17)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ba8d440f41df0b17)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ba8d440f41df0b17)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ba8d440f41df0b17)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ba8d440f41df0b17)]
    #[bench::space_run(args = (8usize), setup = setup_native_ba8d440f41df0b17)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ba8d440f41df0b17)]
    #[bench::alternating(args = (10usize), setup = setup_native_ba8d440f41df0b17)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ba8d440f41df0b17)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ba8d440f41df0b17)]
    fn native_ba8d440f41df0b17(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ba8d440f41df0b17"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7ef1f8c166caf956(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7EF1F8C166CAF956,
        GROUP_NAME,
        "count_dotnet_a_z_2_d_7ef1f8c166caf956"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7ef1f8c166caf956)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7ef1f8c166caf956)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7ef1f8c166caf956)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7ef1f8c166caf956)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7ef1f8c166caf956)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7ef1f8c166caf956)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7ef1f8c166caf956)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7ef1f8c166caf956)]
    #[bench::space_run(args = (8usize), setup = setup_native_7ef1f8c166caf956)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7ef1f8c166caf956)]
    #[bench::alternating(args = (10usize), setup = setup_native_7ef1f8c166caf956)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7ef1f8c166caf956)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7ef1f8c166caf956)]
    fn native_7ef1f8c166caf956(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7ef1f8c166caf956"
        );
        std::hint::black_box(result)
    }
    fn setup_native_89e6b431ba1b0bbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_89E6B431BA1B0BBD,
        GROUP_NAME,
        "count_dotnet_use_get_token_username_89e6b431ba1b0bbd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_89e6b431ba1b0bbd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_89e6b431ba1b0bbd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_89e6b431ba1b0bbd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_89e6b431ba1b0bbd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_89e6b431ba1b0bbd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_89e6b431ba1b0bbd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_89e6b431ba1b0bbd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_89e6b431ba1b0bbd)]
    #[bench::space_run(args = (8usize), setup = setup_native_89e6b431ba1b0bbd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_89e6b431ba1b0bbd)]
    #[bench::alternating(args = (10usize), setup = setup_native_89e6b431ba1b0bbd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_89e6b431ba1b0bbd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_89e6b431ba1b0bbd)]
    fn native_89e6b431ba1b0bbd(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_89e6b431ba1b0bbd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_596b50204b1eb1bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_596B50204B1EB1BB,
        GROUP_NAME,
        "count_dotnet_pid_secret_a_z0_596b50204b1eb1bb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_596b50204b1eb1bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_596b50204b1eb1bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_596b50204b1eb1bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_596b50204b1eb1bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_596b50204b1eb1bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_596b50204b1eb1bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_596b50204b1eb1bb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_596b50204b1eb1bb)]
    #[bench::space_run(args = (8usize), setup = setup_native_596b50204b1eb1bb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_596b50204b1eb1bb)]
    #[bench::alternating(args = (10usize), setup = setup_native_596b50204b1eb1bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_596b50204b1eb1bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_596b50204b1eb1bb)]
    fn native_596b50204b1eb1bb(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_596b50204b1eb1bb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5ed5a14d074f4343(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5ED5A14D074F4343,
        GROUP_NAME,
        "count_dotnet_apikey_api_key_access_5ed5a14d074f4343"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5ed5a14d074f4343)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5ed5a14d074f4343)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5ed5a14d074f4343)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5ed5a14d074f4343)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5ed5a14d074f4343)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5ed5a14d074f4343)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5ed5a14d074f4343)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5ed5a14d074f4343)]
    #[bench::space_run(args = (8usize), setup = setup_native_5ed5a14d074f4343)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5ed5a14d074f4343)]
    #[bench::alternating(args = (10usize), setup = setup_native_5ed5a14d074f4343)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5ed5a14d074f4343)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5ed5a14d074f4343)]
    fn native_5ed5a14d074f4343(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5ed5a14d074f4343"
        );
        std::hint::black_box(result)
    }
    fn setup_native_47e69f50956ce84f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_47E69F50956CE84F,
        GROUP_NAME,
        "count_dotnet_airdate_d_airyear_1_47e69f50956ce84f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_47e69f50956ce84f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_47e69f50956ce84f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_47e69f50956ce84f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_47e69f50956ce84f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_47e69f50956ce84f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_47e69f50956ce84f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_47e69f50956ce84f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_47e69f50956ce84f)]
    #[bench::space_run(args = (8usize), setup = setup_native_47e69f50956ce84f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_47e69f50956ce84f)]
    #[bench::alternating(args = (10usize), setup = setup_native_47e69f50956ce84f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_47e69f50956ce84f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_47e69f50956ce84f)]
    fn native_47e69f50956ce84f(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_47e69f50956ce84f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_19f92c62921cc813(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_19F92C62921CC813,
        GROUP_NAME,
        "count_dotnet_a_z0_9_a_19f92c62921cc813"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_19f92c62921cc813)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_19f92c62921cc813)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_19f92c62921cc813)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_19f92c62921cc813)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_19f92c62921cc813)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_19f92c62921cc813)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_19f92c62921cc813)]
    #[bench::zero_run(args = (7usize), setup = setup_native_19f92c62921cc813)]
    #[bench::space_run(args = (8usize), setup = setup_native_19f92c62921cc813)]
    #[bench::newline_run(args = (9usize), setup = setup_native_19f92c62921cc813)]
    #[bench::alternating(args = (10usize), setup = setup_native_19f92c62921cc813)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_19f92c62921cc813)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_19f92c62921cc813)]
    fn native_19f92c62921cc813(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_19f92c62921cc813"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e1dd23350193b76a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E1DD23350193B76A,
        GROUP_NAME,
        "count_dotnet_i_a_z_a_e1dd23350193b76a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e1dd23350193b76a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e1dd23350193b76a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e1dd23350193b76a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e1dd23350193b76a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e1dd23350193b76a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e1dd23350193b76a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e1dd23350193b76a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e1dd23350193b76a)]
    #[bench::space_run(args = (8usize), setup = setup_native_e1dd23350193b76a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e1dd23350193b76a)]
    #[bench::alternating(args = (10usize), setup = setup_native_e1dd23350193b76a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e1dd23350193b76a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e1dd23350193b76a)]
    fn native_e1dd23350193b76a(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e1dd23350193b76a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_69d10c1ded6c9be4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_69D10C1DED6C9BE4,
        GROUP_NAME,
        "count_dotnet_authkey_torrent_pass_torrent_69d10c1ded6c9be4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_69d10c1ded6c9be4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_69d10c1ded6c9be4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_69d10c1ded6c9be4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_69d10c1ded6c9be4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_69d10c1ded6c9be4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_69d10c1ded6c9be4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_69d10c1ded6c9be4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_69d10c1ded6c9be4)]
    #[bench::space_run(args = (8usize), setup = setup_native_69d10c1ded6c9be4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_69d10c1ded6c9be4)]
    #[bench::alternating(args = (10usize), setup = setup_native_69d10c1ded6c9be4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_69d10c1ded6c9be4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_69d10c1ded6c9be4)]
    fn native_69d10c1ded6c9be4(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_69d10c1ded6c9be4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c3eb13c403346eb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C3EB13C403346EB7,
        GROUP_NAME,
        "count_dotnet_w_version_d_d_c3eb13c403346eb7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c3eb13c403346eb7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c3eb13c403346eb7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c3eb13c403346eb7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c3eb13c403346eb7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c3eb13c403346eb7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c3eb13c403346eb7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c3eb13c403346eb7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c3eb13c403346eb7)]
    #[bench::space_run(args = (8usize), setup = setup_native_c3eb13c403346eb7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c3eb13c403346eb7)]
    #[bench::alternating(args = (10usize), setup = setup_native_c3eb13c403346eb7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c3eb13c403346eb7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c3eb13c403346eb7)]
    fn native_c3eb13c403346eb7(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c3eb13c403346eb7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2aceda2a73c17409(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2ACEDA2A73C17409,
        GROUP_NAME,
        "count_dotnet_attribute_2aceda2a73c17409"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2aceda2a73c17409)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2aceda2a73c17409)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2aceda2a73c17409)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2aceda2a73c17409)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2aceda2a73c17409)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2aceda2a73c17409)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2aceda2a73c17409)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2aceda2a73c17409)]
    #[bench::space_run(args = (8usize), setup = setup_native_2aceda2a73c17409)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2aceda2a73c17409)]
    #[bench::alternating(args = (10usize), setup = setup_native_2aceda2a73c17409)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2aceda2a73c17409)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2aceda2a73c17409)]
    fn native_2aceda2a73c17409(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2aceda2a73c17409"
        );
        std::hint::black_box(result)
    }
    fn setup_native_91805b9a88787899(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_91805B9A88787899,
        GROUP_NAME,
        "count_dotnet_default_s_91805b9a88787899"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_91805b9a88787899)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_91805b9a88787899)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_91805b9a88787899)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_91805b9a88787899)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_91805b9a88787899)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_91805b9a88787899)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_91805b9a88787899)]
    #[bench::zero_run(args = (7usize), setup = setup_native_91805b9a88787899)]
    #[bench::space_run(args = (8usize), setup = setup_native_91805b9a88787899)]
    #[bench::newline_run(args = (9usize), setup = setup_native_91805b9a88787899)]
    #[bench::alternating(args = (10usize), setup = setup_native_91805b9a88787899)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_91805b9a88787899)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_91805b9a88787899)]
    fn native_91805b9a88787899(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_91805b9a88787899"
        );
        std::hint::black_box(result)
    }
    fn setup_native_708fd880dd659f04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_708FD880DD659F04,
        GROUP_NAME,
        "count_dotnet_b_d_708fd880dd659f04"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_708fd880dd659f04)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_708fd880dd659f04)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_708fd880dd659f04)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_708fd880dd659f04)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_708fd880dd659f04)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_708fd880dd659f04)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_708fd880dd659f04)]
    #[bench::zero_run(args = (7usize), setup = setup_native_708fd880dd659f04)]
    #[bench::space_run(args = (8usize), setup = setup_native_708fd880dd659f04)]
    #[bench::newline_run(args = (9usize), setup = setup_native_708fd880dd659f04)]
    #[bench::alternating(args = (10usize), setup = setup_native_708fd880dd659f04)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_708fd880dd659f04)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_708fd880dd659f04)]
    fn native_708fd880dd659f04(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_708fd880dd659f04"
        );
        std::hint::black_box(result)
    }
    fn setup_native_84eddc66e3e1c411(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_84EDDC66E3E1C411,
        GROUP_NAME,
        "count_dotnet_d_d_d_d_84eddc66e3e1c411"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_84eddc66e3e1c411)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_84eddc66e3e1c411)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_84eddc66e3e1c411)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_84eddc66e3e1c411)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_84eddc66e3e1c411)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_84eddc66e3e1c411)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_84eddc66e3e1c411)]
    #[bench::zero_run(args = (7usize), setup = setup_native_84eddc66e3e1c411)]
    #[bench::space_run(args = (8usize), setup = setup_native_84eddc66e3e1c411)]
    #[bench::newline_run(args = (9usize), setup = setup_native_84eddc66e3e1c411)]
    #[bench::alternating(args = (10usize), setup = setup_native_84eddc66e3e1c411)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_84eddc66e3e1c411)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_84eddc66e3e1c411)]
    fn native_84eddc66e3e1c411(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_84eddc66e3e1c411"
        );
        std::hint::black_box(result)
    }
    fn setup_native_346cce293ea64ca4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_346CCE293EA64CA4,
        GROUP_NAME,
        "count_dotnet_p_l_s_346cce293ea64ca4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_346cce293ea64ca4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_346cce293ea64ca4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_346cce293ea64ca4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_346cce293ea64ca4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_346cce293ea64ca4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_346cce293ea64ca4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_346cce293ea64ca4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_346cce293ea64ca4)]
    #[bench::space_run(args = (8usize), setup = setup_native_346cce293ea64ca4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_346cce293ea64ca4)]
    #[bench::alternating(args = (10usize), setup = setup_native_346cce293ea64ca4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_346cce293ea64ca4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_346cce293ea64ca4)]
    fn native_346cce293ea64ca4(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_346cce293ea64ca4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_67b79a7950768c1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_67B79A7950768C1C,
        GROUP_NAME,
        "count_dotnet_s_1_s_s_67b79a7950768c1c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_67b79a7950768c1c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_67b79a7950768c1c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_67b79a7950768c1c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_67b79a7950768c1c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_67b79a7950768c1c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_67b79a7950768c1c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_67b79a7950768c1c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_67b79a7950768c1c)]
    #[bench::space_run(args = (8usize), setup = setup_native_67b79a7950768c1c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_67b79a7950768c1c)]
    #[bench::alternating(args = (10usize), setup = setup_native_67b79a7950768c1c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_67b79a7950768c1c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_67b79a7950768c1c)]
    fn native_67b79a7950768c1c(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_67b79a7950768c1c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6dbad74bd236d8a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6DBAD74BD236D8A2,
        GROUP_NAME,
        "count_dotnet_s_s_p_cc_6dbad74bd236d8a2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6dbad74bd236d8a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6dbad74bd236d8a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6dbad74bd236d8a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6dbad74bd236d8a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6dbad74bd236d8a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6dbad74bd236d8a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6dbad74bd236d8a2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6dbad74bd236d8a2)]
    #[bench::space_run(args = (8usize), setup = setup_native_6dbad74bd236d8a2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6dbad74bd236d8a2)]
    #[bench::alternating(args = (10usize), setup = setup_native_6dbad74bd236d8a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6dbad74bd236d8a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6dbad74bd236d8a2)]
    fn native_6dbad74bd236d8a2(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6dbad74bd236d8a2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f214b701ec36ab5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F214B701EC36AB5F,
        GROUP_NAME,
        "count_dotnet_w_s_do_switch_f214b701ec36ab5f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f214b701ec36ab5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f214b701ec36ab5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f214b701ec36ab5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f214b701ec36ab5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f214b701ec36ab5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f214b701ec36ab5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f214b701ec36ab5f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f214b701ec36ab5f)]
    #[bench::space_run(args = (8usize), setup = setup_native_f214b701ec36ab5f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f214b701ec36ab5f)]
    #[bench::alternating(args = (10usize), setup = setup_native_f214b701ec36ab5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f214b701ec36ab5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f214b701ec36ab5f)]
    fn native_f214b701ec36ab5f(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f214b701ec36ab5f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5dfa62a830f9700c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_5DFA62A830F9700C, GROUP_NAME, "count_dotnet_d_5dfa62a830f9700c")]
    #[bench::empty(args = (0usize), setup = setup_native_5dfa62a830f9700c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5dfa62a830f9700c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5dfa62a830f9700c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5dfa62a830f9700c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5dfa62a830f9700c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5dfa62a830f9700c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5dfa62a830f9700c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5dfa62a830f9700c)]
    #[bench::space_run(args = (8usize), setup = setup_native_5dfa62a830f9700c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5dfa62a830f9700c)]
    #[bench::alternating(args = (10usize), setup = setup_native_5dfa62a830f9700c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5dfa62a830f9700c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5dfa62a830f9700c)]
    fn native_5dfa62a830f9700c(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5dfa62a830f9700c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6f4e24ca50c909c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6F4E24CA50C909C4,
        GROUP_NAME,
        "count_dotnet_s_s_s_at_6f4e24ca50c909c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6f4e24ca50c909c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6f4e24ca50c909c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6f4e24ca50c909c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6f4e24ca50c909c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6f4e24ca50c909c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6f4e24ca50c909c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6f4e24ca50c909c4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6f4e24ca50c909c4)]
    #[bench::space_run(args = (8usize), setup = setup_native_6f4e24ca50c909c4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6f4e24ca50c909c4)]
    #[bench::alternating(args = (10usize), setup = setup_native_6f4e24ca50c909c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6f4e24ca50c909c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6f4e24ca50c909c4)]
    fn native_6f4e24ca50c909c4(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6f4e24ca50c909c4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_23df7004ac94b519(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_23DF7004AC94B519,
        GROUP_NAME,
        "count_dotnet_d_day_d_1_23df7004ac94b519"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_23df7004ac94b519)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_23df7004ac94b519)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_23df7004ac94b519)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_23df7004ac94b519)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_23df7004ac94b519)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_23df7004ac94b519)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_23df7004ac94b519)]
    #[bench::zero_run(args = (7usize), setup = setup_native_23df7004ac94b519)]
    #[bench::space_run(args = (8usize), setup = setup_native_23df7004ac94b519)]
    #[bench::newline_run(args = (9usize), setup = setup_native_23df7004ac94b519)]
    #[bench::alternating(args = (10usize), setup = setup_native_23df7004ac94b519)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_23df7004ac94b519)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_23df7004ac94b519)]
    fn native_23df7004ac94b519(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_23df7004ac94b519"
        );
        std::hint::black_box(result)
    }
    fn setup_native_77877611ef501ad6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_77877611EF501AD6,
        GROUP_NAME,
        "count_dotnet_d_year_d_2_77877611ef501ad6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_77877611ef501ad6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_77877611ef501ad6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_77877611ef501ad6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_77877611ef501ad6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_77877611ef501ad6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_77877611ef501ad6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_77877611ef501ad6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_77877611ef501ad6)]
    #[bench::space_run(args = (8usize), setup = setup_native_77877611ef501ad6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_77877611ef501ad6)]
    #[bench::alternating(args = (10usize), setup = setup_native_77877611ef501ad6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_77877611ef501ad6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_77877611ef501ad6)]
    fn native_77877611ef501ad6(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_77877611ef501ad6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f03988cb984c84f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F03988CB984C84F3,
        GROUP_NAME,
        "count_dotnet_s_s_t_s_f03988cb984c84f3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f03988cb984c84f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f03988cb984c84f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f03988cb984c84f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f03988cb984c84f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f03988cb984c84f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f03988cb984c84f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f03988cb984c84f3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f03988cb984c84f3)]
    #[bench::space_run(args = (8usize), setup = setup_native_f03988cb984c84f3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f03988cb984c84f3)]
    #[bench::alternating(args = (10usize), setup = setup_native_f03988cb984c84f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f03988cb984c84f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f03988cb984c84f3)]
    fn native_f03988cb984c84f3(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f03988cb984c84f3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_880aff3aece5a664(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_880AFF3AECE5A664,
        GROUP_NAME,
        "count_dotnet_authkey_secret_880aff3aece5a664"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_880aff3aece5a664)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_880aff3aece5a664)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_880aff3aece5a664)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_880aff3aece5a664)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_880aff3aece5a664)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_880aff3aece5a664)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_880aff3aece5a664)]
    #[bench::zero_run(args = (7usize), setup = setup_native_880aff3aece5a664)]
    #[bench::space_run(args = (8usize), setup = setup_native_880aff3aece5a664)]
    #[bench::newline_run(args = (9usize), setup = setup_native_880aff3aece5a664)]
    #[bench::alternating(args = (10usize), setup = setup_native_880aff3aece5a664)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_880aff3aece5a664)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_880aff3aece5a664)]
    fn native_880aff3aece5a664(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_880aff3aece5a664"
        );
        std::hint::black_box(result)
    }
    fn setup_native_837ccc3bb2effaff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_837CCC3BB2EFFAFF,
        GROUP_NAME,
        "count_dotnet_beyond_hd_a_z_837ccc3bb2effaff"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_837ccc3bb2effaff)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_837ccc3bb2effaff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_837ccc3bb2effaff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_837ccc3bb2effaff)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_837ccc3bb2effaff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_837ccc3bb2effaff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_837ccc3bb2effaff)]
    #[bench::zero_run(args = (7usize), setup = setup_native_837ccc3bb2effaff)]
    #[bench::space_run(args = (8usize), setup = setup_native_837ccc3bb2effaff)]
    #[bench::newline_run(args = (9usize), setup = setup_native_837ccc3bb2effaff)]
    #[bench::alternating(args = (10usize), setup = setup_native_837ccc3bb2effaff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_837ccc3bb2effaff)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_837ccc3bb2effaff)]
    fn native_837ccc3bb2effaff(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_837ccc3bb2effaff"
        );
        std::hint::black_box(result)
    }
    fn setup_native_177e95facf7f86a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_177E95FACF7F86A1,
        GROUP_NAME,
        "count_dotnet_beyond_hd_a_z_177e95facf7f86a1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_177e95facf7f86a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_177e95facf7f86a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_177e95facf7f86a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_177e95facf7f86a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_177e95facf7f86a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_177e95facf7f86a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_177e95facf7f86a1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_177e95facf7f86a1)]
    #[bench::space_run(args = (8usize), setup = setup_native_177e95facf7f86a1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_177e95facf7f86a1)]
    #[bench::alternating(args = (10usize), setup = setup_native_177e95facf7f86a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_177e95facf7f86a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_177e95facf7f86a1)]
    fn native_177e95facf7f86a1(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_177e95facf7f86a1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6d2e80e2a8c21fc3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6D2E80E2A8C21FC3,
        GROUP_NAME,
        "count_dotnet_ca_view_html_6d2e80e2a8c21fc3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6d2e80e2a8c21fc3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6d2e80e2a8c21fc3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6d2e80e2a8c21fc3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6d2e80e2a8c21fc3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6d2e80e2a8c21fc3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6d2e80e2a8c21fc3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6d2e80e2a8c21fc3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6d2e80e2a8c21fc3)]
    #[bench::space_run(args = (8usize), setup = setup_native_6d2e80e2a8c21fc3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6d2e80e2a8c21fc3)]
    #[bench::alternating(args = (10usize), setup = setup_native_6d2e80e2a8c21fc3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6d2e80e2a8c21fc3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6d2e80e2a8c21fc3)]
    fn native_6d2e80e2a8c21fc3(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6d2e80e2a8c21fc3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_947e0020628019c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_947E0020628019C0,
        GROUP_NAME,
        "count_dotnet_value_http_td_947e0020628019c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_947e0020628019c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_947e0020628019c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_947e0020628019c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_947e0020628019c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_947e0020628019c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_947e0020628019c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_947e0020628019c0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_947e0020628019c0)]
    #[bench::space_run(args = (8usize), setup = setup_native_947e0020628019c0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_947e0020628019c0)]
    #[bench::alternating(args = (10usize), setup = setup_native_947e0020628019c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_947e0020628019c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_947e0020628019c0)]
    fn native_947e0020628019c0(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_947e0020628019c0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_15d3952cf32b23aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_15D3952CF32B23AA,
        GROUP_NAME,
        "count_dotnet_s_d_e_d_15d3952cf32b23aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_15d3952cf32b23aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_15d3952cf32b23aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_15d3952cf32b23aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_15d3952cf32b23aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_15d3952cf32b23aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_15d3952cf32b23aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_15d3952cf32b23aa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_15d3952cf32b23aa)]
    #[bench::space_run(args = (8usize), setup = setup_native_15d3952cf32b23aa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_15d3952cf32b23aa)]
    #[bench::alternating(args = (10usize), setup = setup_native_15d3952cf32b23aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_15d3952cf32b23aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_15d3952cf32b23aa)]
    fn native_15d3952cf32b23aa(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_15d3952cf32b23aa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3426563b5b06925e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3426563B5B06925E,
        GROUP_NAME,
        "count_dotnet_value_d_d_d_3426563b5b06925e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3426563b5b06925e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3426563b5b06925e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3426563b5b06925e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3426563b5b06925e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3426563b5b06925e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3426563b5b06925e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3426563b5b06925e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3426563b5b06925e)]
    #[bench::space_run(args = (8usize), setup = setup_native_3426563b5b06925e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3426563b5b06925e)]
    #[bench::alternating(args = (10usize), setup = setup_native_3426563b5b06925e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3426563b5b06925e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3426563b5b06925e)]
    fn native_3426563b5b06925e(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3426563b5b06925e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_924e7bc0f102d449(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_924E7BC0F102D449,
        GROUP_NAME,
        "count_dotnet_arg_s_value_value_924e7bc0f102d449"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_924e7bc0f102d449)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_924e7bc0f102d449)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_924e7bc0f102d449)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_924e7bc0f102d449)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_924e7bc0f102d449)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_924e7bc0f102d449)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_924e7bc0f102d449)]
    #[bench::zero_run(args = (7usize), setup = setup_native_924e7bc0f102d449)]
    #[bench::space_run(args = (8usize), setup = setup_native_924e7bc0f102d449)]
    #[bench::newline_run(args = (9usize), setup = setup_native_924e7bc0f102d449)]
    #[bench::alternating(args = (10usize), setup = setup_native_924e7bc0f102d449)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_924e7bc0f102d449)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_924e7bc0f102d449)]
    fn native_924e7bc0f102d449(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_924e7bc0f102d449"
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
                criterion::BenchmarkId::new(NATIVE_4F5FB1EFD0BE44D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4f5fb1efd0be44d8(regime);
                    bencher.iter(|| native_4f5fb1efd0be44d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BA8D440F41DF0B17.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ba8d440f41df0b17(regime);
                    bencher.iter(|| native_ba8d440f41df0b17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7EF1F8C166CAF956.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7ef1f8c166caf956(regime);
                    bencher.iter(|| native_7ef1f8c166caf956(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_89E6B431BA1B0BBD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_89e6b431ba1b0bbd(regime);
                    bencher.iter(|| native_89e6b431ba1b0bbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_596B50204B1EB1BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_596b50204b1eb1bb(regime);
                    bencher.iter(|| native_596b50204b1eb1bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5ED5A14D074F4343.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5ed5a14d074f4343(regime);
                    bencher.iter(|| native_5ed5a14d074f4343(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_47E69F50956CE84F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_47e69f50956ce84f(regime);
                    bencher.iter(|| native_47e69f50956ce84f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_19F92C62921CC813.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_19f92c62921cc813(regime);
                    bencher.iter(|| native_19f92c62921cc813(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E1DD23350193B76A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e1dd23350193b76a(regime);
                    bencher.iter(|| native_e1dd23350193b76a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_69D10C1DED6C9BE4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_69d10c1ded6c9be4(regime);
                    bencher.iter(|| native_69d10c1ded6c9be4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C3EB13C403346EB7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c3eb13c403346eb7(regime);
                    bencher.iter(|| native_c3eb13c403346eb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2ACEDA2A73C17409.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2aceda2a73c17409(regime);
                    bencher.iter(|| native_2aceda2a73c17409(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_91805B9A88787899.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_91805b9a88787899(regime);
                    bencher.iter(|| native_91805b9a88787899(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_708FD880DD659F04.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_708fd880dd659f04(regime);
                    bencher.iter(|| native_708fd880dd659f04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_84EDDC66E3E1C411.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_84eddc66e3e1c411(regime);
                    bencher.iter(|| native_84eddc66e3e1c411(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_346CCE293EA64CA4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_346cce293ea64ca4(regime);
                    bencher.iter(|| native_346cce293ea64ca4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_67B79A7950768C1C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_67b79a7950768c1c(regime);
                    bencher.iter(|| native_67b79a7950768c1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6DBAD74BD236D8A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6dbad74bd236d8a2(regime);
                    bencher.iter(|| native_6dbad74bd236d8a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F214B701EC36AB5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f214b701ec36ab5f(regime);
                    bencher.iter(|| native_f214b701ec36ab5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5DFA62A830F9700C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5dfa62a830f9700c(regime);
                    bencher.iter(|| native_5dfa62a830f9700c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6F4E24CA50C909C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6f4e24ca50c909c4(regime);
                    bencher.iter(|| native_6f4e24ca50c909c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_23DF7004AC94B519.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_23df7004ac94b519(regime);
                    bencher.iter(|| native_23df7004ac94b519(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_77877611EF501AD6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_77877611ef501ad6(regime);
                    bencher.iter(|| native_77877611ef501ad6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F03988CB984C84F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f03988cb984c84f3(regime);
                    bencher.iter(|| native_f03988cb984c84f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_880AFF3AECE5A664.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_880aff3aece5a664(regime);
                    bencher.iter(|| native_880aff3aece5a664(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_837CCC3BB2EFFAFF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_837ccc3bb2effaff(regime);
                    bencher.iter(|| native_837ccc3bb2effaff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_177E95FACF7F86A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_177e95facf7f86a1(regime);
                    bencher.iter(|| native_177e95facf7f86a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6D2E80E2A8C21FC3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6d2e80e2a8c21fc3(regime);
                    bencher.iter(|| native_6d2e80e2a8c21fc3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_947E0020628019C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_947e0020628019c0(regime);
                    bencher.iter(|| native_947e0020628019c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_15D3952CF32B23AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_15d3952cf32b23aa(regime);
                    bencher.iter(|| native_15d3952cf32b23aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3426563B5B06925E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3426563b5b06925e(regime);
                    bencher.iter(|| native_3426563b5b06925e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_924E7BC0F102D449.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_924e7bc0f102d449(regime);
                    bencher.iter(|| native_924e7bc0f102d449(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_4F5FB1EFD0BE44D8 , NATIVE_BA8D440F41DF0B17 , NATIVE_7EF1F8C166CAF956 , NATIVE_89E6B431BA1B0BBD , NATIVE_596B50204B1EB1BB , NATIVE_5ED5A14D074F4343 , NATIVE_47E69F50956CE84F , NATIVE_19F92C62921CC813 , NATIVE_E1DD23350193B76A , NATIVE_69D10C1DED6C9BE4 , NATIVE_C3EB13C403346EB7 , NATIVE_2ACEDA2A73C17409 , NATIVE_91805B9A88787899 , NATIVE_708FD880DD659F04 , NATIVE_84EDDC66E3E1C411 , NATIVE_346CCE293EA64CA4 , NATIVE_67B79A7950768C1C , NATIVE_6DBAD74BD236D8A2 , NATIVE_F214B701EC36AB5F , NATIVE_5DFA62A830F9700C , NATIVE_6F4E24CA50C909C4 , NATIVE_23DF7004AC94B519 , NATIVE_77877611EF501AD6 , NATIVE_F03988CB984C84F3 , NATIVE_880AFF3AECE5A664 , NATIVE_837CCC3BB2EFFAFF , NATIVE_177E95FACF7F86A1 , NATIVE_6D2E80E2A8C21FC3 , NATIVE_947E0020628019C0 , NATIVE_15D3952CF32B23AA , NATIVE_3426563B5B06925E , NATIVE_924E7BC0F102D449] , } , } ,);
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
