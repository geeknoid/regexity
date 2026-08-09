//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_alternation_unicode_anchored_000";
regexity::regex!(
    Native0,
    "(-(trailer|other|behindthescenes|deleted|featurette|interview|scene|short)\\.[^.]+$)",
    dialect = DotNet
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(-(trailer|other|behindthescenes|deleted|featurette|interview|scene|short)\\.[^.]+$)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "((?:\\b|_)\\d{1,3}(?:st|th|rd|nd)(?:\\b|_))",
    dialect = DotNet
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "((?:\\b|_)\\d{1,3}(?:st|th|rd|nd)(?:\\b|_))",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(^\\s+|\\s+$)", dialect = DotNet);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(^\\s+|\\s+$)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(?<unc>^\\\\\\\\(?:\\?\\\\UNC\\\\)?[^\\\\]+\\\\[^\\\\]+)(?:\\\\|$)",
    dialect = DotNet
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "(?<unc>^\\\\\\\\(?:\\?\\\\UNC\\\\)?[^\\\\]+\\\\[^\\\\]+)(?:\\\\|$)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "(<img\\b[^>]*?)\\s+srcset\\s*=\\s*(?:\"[^\"]*\"|'[^']*'|[^\\s>]+)",
    dialect = DotNet
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "(<img\\b[^>]*?)\\s+srcset\\s*=\\s*(?:\"[^\"]*\"|'[^']*'|[^\\s>]+)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "(?<script>.+)_(?<hash>[a-zA-Z0-9]+)(.dll|_config.xml|_warnings.txt)$",
    dialect = DotNet
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "(?<script>.+)_(?<hash>[a-zA-Z0-9]+)(.dll|_config.xml|_warnings.txt)$",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "(?<key>\\w+)=\"(?<value>[^\"]*)\"(?:,|$)",
    dialect = DotNet
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "(?<key>\\w+)=\"(?<value>[^\"]*)\"(?:,|$)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(^|\\s)(s\\d{2})(\\s|$)", dialect = DotNet);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(^|\\s)(s\\d{2})(\\s|$)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(^|&)v=([^&]+)", dialect = DotNet);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(^|&)v=([^&]+)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "(^|&)list=([^&]+)", dialect = DotNet);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "(^|&)list=([^&]+)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^(\\d{1,2}-\\d{1,2})(\\s|$)", dialect = DotNet);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^(\\d{1,2}-\\d{1,2})(\\s|$)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^(.*?url)=(.*?)(?:;|$)", dialect = DotNet);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^(.*?url)=(.*?)(?:;|$)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^((?:19|20)\\d{2})$", dialect = DotNet);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^((?:19|20)\\d{2})$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^(?<title>.+?)[_. ](?<absoluteepisode>\\d{1,4})(?:[_. ]+)(?:BLM|B[oö]l[uü]m)",
    dialect = DotNet
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^(?<title>.+?)[_. ](?<absoluteepisode>\\d{1,4})(?:[_. ]+)(?:BLM|B[oö]l[uü]m)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^(?<title>.+?)[-_. ]+(?<airday>[1-2]\\d|3[01]|[1-9])(?:th|st|rd)[-_. ](?<shortairmonth>jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec)[-_. ](?<airyear>19[4-9]\\d|20\\d\\d)",
    dialect = DotNet
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^(?<title>.+?)[-_. ]+(?<airday>[1-2]\\d|3[01]|[1-9])(?:th|st|rd)[-_. ](?<shortairmonth>jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec)[-_. ](?<airyear>19[4-9]\\d|20\\d\\d)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^(?<title>.+?)(?:\\W|_.)?[\\(\\[]?(?<year>\\d{4})[\\]\\)]?",
    dialect = DotNet
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "^(?<title>.+?)(?:\\W|_.)?[\\(\\[]?(?<year>\\d{4})[\\]\\)]?",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^(.*) \\(#(\\d+)\\)(?:\\n|$)", dialect = DotNet);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^(.*) \\(#(\\d+)\\)(?:\\n|$)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^((LPT\\d)|(COM\\d)|(PRN)|(AUX)|(NUL)|(CON)|(CLOCK\\$))$",
    dialect = DotNet
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^((LPT\\d)|(COM\\d)|(PRN)|(AUX)|(NUL)|(CON)|(CLOCK\\$))$",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^(Merge main \\(#(\\d+)\\)$|(Merge [^\\s]*|Merge branch .*|Merge remote-tracking branch .*) (into|to) .*)",
    dialect = DotNet
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^(Merge main \\(#(\\d+)\\)$|(Merge [^\\s]*|Merge branch .*|Merge remote-tracking branch .*) (into|to) .*)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^(Season[ ._-]*\\d+|Specials)$", dialect = DotNet);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^(Season[ ._-]*\\d+|Specials)$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^(\\d{1,10}|(tt)\\d{1,10})$", dialect = DotNet);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^(\\d{1,10}|(tt)\\d{1,10})$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^(http|https)://[^ *\\\\/\"]+$", dialect = DotNet);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^(http|https)://[^ *\\\\/\"]+$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^(a|an|the)\\s", dialect = DotNet);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^(a|an|the)\\s", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^\\<a +(?:name|id)=\\\"([\\w \\-\\.]+)\\\" *\\>$",
    dialect = DotNet
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^\\<a +(?:name|id)=\\\"([\\w \\-\\.]+)\\\" *\\>$",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^/*?imdb/list\\?listId=(?<id>(ls|ur)\\d+)/*?$",
    dialect = DotNet
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "^/*?imdb/list\\?listId=(?<id>(ls|ur)\\d+)/*?$",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^(\\s|`)*(?i:python)?\\s*", dialect = DotNet);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^(\\s|`)*(?i:python)?\\s*", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^\\s*(?<ORIGIN>(?<FILENAME>.*):(?<LOCATION>(?<LINE>[0-9]*):(?<COLUMN>[0-9]*))):(?<CATEGORY> error| warning):(?<TEXT>.*)",
    dialect = DotNet
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^\\s*(?<ORIGIN>(?<FILENAME>.*):(?<LOCATION>(?<LINE>[0-9]*):(?<COLUMN>[0-9]*))):(?<CATEGORY> error| warning):(?<TEXT>.*)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^\\s*(#|(\\/\\/))", dialect = DotNet);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^\\s*(#|(\\/\\/))", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^\\s*(\\n|$)", dialect = DotNet);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^\\s*(\\n|$)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "^.*(::)?(u|ums|ft|oa|exc|exf)[+-]\\d",
    dialect = DotNet
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "^.*(::)?(u|ums|ft|oa|exc|exf)[+-]\\d",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "^\\s*<!--[\\s\\S]*?-->\\s*(\\n|$)",
    dialect = DotNet
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^\\s*<!--[\\s\\S]*?-->\\s*(\\n|$)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^\\s*(?:xref:|@)(\\s*?\\S+?[\\s\\S]*?)\\s*$",
    dialect = DotNet
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "^\\s*(?:xref:|@)(\\s*?\\S+?[\\s\\S]*?)\\s*$",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 618usize,
        id: "774cfe3ded87b4d9",
        pattern: "(-(trailer|other|behindthescenes|deleted|featurette|interview|scene|short)\\.[^.]+$)",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/MediaFiles/DiskScanService.cs",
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
        index: 562usize,
        id: "926b30de1e45ebc5",
        pattern: "((?:\\b|_)\\d{1,3}(?:st|th|rd|nd)(?:\\b|_))",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Organizer/FileNameBuilder.cs",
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
        index: 2920usize,
        id: "39c6fa160be222da",
        pattern: "(^\\s+|\\s+$)",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/sdk/blob/dc0c776d17d3d00a98381d32c2ed3b7f8c749823/src/TemplateEngine/Microsoft.TemplateEngine.Orchestrator.RunnableProjects/ValueForms/DefaultSafeNameValueFormFactory.cs",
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
        index: 1373usize,
        id: "d10298c6bb4f1987",
        pattern: "(?<unc>^\\\\\\\\(?:\\?\\\\UNC\\\\)?[^\\\\]+\\\\[^\\\\]+)(?:\\\\|$)",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Common/Disk/OsPath.cs",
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
        index: 803usize,
        id: "45bb3ebd3039290c",
        pattern: "(<img\\b[^>]*?)\\s+srcset\\s*=\\s*(?:\"[^\"]*\"|'[^']*'|[^\\s>]+)",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/common/FilePreviewCommon/MarkdownHelper.cs",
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
        index: 1359usize,
        id: "f88ad7af1a59af02",
        pattern: "(?<script>.+)_(?<hash>[a-zA-Z0-9]+)(.dll|_config.xml|_warnings.txt)$",
        engine: ".NET Regex",
        url: "https://github.com/fsprojects/FAKE/blob/e8e1cae79e3573167d7421c622b51adc8c536004/src/legacy/FakeLib/FSIHelper.fs",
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
        index: 1334usize,
        id: "1f30a0bdc7c24dfc",
        pattern: "(?<key>\\w+)=\"(?<value>[^\"]*)\"(?:,|$)",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/sdk/blob/dc0c776d17d3d00a98381d32c2ed3b7f8c749823/src/Containers/Microsoft.NET.Build.Containers/AuthHandshakeMessageHandler.cs",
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
        index: 2973usize,
        id: "970807dc6b46c155",
        pattern: "(^|\\s)(s\\d{2})(\\s|$)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/TorrentSyndikat.cs",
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
        index: 2933usize,
        id: "04ed728bc6930c27",
        pattern: "(^|&)v=([^&]+)",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/docfx/blob/99467658e2303a46aa238e330e8172c341d586de/src/Docfx.MarkdigEngine.Extensions/QuoteSectionNote/QuoteSectionNoteRender.cs",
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
        index: 2932usize,
        id: "84823253e97e03cd",
        pattern: "(^|&)list=([^&]+)",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/docfx/blob/99467658e2303a46aa238e330e8172c341d586de/src/Docfx.MarkdigEngine.Extensions/QuoteSectionNote/QuoteSectionNoteRender.cs",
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
        index: 10000usize,
        id: "4c405786849c349b",
        pattern: "^(\\d{1,2}-\\d{1,2})(\\s|$)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Utils/DateTimeUtil.cs",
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
        index: 8899usize,
        id: "f75a9fc82e37bde6",
        pattern: "^(.*?url)=(.*?)(?:;|$)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Utils/Clients/WebClient.cs",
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
        index: 8771usize,
        id: "eb01b51a4b83e458",
        pattern: "^((?:19|20)\\d{2})$",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/DonTorrent.cs",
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
        index: 9443usize,
        id: "30f6e9ef1918d1fb",
        pattern: "^(?<title>.+?)[_. ](?<absoluteepisode>\\d{1,4})(?:[_. ]+)(?:BLM|B[oö]l[uü]m)",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
        index: 9435usize,
        id: "67f606e18f5e1d83",
        pattern: "^(?<title>.+?)[-_. ]+(?<airday>[1-2]\\d|3[01]|[1-9])(?:th|st|rd)[-_. ](?<shortairmonth>jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec)[-_. ](?<airyear>19[4-9]\\d|20\\d\\d)",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
        index: 9414usize,
        id: "586f14af93a01bec",
        pattern: "^(?<title>.+?)(?:\\W|_.)?[\\(\\[]?(?<year>\\d{4})[\\]\\)]?",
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
        index: 8839usize,
        id: "d92ed61a6075e474",
        pattern: "^(.*) \\(#(\\d+)\\)(?:\\n|$)",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/roslyn/blob/db9d3ac1849fe38e93508992e76309063da6ed4c/src/Tools/dotnet-roslyn-tools/Tool/PRFinder/Hosts/GitHub.cs",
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
        index: 8795usize,
        id: "37820459f64c29ed",
        pattern: "^((LPT\\d)|(COM\\d)|(PRN)|(AUX)|(NUL)|(CON)|(CLOCK\\$))$",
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
        index: 9574usize,
        id: "a398394959614af5",
        pattern: "^(Merge main \\(#(\\d+)\\)$|(Merge [^\\s]*|Merge branch .*|Merge remote-tracking branch .*) (into|to) .*)",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/roslyn/blob/db9d3ac1849fe38e93508992e76309063da6ed4c/src/Tools/dotnet-roslyn-tools/Tool/PRFinder/Hosts/GitHub.cs",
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
        index: 9598usize,
        id: "f1d3a1f0e1a9dbe0",
        pattern: "^(Season[ ._-]*\\d+|Specials)$",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
        index: 9998usize,
        id: "8163db686fbb381b",
        pattern: "^(\\d{1,10}|(tt)\\d{1,10})$",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Parser/Parser.cs",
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
        index: 10190usize,
        id: "5a2d75bfd5b6756f",
        pattern: "^(http|https)://[^ *\\\\/\"]+$",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/SignalR/SignalR/Cmdlets/SignalRCmdletBottom.cs",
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
        index: 10113usize,
        id: "bf43917addadf0fc",
        pattern: "^(a|an|the)\\s",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Parser/Parser.cs",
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
        index: 11859usize,
        id: "0f877d9b66791c74",
        pattern: "^\\<a +(?:name|id)=\\\"([\\w \\-\\.]+)\\\" *\\>$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/docfx/blob/99467658e2303a46aa238e330e8172c341d586de/src/Docfx.MarkdigEngine.Extensions/HeadingId/HeadingIdRewriter.cs",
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
        index: 10435usize,
        id: "c42364b576dc0e96",
        pattern: "^/*?imdb/list\\?listId=(?<id>(ls|ur)\\d+)/*?$",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Datastore/Migration/178_new_list_server.cs",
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
        index: 10068usize,
        id: "33712beb368e1152",
        pattern: "^(\\s|`)*(?i:python)?\\s*",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/semantic-kernel/blob/b39d95a34435f4c1d55dd00c86120ce118d847e1/dotnet/src/Plugins/Plugins.Core/CodeInterpreter/SessionsPythonPlugin.cs",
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
        index: 12070usize,
        id: "191e9e18592cc9fd",
        pattern: "^\\s*(?<ORIGIN>(?<FILENAME>.*):(?<LOCATION>(?<LINE>[0-9]*):(?<COLUMN>[0-9]*))):(?<CATEGORY> error| warning):(?<TEXT>.*)",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/msbuild/blob/b75ae9ed59e4e35f38950070c886d20019fe7afd/src/Shared/CanonicalError.cs",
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
        index: 12035usize,
        id: "591083d8ac66b96d",
        pattern: "^\\s*(#|(\\/\\/))",
        engine: ".NET Regex",
        url: "https://github.com/fsprojects/Paket/blob/21b88e5be90334b8cce3d364ca74965147fa6aff/src/Paket.Core/PaketConfigFiles/TemplateFile.fs",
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
        index: 12103usize,
        id: "a3254f8add865543",
        pattern: "^\\s*(\\n|$)",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/docfx/blob/99467658e2303a46aa238e330e8172c341d586de/src/Docfx.Build/TableOfContents/MarkdownTocReader.cs",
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
        index: 10375usize,
        id: "4f9c7f49588acb91",
        pattern: "^.*(::)?(u|ums|ft|oa|exc|exf)[+-]\\d",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/launcher/Plugins/Microsoft.PowerToys.Run.Plugin.TimeDate/Components/TimeAndDateHelper.cs",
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
        index: 12135usize,
        id: "768b4aa7d5141d3c",
        pattern: "^\\s*<!--[\\s\\S]*?-->\\s*(\\n|$)",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/docfx/blob/99467658e2303a46aa238e330e8172c341d586de/src/Docfx.Build/TableOfContents/MarkdownTocReader.cs",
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
        index: 12069usize,
        id: "527758891b63134d",
        pattern: "^\\s*(?:xref:|@)(\\s*?\\S+?[\\s\\S]*?)\\s*$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/docfx/blob/99467658e2303a46aa238e330e8172c341d586de/src/Docfx.Build/TableOfContents/MarkdownTocReader.cs",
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
    fn setup_native_774cfe3ded87b4d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_774CFE3DED87B4D9,
        GROUP_NAME,
        "count_dotnet_trailer_other_behindthescene_774cfe3ded87b4d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_774cfe3ded87b4d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_774cfe3ded87b4d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_774cfe3ded87b4d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_774cfe3ded87b4d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_774cfe3ded87b4d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_774cfe3ded87b4d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_774cfe3ded87b4d9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_774cfe3ded87b4d9)]
    #[bench::space_run(args = (8usize), setup = setup_native_774cfe3ded87b4d9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_774cfe3ded87b4d9)]
    #[bench::alternating(args = (10usize), setup = setup_native_774cfe3ded87b4d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_774cfe3ded87b4d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_774cfe3ded87b4d9)]
    fn native_774cfe3ded87b4d9(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_774cfe3ded87b4d9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_774cfe3ded87b4d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_774CFE3DED87B4D9,
        GROUP_NAME,
        "count_rust_trailer_other_behindthescene_774cfe3ded87b4d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_774cfe3ded87b4d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_774cfe3ded87b4d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_774cfe3ded87b4d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_774cfe3ded87b4d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_774cfe3ded87b4d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_774cfe3ded87b4d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_774cfe3ded87b4d9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_774cfe3ded87b4d9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_774cfe3ded87b4d9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_774cfe3ded87b4d9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_774cfe3ded87b4d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_774cfe3ded87b4d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_774cfe3ded87b4d9)]
    fn rust_774cfe3ded87b4d9(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_774cfe3ded87b4d9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_774cfe3ded87b4d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_774CFE3DED87B4D9,
        GROUP_NAME,
        "count_rust_trailer_other_behindthescene_774cfe3ded87b4d9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_774cfe3ded87b4d9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_774cfe3ded87b4d9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_774cfe3ded87b4d9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_774cfe3ded87b4d9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_774cfe3ded87b4d9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_774cfe3ded87b4d9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_774cfe3ded87b4d9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_774cfe3ded87b4d9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_774cfe3ded87b4d9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_774cfe3ded87b4d9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_774cfe3ded87b4d9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_774cfe3ded87b4d9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_774cfe3ded87b4d9)]
    fn reference_774cfe3ded87b4d9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_774cfe3ded87b4d9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_926b30de1e45ebc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_926B30DE1E45EBC5,
        GROUP_NAME,
        "count_dotnet_b_d_1_3_926b30de1e45ebc5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_926b30de1e45ebc5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_926b30de1e45ebc5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_926b30de1e45ebc5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_926b30de1e45ebc5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_926b30de1e45ebc5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_926b30de1e45ebc5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_926b30de1e45ebc5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_926b30de1e45ebc5)]
    #[bench::space_run(args = (8usize), setup = setup_native_926b30de1e45ebc5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_926b30de1e45ebc5)]
    #[bench::alternating(args = (10usize), setup = setup_native_926b30de1e45ebc5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_926b30de1e45ebc5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_926b30de1e45ebc5)]
    fn native_926b30de1e45ebc5(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_926b30de1e45ebc5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_926b30de1e45ebc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_926B30DE1E45EBC5,
        GROUP_NAME,
        "count_rust_b_d_1_3_926b30de1e45ebc5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_926b30de1e45ebc5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_926b30de1e45ebc5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_926b30de1e45ebc5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_926b30de1e45ebc5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_926b30de1e45ebc5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_926b30de1e45ebc5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_926b30de1e45ebc5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_926b30de1e45ebc5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_926b30de1e45ebc5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_926b30de1e45ebc5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_926b30de1e45ebc5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_926b30de1e45ebc5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_926b30de1e45ebc5)]
    fn rust_926b30de1e45ebc5(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_926b30de1e45ebc5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_926b30de1e45ebc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_926B30DE1E45EBC5,
        GROUP_NAME,
        "count_rust_b_d_1_3_926b30de1e45ebc5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_926b30de1e45ebc5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_926b30de1e45ebc5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_926b30de1e45ebc5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_926b30de1e45ebc5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_926b30de1e45ebc5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_926b30de1e45ebc5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_926b30de1e45ebc5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_926b30de1e45ebc5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_926b30de1e45ebc5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_926b30de1e45ebc5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_926b30de1e45ebc5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_926b30de1e45ebc5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_926b30de1e45ebc5)]
    fn reference_926b30de1e45ebc5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_926b30de1e45ebc5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_39c6fa160be222da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_39C6FA160BE222DA,
        GROUP_NAME,
        "count_dotnet_s_s_39c6fa160be222da"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_39c6fa160be222da)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_39c6fa160be222da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_39c6fa160be222da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_39c6fa160be222da)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_39c6fa160be222da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_39c6fa160be222da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_39c6fa160be222da)]
    #[bench::zero_run(args = (7usize), setup = setup_native_39c6fa160be222da)]
    #[bench::space_run(args = (8usize), setup = setup_native_39c6fa160be222da)]
    #[bench::newline_run(args = (9usize), setup = setup_native_39c6fa160be222da)]
    #[bench::alternating(args = (10usize), setup = setup_native_39c6fa160be222da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_39c6fa160be222da)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_39c6fa160be222da)]
    fn native_39c6fa160be222da(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_39c6fa160be222da"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_39c6fa160be222da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_39C6FA160BE222DA, GROUP_NAME, "count_rust_s_s_39c6fa160be222da")]
    #[bench::empty(args = (0usize), setup = setup_rust_39c6fa160be222da)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_39c6fa160be222da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_39c6fa160be222da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_39c6fa160be222da)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_39c6fa160be222da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_39c6fa160be222da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_39c6fa160be222da)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_39c6fa160be222da)]
    #[bench::space_run(args = (8usize), setup = setup_rust_39c6fa160be222da)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_39c6fa160be222da)]
    #[bench::alternating(args = (10usize), setup = setup_rust_39c6fa160be222da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_39c6fa160be222da)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_39c6fa160be222da)]
    fn rust_39c6fa160be222da(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_39c6fa160be222da"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_39c6fa160be222da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_39C6FA160BE222DA,
        GROUP_NAME,
        "count_rust_s_s_39c6fa160be222da"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_39c6fa160be222da)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_39c6fa160be222da)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_39c6fa160be222da)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_39c6fa160be222da)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_39c6fa160be222da)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_39c6fa160be222da)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_39c6fa160be222da)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_39c6fa160be222da)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_39c6fa160be222da)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_39c6fa160be222da)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_39c6fa160be222da)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_39c6fa160be222da)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_39c6fa160be222da)]
    fn reference_39c6fa160be222da(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_39c6fa160be222da"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d10298c6bb4f1987(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D10298C6BB4F1987,
        GROUP_NAME,
        "count_dotnet_unc_unc_d10298c6bb4f1987"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d10298c6bb4f1987)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d10298c6bb4f1987)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d10298c6bb4f1987)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d10298c6bb4f1987)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d10298c6bb4f1987)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d10298c6bb4f1987)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d10298c6bb4f1987)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d10298c6bb4f1987)]
    #[bench::space_run(args = (8usize), setup = setup_native_d10298c6bb4f1987)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d10298c6bb4f1987)]
    #[bench::alternating(args = (10usize), setup = setup_native_d10298c6bb4f1987)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d10298c6bb4f1987)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d10298c6bb4f1987)]
    fn native_d10298c6bb4f1987(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d10298c6bb4f1987"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d10298c6bb4f1987(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D10298C6BB4F1987,
        GROUP_NAME,
        "count_rust_unc_unc_d10298c6bb4f1987"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d10298c6bb4f1987)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d10298c6bb4f1987)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d10298c6bb4f1987)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d10298c6bb4f1987)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d10298c6bb4f1987)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d10298c6bb4f1987)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d10298c6bb4f1987)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d10298c6bb4f1987)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d10298c6bb4f1987)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d10298c6bb4f1987)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d10298c6bb4f1987)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d10298c6bb4f1987)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d10298c6bb4f1987)]
    fn rust_d10298c6bb4f1987(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d10298c6bb4f1987"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d10298c6bb4f1987(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D10298C6BB4F1987,
        GROUP_NAME,
        "count_rust_unc_unc_d10298c6bb4f1987"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d10298c6bb4f1987)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d10298c6bb4f1987)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d10298c6bb4f1987)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d10298c6bb4f1987)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d10298c6bb4f1987)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d10298c6bb4f1987)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d10298c6bb4f1987)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d10298c6bb4f1987)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d10298c6bb4f1987)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d10298c6bb4f1987)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d10298c6bb4f1987)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d10298c6bb4f1987)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d10298c6bb4f1987)]
    fn reference_d10298c6bb4f1987(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d10298c6bb4f1987"
        );
        std::hint::black_box(result)
    }
    fn setup_native_45bb3ebd3039290c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_45BB3EBD3039290C,
        GROUP_NAME,
        "count_dotnet_img_b_s_srcset_45bb3ebd3039290c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_45bb3ebd3039290c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_45bb3ebd3039290c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_45bb3ebd3039290c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_45bb3ebd3039290c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_45bb3ebd3039290c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_45bb3ebd3039290c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_45bb3ebd3039290c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_45bb3ebd3039290c)]
    #[bench::space_run(args = (8usize), setup = setup_native_45bb3ebd3039290c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_45bb3ebd3039290c)]
    #[bench::alternating(args = (10usize), setup = setup_native_45bb3ebd3039290c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_45bb3ebd3039290c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_45bb3ebd3039290c)]
    fn native_45bb3ebd3039290c(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_45bb3ebd3039290c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_45bb3ebd3039290c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_45BB3EBD3039290C,
        GROUP_NAME,
        "count_rust_img_b_s_srcset_45bb3ebd3039290c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_45bb3ebd3039290c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_45bb3ebd3039290c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_45bb3ebd3039290c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_45bb3ebd3039290c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_45bb3ebd3039290c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_45bb3ebd3039290c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_45bb3ebd3039290c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_45bb3ebd3039290c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_45bb3ebd3039290c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_45bb3ebd3039290c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_45bb3ebd3039290c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_45bb3ebd3039290c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_45bb3ebd3039290c)]
    fn rust_45bb3ebd3039290c(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_45bb3ebd3039290c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_45bb3ebd3039290c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_45BB3EBD3039290C,
        GROUP_NAME,
        "count_rust_img_b_s_srcset_45bb3ebd3039290c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_45bb3ebd3039290c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_45bb3ebd3039290c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_45bb3ebd3039290c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_45bb3ebd3039290c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_45bb3ebd3039290c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_45bb3ebd3039290c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_45bb3ebd3039290c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_45bb3ebd3039290c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_45bb3ebd3039290c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_45bb3ebd3039290c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_45bb3ebd3039290c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_45bb3ebd3039290c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_45bb3ebd3039290c)]
    fn reference_45bb3ebd3039290c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_45bb3ebd3039290c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f88ad7af1a59af02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F88AD7AF1A59AF02,
        GROUP_NAME,
        "count_dotnet_script_hash_a_za_f88ad7af1a59af02"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f88ad7af1a59af02)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f88ad7af1a59af02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f88ad7af1a59af02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f88ad7af1a59af02)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f88ad7af1a59af02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f88ad7af1a59af02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f88ad7af1a59af02)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f88ad7af1a59af02)]
    #[bench::space_run(args = (8usize), setup = setup_native_f88ad7af1a59af02)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f88ad7af1a59af02)]
    #[bench::alternating(args = (10usize), setup = setup_native_f88ad7af1a59af02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f88ad7af1a59af02)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f88ad7af1a59af02)]
    fn native_f88ad7af1a59af02(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f88ad7af1a59af02"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f88ad7af1a59af02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F88AD7AF1A59AF02,
        GROUP_NAME,
        "count_rust_script_hash_a_za_f88ad7af1a59af02"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f88ad7af1a59af02)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f88ad7af1a59af02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f88ad7af1a59af02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f88ad7af1a59af02)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f88ad7af1a59af02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f88ad7af1a59af02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f88ad7af1a59af02)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f88ad7af1a59af02)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f88ad7af1a59af02)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f88ad7af1a59af02)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f88ad7af1a59af02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f88ad7af1a59af02)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f88ad7af1a59af02)]
    fn rust_f88ad7af1a59af02(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f88ad7af1a59af02"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f88ad7af1a59af02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F88AD7AF1A59AF02,
        GROUP_NAME,
        "count_rust_script_hash_a_za_f88ad7af1a59af02"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f88ad7af1a59af02)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f88ad7af1a59af02)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f88ad7af1a59af02)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f88ad7af1a59af02)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f88ad7af1a59af02)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f88ad7af1a59af02)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f88ad7af1a59af02)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f88ad7af1a59af02)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f88ad7af1a59af02)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f88ad7af1a59af02)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f88ad7af1a59af02)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f88ad7af1a59af02)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f88ad7af1a59af02)]
    fn reference_f88ad7af1a59af02(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f88ad7af1a59af02"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1f30a0bdc7c24dfc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1F30A0BDC7C24DFC,
        GROUP_NAME,
        "count_dotnet_key_w_value_1f30a0bdc7c24dfc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1f30a0bdc7c24dfc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1f30a0bdc7c24dfc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1f30a0bdc7c24dfc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1f30a0bdc7c24dfc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1f30a0bdc7c24dfc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1f30a0bdc7c24dfc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1f30a0bdc7c24dfc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1f30a0bdc7c24dfc)]
    #[bench::space_run(args = (8usize), setup = setup_native_1f30a0bdc7c24dfc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1f30a0bdc7c24dfc)]
    #[bench::alternating(args = (10usize), setup = setup_native_1f30a0bdc7c24dfc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1f30a0bdc7c24dfc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1f30a0bdc7c24dfc)]
    fn native_1f30a0bdc7c24dfc(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1f30a0bdc7c24dfc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1f30a0bdc7c24dfc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1F30A0BDC7C24DFC,
        GROUP_NAME,
        "count_rust_key_w_value_1f30a0bdc7c24dfc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1f30a0bdc7c24dfc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1f30a0bdc7c24dfc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1f30a0bdc7c24dfc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1f30a0bdc7c24dfc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1f30a0bdc7c24dfc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1f30a0bdc7c24dfc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1f30a0bdc7c24dfc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1f30a0bdc7c24dfc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1f30a0bdc7c24dfc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1f30a0bdc7c24dfc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1f30a0bdc7c24dfc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1f30a0bdc7c24dfc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1f30a0bdc7c24dfc)]
    fn rust_1f30a0bdc7c24dfc(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1f30a0bdc7c24dfc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1f30a0bdc7c24dfc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1F30A0BDC7C24DFC,
        GROUP_NAME,
        "count_rust_key_w_value_1f30a0bdc7c24dfc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1f30a0bdc7c24dfc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1f30a0bdc7c24dfc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1f30a0bdc7c24dfc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1f30a0bdc7c24dfc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1f30a0bdc7c24dfc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1f30a0bdc7c24dfc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1f30a0bdc7c24dfc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1f30a0bdc7c24dfc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1f30a0bdc7c24dfc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1f30a0bdc7c24dfc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1f30a0bdc7c24dfc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1f30a0bdc7c24dfc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1f30a0bdc7c24dfc)]
    fn reference_1f30a0bdc7c24dfc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1f30a0bdc7c24dfc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_970807dc6b46c155(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_970807DC6B46C155,
        GROUP_NAME,
        "count_dotnet_s_s_d_2_970807dc6b46c155"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_970807dc6b46c155)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_970807dc6b46c155)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_970807dc6b46c155)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_970807dc6b46c155)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_970807dc6b46c155)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_970807dc6b46c155)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_970807dc6b46c155)]
    #[bench::zero_run(args = (7usize), setup = setup_native_970807dc6b46c155)]
    #[bench::space_run(args = (8usize), setup = setup_native_970807dc6b46c155)]
    #[bench::newline_run(args = (9usize), setup = setup_native_970807dc6b46c155)]
    #[bench::alternating(args = (10usize), setup = setup_native_970807dc6b46c155)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_970807dc6b46c155)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_970807dc6b46c155)]
    fn native_970807dc6b46c155(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_970807dc6b46c155"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_970807dc6b46c155(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_970807DC6B46C155,
        GROUP_NAME,
        "count_rust_s_s_d_2_970807dc6b46c155"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_970807dc6b46c155)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_970807dc6b46c155)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_970807dc6b46c155)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_970807dc6b46c155)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_970807dc6b46c155)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_970807dc6b46c155)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_970807dc6b46c155)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_970807dc6b46c155)]
    #[bench::space_run(args = (8usize), setup = setup_rust_970807dc6b46c155)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_970807dc6b46c155)]
    #[bench::alternating(args = (10usize), setup = setup_rust_970807dc6b46c155)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_970807dc6b46c155)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_970807dc6b46c155)]
    fn rust_970807dc6b46c155(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_970807dc6b46c155"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_970807dc6b46c155(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_970807DC6B46C155,
        GROUP_NAME,
        "count_rust_s_s_d_2_970807dc6b46c155"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_970807dc6b46c155)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_970807dc6b46c155)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_970807dc6b46c155)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_970807dc6b46c155)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_970807dc6b46c155)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_970807dc6b46c155)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_970807dc6b46c155)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_970807dc6b46c155)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_970807dc6b46c155)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_970807dc6b46c155)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_970807dc6b46c155)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_970807dc6b46c155)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_970807dc6b46c155)]
    fn reference_970807dc6b46c155(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_970807dc6b46c155"
        );
        std::hint::black_box(result)
    }
    fn setup_native_04ed728bc6930c27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_04ED728BC6930C27, GROUP_NAME, "count_dotnet_v_04ed728bc6930c27")]
    #[bench::empty(args = (0usize), setup = setup_native_04ed728bc6930c27)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_04ed728bc6930c27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_04ed728bc6930c27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_04ed728bc6930c27)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_04ed728bc6930c27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_04ed728bc6930c27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_04ed728bc6930c27)]
    #[bench::zero_run(args = (7usize), setup = setup_native_04ed728bc6930c27)]
    #[bench::space_run(args = (8usize), setup = setup_native_04ed728bc6930c27)]
    #[bench::newline_run(args = (9usize), setup = setup_native_04ed728bc6930c27)]
    #[bench::alternating(args = (10usize), setup = setup_native_04ed728bc6930c27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_04ed728bc6930c27)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_04ed728bc6930c27)]
    fn native_04ed728bc6930c27(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_04ed728bc6930c27"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_04ed728bc6930c27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_04ED728BC6930C27, GROUP_NAME, "count_rust_v_04ed728bc6930c27")]
    #[bench::empty(args = (0usize), setup = setup_rust_04ed728bc6930c27)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_04ed728bc6930c27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_04ed728bc6930c27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_04ed728bc6930c27)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_04ed728bc6930c27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_04ed728bc6930c27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_04ed728bc6930c27)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_04ed728bc6930c27)]
    #[bench::space_run(args = (8usize), setup = setup_rust_04ed728bc6930c27)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_04ed728bc6930c27)]
    #[bench::alternating(args = (10usize), setup = setup_rust_04ed728bc6930c27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_04ed728bc6930c27)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_04ed728bc6930c27)]
    fn rust_04ed728bc6930c27(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_04ed728bc6930c27"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_04ed728bc6930c27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_04ED728BC6930C27,
        GROUP_NAME,
        "count_rust_v_04ed728bc6930c27"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_04ed728bc6930c27)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_04ed728bc6930c27)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_04ed728bc6930c27)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_04ed728bc6930c27)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_04ed728bc6930c27)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_04ed728bc6930c27)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_04ed728bc6930c27)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_04ed728bc6930c27)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_04ed728bc6930c27)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_04ed728bc6930c27)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_04ed728bc6930c27)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_04ed728bc6930c27)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_04ed728bc6930c27)]
    fn reference_04ed728bc6930c27(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_04ed728bc6930c27"
        );
        std::hint::black_box(result)
    }
    fn setup_native_84823253e97e03cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_84823253E97E03CD,
        GROUP_NAME,
        "count_dotnet_list_84823253e97e03cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_84823253e97e03cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_84823253e97e03cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_84823253e97e03cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_84823253e97e03cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_84823253e97e03cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_84823253e97e03cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_84823253e97e03cd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_84823253e97e03cd)]
    #[bench::space_run(args = (8usize), setup = setup_native_84823253e97e03cd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_84823253e97e03cd)]
    #[bench::alternating(args = (10usize), setup = setup_native_84823253e97e03cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_84823253e97e03cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_84823253e97e03cd)]
    fn native_84823253e97e03cd(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_84823253e97e03cd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_84823253e97e03cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_84823253E97E03CD, GROUP_NAME, "count_rust_list_84823253e97e03cd")]
    #[bench::empty(args = (0usize), setup = setup_rust_84823253e97e03cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_84823253e97e03cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_84823253e97e03cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_84823253e97e03cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_84823253e97e03cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_84823253e97e03cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_84823253e97e03cd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_84823253e97e03cd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_84823253e97e03cd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_84823253e97e03cd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_84823253e97e03cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_84823253e97e03cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_84823253e97e03cd)]
    fn rust_84823253e97e03cd(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_84823253e97e03cd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_84823253e97e03cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_84823253E97E03CD,
        GROUP_NAME,
        "count_rust_list_84823253e97e03cd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_84823253e97e03cd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_84823253e97e03cd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_84823253e97e03cd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_84823253e97e03cd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_84823253e97e03cd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_84823253e97e03cd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_84823253e97e03cd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_84823253e97e03cd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_84823253e97e03cd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_84823253e97e03cd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_84823253e97e03cd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_84823253e97e03cd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_84823253e97e03cd)]
    fn reference_84823253e97e03cd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_84823253e97e03cd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4c405786849c349b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4C405786849C349B,
        GROUP_NAME,
        "count_dotnet_d_1_2_d_4c405786849c349b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4c405786849c349b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4c405786849c349b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4c405786849c349b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4c405786849c349b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4c405786849c349b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4c405786849c349b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4c405786849c349b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4c405786849c349b)]
    #[bench::space_run(args = (8usize), setup = setup_native_4c405786849c349b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4c405786849c349b)]
    #[bench::alternating(args = (10usize), setup = setup_native_4c405786849c349b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4c405786849c349b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4c405786849c349b)]
    fn native_4c405786849c349b(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4c405786849c349b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4c405786849c349b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4C405786849C349B,
        GROUP_NAME,
        "count_rust_d_1_2_d_4c405786849c349b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4c405786849c349b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4c405786849c349b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4c405786849c349b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4c405786849c349b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4c405786849c349b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4c405786849c349b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4c405786849c349b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4c405786849c349b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4c405786849c349b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4c405786849c349b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4c405786849c349b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4c405786849c349b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4c405786849c349b)]
    fn rust_4c405786849c349b(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4c405786849c349b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4c405786849c349b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4C405786849C349B,
        GROUP_NAME,
        "count_rust_d_1_2_d_4c405786849c349b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4c405786849c349b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4c405786849c349b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4c405786849c349b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4c405786849c349b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4c405786849c349b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4c405786849c349b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4c405786849c349b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4c405786849c349b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4c405786849c349b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4c405786849c349b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4c405786849c349b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4c405786849c349b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4c405786849c349b)]
    fn reference_4c405786849c349b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4c405786849c349b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f75a9fc82e37bde6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F75A9FC82E37BDE6,
        GROUP_NAME,
        "count_dotnet_url_f75a9fc82e37bde6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f75a9fc82e37bde6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f75a9fc82e37bde6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f75a9fc82e37bde6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f75a9fc82e37bde6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f75a9fc82e37bde6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f75a9fc82e37bde6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f75a9fc82e37bde6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f75a9fc82e37bde6)]
    #[bench::space_run(args = (8usize), setup = setup_native_f75a9fc82e37bde6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f75a9fc82e37bde6)]
    #[bench::alternating(args = (10usize), setup = setup_native_f75a9fc82e37bde6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f75a9fc82e37bde6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f75a9fc82e37bde6)]
    fn native_f75a9fc82e37bde6(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f75a9fc82e37bde6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f75a9fc82e37bde6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F75A9FC82E37BDE6, GROUP_NAME, "count_rust_url_f75a9fc82e37bde6")]
    #[bench::empty(args = (0usize), setup = setup_rust_f75a9fc82e37bde6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f75a9fc82e37bde6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f75a9fc82e37bde6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f75a9fc82e37bde6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f75a9fc82e37bde6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f75a9fc82e37bde6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f75a9fc82e37bde6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f75a9fc82e37bde6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f75a9fc82e37bde6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f75a9fc82e37bde6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f75a9fc82e37bde6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f75a9fc82e37bde6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f75a9fc82e37bde6)]
    fn rust_f75a9fc82e37bde6(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f75a9fc82e37bde6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f75a9fc82e37bde6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F75A9FC82E37BDE6,
        GROUP_NAME,
        "count_rust_url_f75a9fc82e37bde6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f75a9fc82e37bde6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f75a9fc82e37bde6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f75a9fc82e37bde6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f75a9fc82e37bde6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f75a9fc82e37bde6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f75a9fc82e37bde6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f75a9fc82e37bde6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f75a9fc82e37bde6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f75a9fc82e37bde6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f75a9fc82e37bde6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f75a9fc82e37bde6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f75a9fc82e37bde6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f75a9fc82e37bde6)]
    fn reference_f75a9fc82e37bde6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f75a9fc82e37bde6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eb01b51a4b83e458(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EB01B51A4B83E458,
        GROUP_NAME,
        "count_dotnet_19_20_d_2_eb01b51a4b83e458"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eb01b51a4b83e458)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eb01b51a4b83e458)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eb01b51a4b83e458)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eb01b51a4b83e458)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eb01b51a4b83e458)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eb01b51a4b83e458)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eb01b51a4b83e458)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eb01b51a4b83e458)]
    #[bench::space_run(args = (8usize), setup = setup_native_eb01b51a4b83e458)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eb01b51a4b83e458)]
    #[bench::alternating(args = (10usize), setup = setup_native_eb01b51a4b83e458)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eb01b51a4b83e458)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eb01b51a4b83e458)]
    fn native_eb01b51a4b83e458(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eb01b51a4b83e458"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eb01b51a4b83e458(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EB01B51A4B83E458,
        GROUP_NAME,
        "count_rust_19_20_d_2_eb01b51a4b83e458"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eb01b51a4b83e458)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eb01b51a4b83e458)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eb01b51a4b83e458)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eb01b51a4b83e458)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eb01b51a4b83e458)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eb01b51a4b83e458)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eb01b51a4b83e458)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eb01b51a4b83e458)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eb01b51a4b83e458)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eb01b51a4b83e458)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eb01b51a4b83e458)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eb01b51a4b83e458)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eb01b51a4b83e458)]
    fn rust_eb01b51a4b83e458(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eb01b51a4b83e458"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eb01b51a4b83e458(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EB01B51A4B83E458,
        GROUP_NAME,
        "count_rust_19_20_d_2_eb01b51a4b83e458"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eb01b51a4b83e458)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eb01b51a4b83e458)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eb01b51a4b83e458)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eb01b51a4b83e458)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eb01b51a4b83e458)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eb01b51a4b83e458)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eb01b51a4b83e458)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eb01b51a4b83e458)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eb01b51a4b83e458)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eb01b51a4b83e458)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eb01b51a4b83e458)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eb01b51a4b83e458)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eb01b51a4b83e458)]
    fn reference_eb01b51a4b83e458(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eb01b51a4b83e458"
        );
        std::hint::black_box(result)
    }
    fn setup_native_30f6e9ef1918d1fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_30F6E9EF1918D1FB,
        GROUP_NAME,
        "count_dotnet_title_absoluteepisode_d_1_30f6e9ef1918d1fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_30f6e9ef1918d1fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_30f6e9ef1918d1fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_30f6e9ef1918d1fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_30f6e9ef1918d1fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_30f6e9ef1918d1fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_30f6e9ef1918d1fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_30f6e9ef1918d1fb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_30f6e9ef1918d1fb)]
    #[bench::space_run(args = (8usize), setup = setup_native_30f6e9ef1918d1fb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_30f6e9ef1918d1fb)]
    #[bench::alternating(args = (10usize), setup = setup_native_30f6e9ef1918d1fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_30f6e9ef1918d1fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_30f6e9ef1918d1fb)]
    fn native_30f6e9ef1918d1fb(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_30f6e9ef1918d1fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_30f6e9ef1918d1fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_30F6E9EF1918D1FB,
        GROUP_NAME,
        "count_rust_title_absoluteepisode_d_1_30f6e9ef1918d1fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_30f6e9ef1918d1fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_30f6e9ef1918d1fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_30f6e9ef1918d1fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_30f6e9ef1918d1fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_30f6e9ef1918d1fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_30f6e9ef1918d1fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_30f6e9ef1918d1fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_30f6e9ef1918d1fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_30f6e9ef1918d1fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_30f6e9ef1918d1fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_30f6e9ef1918d1fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_30f6e9ef1918d1fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_30f6e9ef1918d1fb)]
    fn rust_30f6e9ef1918d1fb(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_30f6e9ef1918d1fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_30f6e9ef1918d1fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_30F6E9EF1918D1FB,
        GROUP_NAME,
        "count_rust_title_absoluteepisode_d_1_30f6e9ef1918d1fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_30f6e9ef1918d1fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_30f6e9ef1918d1fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_30f6e9ef1918d1fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_30f6e9ef1918d1fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_30f6e9ef1918d1fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_30f6e9ef1918d1fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_30f6e9ef1918d1fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_30f6e9ef1918d1fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_30f6e9ef1918d1fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_30f6e9ef1918d1fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_30f6e9ef1918d1fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_30f6e9ef1918d1fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_30f6e9ef1918d1fb)]
    fn reference_30f6e9ef1918d1fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_30f6e9ef1918d1fb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_67f606e18f5e1d83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_67F606E18F5E1D83,
        GROUP_NAME,
        "count_dotnet_title_airday_1_2_67f606e18f5e1d83"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_67f606e18f5e1d83)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_67f606e18f5e1d83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_67f606e18f5e1d83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_67f606e18f5e1d83)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_67f606e18f5e1d83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_67f606e18f5e1d83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_67f606e18f5e1d83)]
    #[bench::zero_run(args = (7usize), setup = setup_native_67f606e18f5e1d83)]
    #[bench::space_run(args = (8usize), setup = setup_native_67f606e18f5e1d83)]
    #[bench::newline_run(args = (9usize), setup = setup_native_67f606e18f5e1d83)]
    #[bench::alternating(args = (10usize), setup = setup_native_67f606e18f5e1d83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_67f606e18f5e1d83)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_67f606e18f5e1d83)]
    fn native_67f606e18f5e1d83(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_67f606e18f5e1d83"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_67f606e18f5e1d83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_67F606E18F5E1D83,
        GROUP_NAME,
        "count_rust_title_airday_1_2_67f606e18f5e1d83"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_67f606e18f5e1d83)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_67f606e18f5e1d83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_67f606e18f5e1d83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_67f606e18f5e1d83)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_67f606e18f5e1d83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_67f606e18f5e1d83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_67f606e18f5e1d83)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_67f606e18f5e1d83)]
    #[bench::space_run(args = (8usize), setup = setup_rust_67f606e18f5e1d83)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_67f606e18f5e1d83)]
    #[bench::alternating(args = (10usize), setup = setup_rust_67f606e18f5e1d83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_67f606e18f5e1d83)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_67f606e18f5e1d83)]
    fn rust_67f606e18f5e1d83(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_67f606e18f5e1d83"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_67f606e18f5e1d83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_67F606E18F5E1D83,
        GROUP_NAME,
        "count_rust_title_airday_1_2_67f606e18f5e1d83"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_67f606e18f5e1d83)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_67f606e18f5e1d83)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_67f606e18f5e1d83)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_67f606e18f5e1d83)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_67f606e18f5e1d83)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_67f606e18f5e1d83)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_67f606e18f5e1d83)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_67f606e18f5e1d83)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_67f606e18f5e1d83)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_67f606e18f5e1d83)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_67f606e18f5e1d83)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_67f606e18f5e1d83)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_67f606e18f5e1d83)]
    fn reference_67f606e18f5e1d83(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_67f606e18f5e1d83"
        );
        std::hint::black_box(result)
    }
    fn setup_native_586f14af93a01bec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_586F14AF93A01BEC,
        GROUP_NAME,
        "count_dotnet_title_w_year_d_586f14af93a01bec"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_586f14af93a01bec)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_586f14af93a01bec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_586f14af93a01bec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_586f14af93a01bec)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_586f14af93a01bec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_586f14af93a01bec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_586f14af93a01bec)]
    #[bench::zero_run(args = (7usize), setup = setup_native_586f14af93a01bec)]
    #[bench::space_run(args = (8usize), setup = setup_native_586f14af93a01bec)]
    #[bench::newline_run(args = (9usize), setup = setup_native_586f14af93a01bec)]
    #[bench::alternating(args = (10usize), setup = setup_native_586f14af93a01bec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_586f14af93a01bec)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_586f14af93a01bec)]
    fn native_586f14af93a01bec(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_586f14af93a01bec"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_586f14af93a01bec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_586F14AF93A01BEC,
        GROUP_NAME,
        "count_rust_title_w_year_d_586f14af93a01bec"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_586f14af93a01bec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_586f14af93a01bec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_586f14af93a01bec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_586f14af93a01bec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_586f14af93a01bec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_586f14af93a01bec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_586f14af93a01bec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_586f14af93a01bec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_586f14af93a01bec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_586f14af93a01bec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_586f14af93a01bec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_586f14af93a01bec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_586f14af93a01bec)]
    fn rust_586f14af93a01bec(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_586f14af93a01bec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_586f14af93a01bec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_586F14AF93A01BEC,
        GROUP_NAME,
        "count_rust_title_w_year_d_586f14af93a01bec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_586f14af93a01bec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_586f14af93a01bec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_586f14af93a01bec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_586f14af93a01bec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_586f14af93a01bec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_586f14af93a01bec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_586f14af93a01bec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_586f14af93a01bec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_586f14af93a01bec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_586f14af93a01bec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_586f14af93a01bec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_586f14af93a01bec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_586f14af93a01bec)]
    fn reference_586f14af93a01bec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_586f14af93a01bec"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d92ed61a6075e474(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D92ED61A6075E474,
        GROUP_NAME,
        "count_dotnet_d_n_d92ed61a6075e474"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d92ed61a6075e474)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d92ed61a6075e474)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d92ed61a6075e474)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d92ed61a6075e474)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d92ed61a6075e474)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d92ed61a6075e474)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d92ed61a6075e474)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d92ed61a6075e474)]
    #[bench::space_run(args = (8usize), setup = setup_native_d92ed61a6075e474)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d92ed61a6075e474)]
    #[bench::alternating(args = (10usize), setup = setup_native_d92ed61a6075e474)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d92ed61a6075e474)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d92ed61a6075e474)]
    fn native_d92ed61a6075e474(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d92ed61a6075e474"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d92ed61a6075e474(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D92ED61A6075E474, GROUP_NAME, "count_rust_d_n_d92ed61a6075e474")]
    #[bench::empty(args = (0usize), setup = setup_rust_d92ed61a6075e474)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d92ed61a6075e474)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d92ed61a6075e474)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d92ed61a6075e474)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d92ed61a6075e474)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d92ed61a6075e474)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d92ed61a6075e474)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d92ed61a6075e474)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d92ed61a6075e474)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d92ed61a6075e474)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d92ed61a6075e474)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d92ed61a6075e474)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d92ed61a6075e474)]
    fn rust_d92ed61a6075e474(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d92ed61a6075e474"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d92ed61a6075e474(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D92ED61A6075E474,
        GROUP_NAME,
        "count_rust_d_n_d92ed61a6075e474"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d92ed61a6075e474)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d92ed61a6075e474)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d92ed61a6075e474)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d92ed61a6075e474)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d92ed61a6075e474)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d92ed61a6075e474)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d92ed61a6075e474)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d92ed61a6075e474)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d92ed61a6075e474)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d92ed61a6075e474)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d92ed61a6075e474)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d92ed61a6075e474)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d92ed61a6075e474)]
    fn reference_d92ed61a6075e474(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d92ed61a6075e474"
        );
        std::hint::black_box(result)
    }
    fn setup_native_37820459f64c29ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_37820459F64C29ED,
        GROUP_NAME,
        "count_dotnet_lpt_d_com_d_37820459f64c29ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_37820459f64c29ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_37820459f64c29ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_37820459f64c29ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_37820459f64c29ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_37820459f64c29ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_37820459f64c29ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_37820459f64c29ed)]
    #[bench::zero_run(args = (7usize), setup = setup_native_37820459f64c29ed)]
    #[bench::space_run(args = (8usize), setup = setup_native_37820459f64c29ed)]
    #[bench::newline_run(args = (9usize), setup = setup_native_37820459f64c29ed)]
    #[bench::alternating(args = (10usize), setup = setup_native_37820459f64c29ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_37820459f64c29ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_37820459f64c29ed)]
    fn native_37820459f64c29ed(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_37820459f64c29ed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_37820459f64c29ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_37820459F64C29ED,
        GROUP_NAME,
        "count_rust_lpt_d_com_d_37820459f64c29ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_37820459f64c29ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_37820459f64c29ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_37820459f64c29ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_37820459f64c29ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_37820459f64c29ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_37820459f64c29ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_37820459f64c29ed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_37820459f64c29ed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_37820459f64c29ed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_37820459f64c29ed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_37820459f64c29ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_37820459f64c29ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_37820459f64c29ed)]
    fn rust_37820459f64c29ed(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_37820459f64c29ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_37820459f64c29ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_37820459F64C29ED,
        GROUP_NAME,
        "count_rust_lpt_d_com_d_37820459f64c29ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_37820459f64c29ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_37820459f64c29ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_37820459f64c29ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_37820459f64c29ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_37820459f64c29ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_37820459f64c29ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_37820459f64c29ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_37820459f64c29ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_37820459f64c29ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_37820459f64c29ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_37820459f64c29ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_37820459f64c29ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_37820459f64c29ed)]
    fn reference_37820459f64c29ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_37820459f64c29ed"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a398394959614af5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A398394959614AF5,
        GROUP_NAME,
        "count_dotnet_merge_main_d_merge_a398394959614af5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a398394959614af5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a398394959614af5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a398394959614af5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a398394959614af5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a398394959614af5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a398394959614af5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a398394959614af5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a398394959614af5)]
    #[bench::space_run(args = (8usize), setup = setup_native_a398394959614af5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a398394959614af5)]
    #[bench::alternating(args = (10usize), setup = setup_native_a398394959614af5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a398394959614af5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a398394959614af5)]
    fn native_a398394959614af5(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a398394959614af5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a398394959614af5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A398394959614AF5,
        GROUP_NAME,
        "count_rust_merge_main_d_merge_a398394959614af5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a398394959614af5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a398394959614af5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a398394959614af5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a398394959614af5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a398394959614af5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a398394959614af5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a398394959614af5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a398394959614af5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a398394959614af5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a398394959614af5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a398394959614af5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a398394959614af5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a398394959614af5)]
    fn rust_a398394959614af5(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a398394959614af5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a398394959614af5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A398394959614AF5,
        GROUP_NAME,
        "count_rust_merge_main_d_merge_a398394959614af5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a398394959614af5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a398394959614af5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a398394959614af5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a398394959614af5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a398394959614af5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a398394959614af5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a398394959614af5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a398394959614af5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a398394959614af5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a398394959614af5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a398394959614af5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a398394959614af5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a398394959614af5)]
    fn reference_a398394959614af5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a398394959614af5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f1d3a1f0e1a9dbe0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F1D3A1F0E1A9DBE0,
        GROUP_NAME,
        "count_dotnet_season_d_specials_f1d3a1f0e1a9dbe0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f1d3a1f0e1a9dbe0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f1d3a1f0e1a9dbe0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f1d3a1f0e1a9dbe0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f1d3a1f0e1a9dbe0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f1d3a1f0e1a9dbe0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f1d3a1f0e1a9dbe0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f1d3a1f0e1a9dbe0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f1d3a1f0e1a9dbe0)]
    #[bench::space_run(args = (8usize), setup = setup_native_f1d3a1f0e1a9dbe0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f1d3a1f0e1a9dbe0)]
    #[bench::alternating(args = (10usize), setup = setup_native_f1d3a1f0e1a9dbe0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f1d3a1f0e1a9dbe0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f1d3a1f0e1a9dbe0)]
    fn native_f1d3a1f0e1a9dbe0(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f1d3a1f0e1a9dbe0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f1d3a1f0e1a9dbe0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F1D3A1F0E1A9DBE0,
        GROUP_NAME,
        "count_rust_season_d_specials_f1d3a1f0e1a9dbe0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f1d3a1f0e1a9dbe0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f1d3a1f0e1a9dbe0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f1d3a1f0e1a9dbe0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f1d3a1f0e1a9dbe0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f1d3a1f0e1a9dbe0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f1d3a1f0e1a9dbe0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f1d3a1f0e1a9dbe0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f1d3a1f0e1a9dbe0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f1d3a1f0e1a9dbe0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f1d3a1f0e1a9dbe0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f1d3a1f0e1a9dbe0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f1d3a1f0e1a9dbe0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f1d3a1f0e1a9dbe0)]
    fn rust_f1d3a1f0e1a9dbe0(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f1d3a1f0e1a9dbe0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f1d3a1f0e1a9dbe0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F1D3A1F0E1A9DBE0,
        GROUP_NAME,
        "count_rust_season_d_specials_f1d3a1f0e1a9dbe0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f1d3a1f0e1a9dbe0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f1d3a1f0e1a9dbe0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f1d3a1f0e1a9dbe0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f1d3a1f0e1a9dbe0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f1d3a1f0e1a9dbe0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f1d3a1f0e1a9dbe0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f1d3a1f0e1a9dbe0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f1d3a1f0e1a9dbe0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f1d3a1f0e1a9dbe0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f1d3a1f0e1a9dbe0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f1d3a1f0e1a9dbe0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f1d3a1f0e1a9dbe0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f1d3a1f0e1a9dbe0)]
    fn reference_f1d3a1f0e1a9dbe0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f1d3a1f0e1a9dbe0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8163db686fbb381b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8163DB686FBB381B,
        GROUP_NAME,
        "count_dotnet_d_1_10_tt_8163db686fbb381b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8163db686fbb381b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8163db686fbb381b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8163db686fbb381b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8163db686fbb381b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8163db686fbb381b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8163db686fbb381b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8163db686fbb381b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8163db686fbb381b)]
    #[bench::space_run(args = (8usize), setup = setup_native_8163db686fbb381b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8163db686fbb381b)]
    #[bench::alternating(args = (10usize), setup = setup_native_8163db686fbb381b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8163db686fbb381b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8163db686fbb381b)]
    fn native_8163db686fbb381b(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8163db686fbb381b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8163db686fbb381b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8163DB686FBB381B,
        GROUP_NAME,
        "count_rust_d_1_10_tt_8163db686fbb381b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8163db686fbb381b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8163db686fbb381b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8163db686fbb381b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8163db686fbb381b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8163db686fbb381b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8163db686fbb381b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8163db686fbb381b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8163db686fbb381b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8163db686fbb381b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8163db686fbb381b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8163db686fbb381b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8163db686fbb381b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8163db686fbb381b)]
    fn rust_8163db686fbb381b(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8163db686fbb381b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8163db686fbb381b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8163DB686FBB381B,
        GROUP_NAME,
        "count_rust_d_1_10_tt_8163db686fbb381b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8163db686fbb381b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8163db686fbb381b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8163db686fbb381b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8163db686fbb381b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8163db686fbb381b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8163db686fbb381b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8163db686fbb381b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8163db686fbb381b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8163db686fbb381b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8163db686fbb381b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8163db686fbb381b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8163db686fbb381b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8163db686fbb381b)]
    fn reference_8163db686fbb381b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8163db686fbb381b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5a2d75bfd5b6756f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5A2D75BFD5B6756F,
        GROUP_NAME,
        "count_dotnet_http_https_5a2d75bfd5b6756f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5a2d75bfd5b6756f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5a2d75bfd5b6756f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5a2d75bfd5b6756f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5a2d75bfd5b6756f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5a2d75bfd5b6756f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5a2d75bfd5b6756f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5a2d75bfd5b6756f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5a2d75bfd5b6756f)]
    #[bench::space_run(args = (8usize), setup = setup_native_5a2d75bfd5b6756f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5a2d75bfd5b6756f)]
    #[bench::alternating(args = (10usize), setup = setup_native_5a2d75bfd5b6756f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5a2d75bfd5b6756f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5a2d75bfd5b6756f)]
    fn native_5a2d75bfd5b6756f(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5a2d75bfd5b6756f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5a2d75bfd5b6756f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5A2D75BFD5B6756F,
        GROUP_NAME,
        "count_rust_http_https_5a2d75bfd5b6756f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5a2d75bfd5b6756f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5a2d75bfd5b6756f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5a2d75bfd5b6756f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5a2d75bfd5b6756f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5a2d75bfd5b6756f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5a2d75bfd5b6756f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5a2d75bfd5b6756f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5a2d75bfd5b6756f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5a2d75bfd5b6756f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5a2d75bfd5b6756f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5a2d75bfd5b6756f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5a2d75bfd5b6756f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5a2d75bfd5b6756f)]
    fn rust_5a2d75bfd5b6756f(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5a2d75bfd5b6756f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5a2d75bfd5b6756f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5A2D75BFD5B6756F,
        GROUP_NAME,
        "count_rust_http_https_5a2d75bfd5b6756f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5a2d75bfd5b6756f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5a2d75bfd5b6756f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5a2d75bfd5b6756f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5a2d75bfd5b6756f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5a2d75bfd5b6756f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5a2d75bfd5b6756f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5a2d75bfd5b6756f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5a2d75bfd5b6756f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5a2d75bfd5b6756f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5a2d75bfd5b6756f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5a2d75bfd5b6756f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5a2d75bfd5b6756f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5a2d75bfd5b6756f)]
    fn reference_5a2d75bfd5b6756f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5a2d75bfd5b6756f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bf43917addadf0fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BF43917ADDADF0FC,
        GROUP_NAME,
        "count_dotnet_a_an_the_s_bf43917addadf0fc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bf43917addadf0fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bf43917addadf0fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bf43917addadf0fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bf43917addadf0fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bf43917addadf0fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bf43917addadf0fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bf43917addadf0fc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bf43917addadf0fc)]
    #[bench::space_run(args = (8usize), setup = setup_native_bf43917addadf0fc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bf43917addadf0fc)]
    #[bench::alternating(args = (10usize), setup = setup_native_bf43917addadf0fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bf43917addadf0fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bf43917addadf0fc)]
    fn native_bf43917addadf0fc(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bf43917addadf0fc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bf43917addadf0fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BF43917ADDADF0FC,
        GROUP_NAME,
        "count_rust_a_an_the_s_bf43917addadf0fc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bf43917addadf0fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bf43917addadf0fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bf43917addadf0fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bf43917addadf0fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bf43917addadf0fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bf43917addadf0fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bf43917addadf0fc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bf43917addadf0fc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bf43917addadf0fc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bf43917addadf0fc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bf43917addadf0fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bf43917addadf0fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bf43917addadf0fc)]
    fn rust_bf43917addadf0fc(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bf43917addadf0fc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bf43917addadf0fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BF43917ADDADF0FC,
        GROUP_NAME,
        "count_rust_a_an_the_s_bf43917addadf0fc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bf43917addadf0fc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bf43917addadf0fc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bf43917addadf0fc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bf43917addadf0fc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bf43917addadf0fc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bf43917addadf0fc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bf43917addadf0fc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bf43917addadf0fc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bf43917addadf0fc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bf43917addadf0fc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bf43917addadf0fc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bf43917addadf0fc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bf43917addadf0fc)]
    fn reference_bf43917addadf0fc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bf43917addadf0fc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0f877d9b66791c74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0F877D9B66791C74,
        GROUP_NAME,
        "count_dotnet_a_name_id_w_0f877d9b66791c74"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0f877d9b66791c74)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0f877d9b66791c74)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0f877d9b66791c74)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0f877d9b66791c74)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0f877d9b66791c74)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0f877d9b66791c74)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0f877d9b66791c74)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0f877d9b66791c74)]
    #[bench::space_run(args = (8usize), setup = setup_native_0f877d9b66791c74)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0f877d9b66791c74)]
    #[bench::alternating(args = (10usize), setup = setup_native_0f877d9b66791c74)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0f877d9b66791c74)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0f877d9b66791c74)]
    fn native_0f877d9b66791c74(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0f877d9b66791c74"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0f877d9b66791c74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0F877D9B66791C74,
        GROUP_NAME,
        "count_rust_a_name_id_w_0f877d9b66791c74"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0f877d9b66791c74)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0f877d9b66791c74)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0f877d9b66791c74)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0f877d9b66791c74)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0f877d9b66791c74)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0f877d9b66791c74)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0f877d9b66791c74)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0f877d9b66791c74)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0f877d9b66791c74)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0f877d9b66791c74)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0f877d9b66791c74)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0f877d9b66791c74)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0f877d9b66791c74)]
    fn rust_0f877d9b66791c74(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0f877d9b66791c74"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f877d9b66791c74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F877D9B66791C74,
        GROUP_NAME,
        "count_rust_a_name_id_w_0f877d9b66791c74"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f877d9b66791c74)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f877d9b66791c74)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f877d9b66791c74)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f877d9b66791c74)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f877d9b66791c74)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f877d9b66791c74)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f877d9b66791c74)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f877d9b66791c74)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f877d9b66791c74)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f877d9b66791c74)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f877d9b66791c74)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f877d9b66791c74)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f877d9b66791c74)]
    fn reference_0f877d9b66791c74(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f877d9b66791c74"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c42364b576dc0e96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C42364B576DC0E96,
        GROUP_NAME,
        "count_dotnet_imdb_list_listid_id_c42364b576dc0e96"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c42364b576dc0e96)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c42364b576dc0e96)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c42364b576dc0e96)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c42364b576dc0e96)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c42364b576dc0e96)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c42364b576dc0e96)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c42364b576dc0e96)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c42364b576dc0e96)]
    #[bench::space_run(args = (8usize), setup = setup_native_c42364b576dc0e96)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c42364b576dc0e96)]
    #[bench::alternating(args = (10usize), setup = setup_native_c42364b576dc0e96)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c42364b576dc0e96)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c42364b576dc0e96)]
    fn native_c42364b576dc0e96(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c42364b576dc0e96"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c42364b576dc0e96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C42364B576DC0E96,
        GROUP_NAME,
        "count_rust_imdb_list_listid_id_c42364b576dc0e96"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c42364b576dc0e96)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c42364b576dc0e96)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c42364b576dc0e96)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c42364b576dc0e96)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c42364b576dc0e96)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c42364b576dc0e96)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c42364b576dc0e96)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c42364b576dc0e96)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c42364b576dc0e96)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c42364b576dc0e96)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c42364b576dc0e96)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c42364b576dc0e96)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c42364b576dc0e96)]
    fn rust_c42364b576dc0e96(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c42364b576dc0e96"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c42364b576dc0e96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C42364B576DC0E96,
        GROUP_NAME,
        "count_rust_imdb_list_listid_id_c42364b576dc0e96"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c42364b576dc0e96)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c42364b576dc0e96)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c42364b576dc0e96)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c42364b576dc0e96)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c42364b576dc0e96)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c42364b576dc0e96)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c42364b576dc0e96)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c42364b576dc0e96)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c42364b576dc0e96)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c42364b576dc0e96)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c42364b576dc0e96)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c42364b576dc0e96)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c42364b576dc0e96)]
    fn reference_c42364b576dc0e96(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c42364b576dc0e96"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_33712beb368e1152(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_33712BEB368E1152,
        GROUP_NAME,
        "count_rust_s_i_python_s_33712beb368e1152"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_33712beb368e1152)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_33712beb368e1152)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_33712beb368e1152)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_33712beb368e1152)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_33712beb368e1152)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_33712beb368e1152)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_33712beb368e1152)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_33712beb368e1152)]
    #[bench::space_run(args = (8usize), setup = setup_rust_33712beb368e1152)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_33712beb368e1152)]
    #[bench::alternating(args = (10usize), setup = setup_rust_33712beb368e1152)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_33712beb368e1152)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_33712beb368e1152)]
    fn rust_33712beb368e1152(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_33712beb368e1152"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_33712beb368e1152(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_33712BEB368E1152,
        GROUP_NAME,
        "count_rust_s_i_python_s_33712beb368e1152"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_33712beb368e1152)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_33712beb368e1152)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_33712beb368e1152)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_33712beb368e1152)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_33712beb368e1152)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_33712beb368e1152)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_33712beb368e1152)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_33712beb368e1152)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_33712beb368e1152)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_33712beb368e1152)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_33712beb368e1152)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_33712beb368e1152)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_33712beb368e1152)]
    fn reference_33712beb368e1152(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_33712beb368e1152"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_191e9e18592cc9fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_191E9E18592CC9FD,
        GROUP_NAME,
        "count_rust_s_origin_filename_location_191e9e18592cc9fd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_191e9e18592cc9fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_191e9e18592cc9fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_191e9e18592cc9fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_191e9e18592cc9fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_191e9e18592cc9fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_191e9e18592cc9fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_191e9e18592cc9fd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_191e9e18592cc9fd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_191e9e18592cc9fd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_191e9e18592cc9fd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_191e9e18592cc9fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_191e9e18592cc9fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_191e9e18592cc9fd)]
    fn rust_191e9e18592cc9fd(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_191e9e18592cc9fd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_191e9e18592cc9fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_191E9E18592CC9FD,
        GROUP_NAME,
        "count_rust_s_origin_filename_location_191e9e18592cc9fd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_191e9e18592cc9fd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_191e9e18592cc9fd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_191e9e18592cc9fd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_191e9e18592cc9fd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_191e9e18592cc9fd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_191e9e18592cc9fd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_191e9e18592cc9fd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_191e9e18592cc9fd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_191e9e18592cc9fd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_191e9e18592cc9fd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_191e9e18592cc9fd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_191e9e18592cc9fd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_191e9e18592cc9fd)]
    fn reference_191e9e18592cc9fd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_191e9e18592cc9fd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_591083d8ac66b96d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_591083D8AC66B96D, GROUP_NAME, "count_dotnet_s_591083d8ac66b96d")]
    #[bench::empty(args = (0usize), setup = setup_native_591083d8ac66b96d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_591083d8ac66b96d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_591083d8ac66b96d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_591083d8ac66b96d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_591083d8ac66b96d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_591083d8ac66b96d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_591083d8ac66b96d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_591083d8ac66b96d)]
    #[bench::space_run(args = (8usize), setup = setup_native_591083d8ac66b96d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_591083d8ac66b96d)]
    #[bench::alternating(args = (10usize), setup = setup_native_591083d8ac66b96d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_591083d8ac66b96d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_591083d8ac66b96d)]
    fn native_591083d8ac66b96d(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_591083d8ac66b96d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_591083d8ac66b96d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_591083D8AC66B96D, GROUP_NAME, "count_rust_s_591083d8ac66b96d")]
    #[bench::empty(args = (0usize), setup = setup_rust_591083d8ac66b96d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_591083d8ac66b96d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_591083d8ac66b96d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_591083d8ac66b96d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_591083d8ac66b96d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_591083d8ac66b96d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_591083d8ac66b96d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_591083d8ac66b96d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_591083d8ac66b96d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_591083d8ac66b96d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_591083d8ac66b96d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_591083d8ac66b96d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_591083d8ac66b96d)]
    fn rust_591083d8ac66b96d(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_591083d8ac66b96d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_591083d8ac66b96d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_591083D8AC66B96D,
        GROUP_NAME,
        "count_rust_s_591083d8ac66b96d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_591083d8ac66b96d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_591083d8ac66b96d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_591083d8ac66b96d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_591083d8ac66b96d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_591083d8ac66b96d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_591083d8ac66b96d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_591083d8ac66b96d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_591083d8ac66b96d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_591083d8ac66b96d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_591083d8ac66b96d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_591083d8ac66b96d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_591083d8ac66b96d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_591083d8ac66b96d)]
    fn reference_591083d8ac66b96d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_591083d8ac66b96d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a3254f8add865543(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A3254F8ADD865543,
        GROUP_NAME,
        "count_dotnet_s_n_a3254f8add865543"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a3254f8add865543)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a3254f8add865543)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a3254f8add865543)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a3254f8add865543)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a3254f8add865543)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a3254f8add865543)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a3254f8add865543)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a3254f8add865543)]
    #[bench::space_run(args = (8usize), setup = setup_native_a3254f8add865543)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a3254f8add865543)]
    #[bench::alternating(args = (10usize), setup = setup_native_a3254f8add865543)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a3254f8add865543)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a3254f8add865543)]
    fn native_a3254f8add865543(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a3254f8add865543"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a3254f8add865543(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A3254F8ADD865543, GROUP_NAME, "count_rust_s_n_a3254f8add865543")]
    #[bench::empty(args = (0usize), setup = setup_rust_a3254f8add865543)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a3254f8add865543)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a3254f8add865543)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a3254f8add865543)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a3254f8add865543)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a3254f8add865543)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a3254f8add865543)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a3254f8add865543)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a3254f8add865543)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a3254f8add865543)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a3254f8add865543)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a3254f8add865543)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a3254f8add865543)]
    fn rust_a3254f8add865543(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a3254f8add865543"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a3254f8add865543(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A3254F8ADD865543,
        GROUP_NAME,
        "count_rust_s_n_a3254f8add865543"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a3254f8add865543)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a3254f8add865543)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a3254f8add865543)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a3254f8add865543)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a3254f8add865543)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a3254f8add865543)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a3254f8add865543)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a3254f8add865543)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a3254f8add865543)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a3254f8add865543)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a3254f8add865543)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a3254f8add865543)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a3254f8add865543)]
    fn reference_a3254f8add865543(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a3254f8add865543"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4f9c7f49588acb91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4F9C7F49588ACB91,
        GROUP_NAME,
        "count_dotnet_u_ums_ft_oa_4f9c7f49588acb91"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4f9c7f49588acb91)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4f9c7f49588acb91)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4f9c7f49588acb91)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4f9c7f49588acb91)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4f9c7f49588acb91)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4f9c7f49588acb91)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4f9c7f49588acb91)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4f9c7f49588acb91)]
    #[bench::space_run(args = (8usize), setup = setup_native_4f9c7f49588acb91)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4f9c7f49588acb91)]
    #[bench::alternating(args = (10usize), setup = setup_native_4f9c7f49588acb91)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4f9c7f49588acb91)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4f9c7f49588acb91)]
    fn native_4f9c7f49588acb91(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4f9c7f49588acb91"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4f9c7f49588acb91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4F9C7F49588ACB91,
        GROUP_NAME,
        "count_rust_u_ums_ft_oa_4f9c7f49588acb91"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4f9c7f49588acb91)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4f9c7f49588acb91)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4f9c7f49588acb91)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4f9c7f49588acb91)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4f9c7f49588acb91)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4f9c7f49588acb91)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4f9c7f49588acb91)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4f9c7f49588acb91)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4f9c7f49588acb91)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4f9c7f49588acb91)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4f9c7f49588acb91)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4f9c7f49588acb91)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4f9c7f49588acb91)]
    fn rust_4f9c7f49588acb91(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4f9c7f49588acb91"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4f9c7f49588acb91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4F9C7F49588ACB91,
        GROUP_NAME,
        "count_rust_u_ums_ft_oa_4f9c7f49588acb91"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4f9c7f49588acb91)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4f9c7f49588acb91)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4f9c7f49588acb91)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4f9c7f49588acb91)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4f9c7f49588acb91)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4f9c7f49588acb91)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4f9c7f49588acb91)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4f9c7f49588acb91)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4f9c7f49588acb91)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4f9c7f49588acb91)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4f9c7f49588acb91)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4f9c7f49588acb91)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4f9c7f49588acb91)]
    fn reference_4f9c7f49588acb91(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4f9c7f49588acb91"
        );
        std::hint::black_box(result)
    }
    fn setup_native_768b4aa7d5141d3c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_768B4AA7D5141D3C,
        GROUP_NAME,
        "count_dotnet_s_s_s_s_768b4aa7d5141d3c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_768b4aa7d5141d3c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_768b4aa7d5141d3c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_768b4aa7d5141d3c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_768b4aa7d5141d3c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_768b4aa7d5141d3c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_768b4aa7d5141d3c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_768b4aa7d5141d3c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_768b4aa7d5141d3c)]
    #[bench::space_run(args = (8usize), setup = setup_native_768b4aa7d5141d3c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_768b4aa7d5141d3c)]
    #[bench::alternating(args = (10usize), setup = setup_native_768b4aa7d5141d3c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_768b4aa7d5141d3c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_768b4aa7d5141d3c)]
    fn native_768b4aa7d5141d3c(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_768b4aa7d5141d3c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_768b4aa7d5141d3c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_768B4AA7D5141D3C,
        GROUP_NAME,
        "count_rust_s_s_s_s_768b4aa7d5141d3c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_768b4aa7d5141d3c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_768b4aa7d5141d3c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_768b4aa7d5141d3c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_768b4aa7d5141d3c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_768b4aa7d5141d3c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_768b4aa7d5141d3c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_768b4aa7d5141d3c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_768b4aa7d5141d3c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_768b4aa7d5141d3c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_768b4aa7d5141d3c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_768b4aa7d5141d3c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_768b4aa7d5141d3c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_768b4aa7d5141d3c)]
    fn rust_768b4aa7d5141d3c(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_768b4aa7d5141d3c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_768b4aa7d5141d3c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_768B4AA7D5141D3C,
        GROUP_NAME,
        "count_rust_s_s_s_s_768b4aa7d5141d3c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_768b4aa7d5141d3c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_768b4aa7d5141d3c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_768b4aa7d5141d3c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_768b4aa7d5141d3c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_768b4aa7d5141d3c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_768b4aa7d5141d3c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_768b4aa7d5141d3c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_768b4aa7d5141d3c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_768b4aa7d5141d3c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_768b4aa7d5141d3c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_768b4aa7d5141d3c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_768b4aa7d5141d3c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_768b4aa7d5141d3c)]
    fn reference_768b4aa7d5141d3c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_768b4aa7d5141d3c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_527758891b63134d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_527758891B63134D,
        GROUP_NAME,
        "count_dotnet_s_xref_s_s_527758891b63134d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_527758891b63134d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_527758891b63134d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_527758891b63134d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_527758891b63134d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_527758891b63134d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_527758891b63134d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_527758891b63134d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_527758891b63134d)]
    #[bench::space_run(args = (8usize), setup = setup_native_527758891b63134d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_527758891b63134d)]
    #[bench::alternating(args = (10usize), setup = setup_native_527758891b63134d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_527758891b63134d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_527758891b63134d)]
    fn native_527758891b63134d(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_527758891b63134d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_527758891b63134d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_527758891B63134D,
        GROUP_NAME,
        "count_rust_s_xref_s_s_527758891b63134d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_527758891b63134d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_527758891b63134d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_527758891b63134d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_527758891b63134d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_527758891b63134d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_527758891b63134d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_527758891b63134d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_527758891b63134d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_527758891b63134d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_527758891b63134d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_527758891b63134d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_527758891b63134d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_527758891b63134d)]
    fn rust_527758891b63134d(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_527758891b63134d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_527758891b63134d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_527758891B63134D,
        GROUP_NAME,
        "count_rust_s_xref_s_s_527758891b63134d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_527758891b63134d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_527758891b63134d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_527758891b63134d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_527758891b63134d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_527758891b63134d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_527758891b63134d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_527758891b63134d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_527758891b63134d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_527758891b63134d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_527758891b63134d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_527758891b63134d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_527758891b63134d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_527758891b63134d)]
    fn reference_527758891b63134d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_527758891b63134d"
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
                criterion::BenchmarkId::new(NATIVE_774CFE3DED87B4D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_774cfe3ded87b4d9(regime);
                    bencher.iter(|| native_774cfe3ded87b4d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_774CFE3DED87B4D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_774cfe3ded87b4d9(regime);
                    bencher.iter(|| rust_774cfe3ded87b4d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_774CFE3DED87B4D9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_774cfe3ded87b4d9(regime);
                    bencher.iter(|| reference_774cfe3ded87b4d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_926B30DE1E45EBC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_926b30de1e45ebc5(regime);
                    bencher.iter(|| native_926b30de1e45ebc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_926B30DE1E45EBC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_926b30de1e45ebc5(regime);
                    bencher.iter(|| rust_926b30de1e45ebc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_926B30DE1E45EBC5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_926b30de1e45ebc5(regime);
                    bencher.iter(|| reference_926b30de1e45ebc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_39C6FA160BE222DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_39c6fa160be222da(regime);
                    bencher.iter(|| native_39c6fa160be222da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_39C6FA160BE222DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_39c6fa160be222da(regime);
                    bencher.iter(|| rust_39c6fa160be222da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_39C6FA160BE222DA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_39c6fa160be222da(regime);
                    bencher.iter(|| reference_39c6fa160be222da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D10298C6BB4F1987.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d10298c6bb4f1987(regime);
                    bencher.iter(|| native_d10298c6bb4f1987(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D10298C6BB4F1987.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d10298c6bb4f1987(regime);
                    bencher.iter(|| rust_d10298c6bb4f1987(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D10298C6BB4F1987.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d10298c6bb4f1987(regime);
                    bencher.iter(|| reference_d10298c6bb4f1987(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_45BB3EBD3039290C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_45bb3ebd3039290c(regime);
                    bencher.iter(|| native_45bb3ebd3039290c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_45BB3EBD3039290C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_45bb3ebd3039290c(regime);
                    bencher.iter(|| rust_45bb3ebd3039290c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_45BB3EBD3039290C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_45bb3ebd3039290c(regime);
                    bencher.iter(|| reference_45bb3ebd3039290c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F88AD7AF1A59AF02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f88ad7af1a59af02(regime);
                    bencher.iter(|| native_f88ad7af1a59af02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F88AD7AF1A59AF02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f88ad7af1a59af02(regime);
                    bencher.iter(|| rust_f88ad7af1a59af02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F88AD7AF1A59AF02.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f88ad7af1a59af02(regime);
                    bencher.iter(|| reference_f88ad7af1a59af02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1F30A0BDC7C24DFC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1f30a0bdc7c24dfc(regime);
                    bencher.iter(|| native_1f30a0bdc7c24dfc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1F30A0BDC7C24DFC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1f30a0bdc7c24dfc(regime);
                    bencher.iter(|| rust_1f30a0bdc7c24dfc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1F30A0BDC7C24DFC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1f30a0bdc7c24dfc(regime);
                    bencher.iter(|| reference_1f30a0bdc7c24dfc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_970807DC6B46C155.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_970807dc6b46c155(regime);
                    bencher.iter(|| native_970807dc6b46c155(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_970807DC6B46C155.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_970807dc6b46c155(regime);
                    bencher.iter(|| rust_970807dc6b46c155(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_970807DC6B46C155.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_970807dc6b46c155(regime);
                    bencher.iter(|| reference_970807dc6b46c155(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_04ED728BC6930C27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_04ed728bc6930c27(regime);
                    bencher.iter(|| native_04ed728bc6930c27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_04ED728BC6930C27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_04ed728bc6930c27(regime);
                    bencher.iter(|| rust_04ed728bc6930c27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_04ED728BC6930C27.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_04ed728bc6930c27(regime);
                    bencher.iter(|| reference_04ed728bc6930c27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_84823253E97E03CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_84823253e97e03cd(regime);
                    bencher.iter(|| native_84823253e97e03cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_84823253E97E03CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_84823253e97e03cd(regime);
                    bencher.iter(|| rust_84823253e97e03cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_84823253E97E03CD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_84823253e97e03cd(regime);
                    bencher.iter(|| reference_84823253e97e03cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4C405786849C349B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4c405786849c349b(regime);
                    bencher.iter(|| native_4c405786849c349b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4C405786849C349B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4c405786849c349b(regime);
                    bencher.iter(|| rust_4c405786849c349b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4C405786849C349B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4c405786849c349b(regime);
                    bencher.iter(|| reference_4c405786849c349b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F75A9FC82E37BDE6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f75a9fc82e37bde6(regime);
                    bencher.iter(|| native_f75a9fc82e37bde6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F75A9FC82E37BDE6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f75a9fc82e37bde6(regime);
                    bencher.iter(|| rust_f75a9fc82e37bde6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F75A9FC82E37BDE6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f75a9fc82e37bde6(regime);
                    bencher.iter(|| reference_f75a9fc82e37bde6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EB01B51A4B83E458.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eb01b51a4b83e458(regime);
                    bencher.iter(|| native_eb01b51a4b83e458(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EB01B51A4B83E458.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eb01b51a4b83e458(regime);
                    bencher.iter(|| rust_eb01b51a4b83e458(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EB01B51A4B83E458.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eb01b51a4b83e458(regime);
                    bencher.iter(|| reference_eb01b51a4b83e458(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_30F6E9EF1918D1FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_30f6e9ef1918d1fb(regime);
                    bencher.iter(|| native_30f6e9ef1918d1fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_30F6E9EF1918D1FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_30f6e9ef1918d1fb(regime);
                    bencher.iter(|| rust_30f6e9ef1918d1fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_30F6E9EF1918D1FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_30f6e9ef1918d1fb(regime);
                    bencher.iter(|| reference_30f6e9ef1918d1fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_67F606E18F5E1D83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_67f606e18f5e1d83(regime);
                    bencher.iter(|| native_67f606e18f5e1d83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_67F606E18F5E1D83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_67f606e18f5e1d83(regime);
                    bencher.iter(|| rust_67f606e18f5e1d83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_67F606E18F5E1D83.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_67f606e18f5e1d83(regime);
                    bencher.iter(|| reference_67f606e18f5e1d83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_586F14AF93A01BEC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_586f14af93a01bec(regime);
                    bencher.iter(|| native_586f14af93a01bec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_586F14AF93A01BEC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_586f14af93a01bec(regime);
                    bencher.iter(|| rust_586f14af93a01bec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_586F14AF93A01BEC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_586f14af93a01bec(regime);
                    bencher.iter(|| reference_586f14af93a01bec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D92ED61A6075E474.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d92ed61a6075e474(regime);
                    bencher.iter(|| native_d92ed61a6075e474(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D92ED61A6075E474.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d92ed61a6075e474(regime);
                    bencher.iter(|| rust_d92ed61a6075e474(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D92ED61A6075E474.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d92ed61a6075e474(regime);
                    bencher.iter(|| reference_d92ed61a6075e474(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_37820459F64C29ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_37820459f64c29ed(regime);
                    bencher.iter(|| native_37820459f64c29ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_37820459F64C29ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_37820459f64c29ed(regime);
                    bencher.iter(|| rust_37820459f64c29ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_37820459F64C29ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_37820459f64c29ed(regime);
                    bencher.iter(|| reference_37820459f64c29ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A398394959614AF5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a398394959614af5(regime);
                    bencher.iter(|| native_a398394959614af5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A398394959614AF5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a398394959614af5(regime);
                    bencher.iter(|| rust_a398394959614af5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A398394959614AF5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a398394959614af5(regime);
                    bencher.iter(|| reference_a398394959614af5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F1D3A1F0E1A9DBE0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f1d3a1f0e1a9dbe0(regime);
                    bencher.iter(|| native_f1d3a1f0e1a9dbe0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F1D3A1F0E1A9DBE0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f1d3a1f0e1a9dbe0(regime);
                    bencher.iter(|| rust_f1d3a1f0e1a9dbe0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F1D3A1F0E1A9DBE0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f1d3a1f0e1a9dbe0(regime);
                    bencher.iter(|| reference_f1d3a1f0e1a9dbe0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8163DB686FBB381B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8163db686fbb381b(regime);
                    bencher.iter(|| native_8163db686fbb381b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8163DB686FBB381B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8163db686fbb381b(regime);
                    bencher.iter(|| rust_8163db686fbb381b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8163DB686FBB381B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8163db686fbb381b(regime);
                    bencher.iter(|| reference_8163db686fbb381b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5A2D75BFD5B6756F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5a2d75bfd5b6756f(regime);
                    bencher.iter(|| native_5a2d75bfd5b6756f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5A2D75BFD5B6756F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5a2d75bfd5b6756f(regime);
                    bencher.iter(|| rust_5a2d75bfd5b6756f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5A2D75BFD5B6756F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5a2d75bfd5b6756f(regime);
                    bencher.iter(|| reference_5a2d75bfd5b6756f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BF43917ADDADF0FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bf43917addadf0fc(regime);
                    bencher.iter(|| native_bf43917addadf0fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BF43917ADDADF0FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bf43917addadf0fc(regime);
                    bencher.iter(|| rust_bf43917addadf0fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BF43917ADDADF0FC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bf43917addadf0fc(regime);
                    bencher.iter(|| reference_bf43917addadf0fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0F877D9B66791C74.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0f877d9b66791c74(regime);
                    bencher.iter(|| native_0f877d9b66791c74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0F877D9B66791C74.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0f877d9b66791c74(regime);
                    bencher.iter(|| rust_0f877d9b66791c74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F877D9B66791C74.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f877d9b66791c74(regime);
                    bencher.iter(|| reference_0f877d9b66791c74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C42364B576DC0E96.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c42364b576dc0e96(regime);
                    bencher.iter(|| native_c42364b576dc0e96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C42364B576DC0E96.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c42364b576dc0e96(regime);
                    bencher.iter(|| rust_c42364b576dc0e96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C42364B576DC0E96.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c42364b576dc0e96(regime);
                    bencher.iter(|| reference_c42364b576dc0e96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_33712BEB368E1152.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_33712beb368e1152(regime);
                    bencher.iter(|| rust_33712beb368e1152(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_33712BEB368E1152.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_33712beb368e1152(regime);
                    bencher.iter(|| reference_33712beb368e1152(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_191E9E18592CC9FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_191e9e18592cc9fd(regime);
                    bencher.iter(|| rust_191e9e18592cc9fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_191E9E18592CC9FD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_191e9e18592cc9fd(regime);
                    bencher.iter(|| reference_191e9e18592cc9fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_591083D8AC66B96D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_591083d8ac66b96d(regime);
                    bencher.iter(|| native_591083d8ac66b96d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_591083D8AC66B96D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_591083d8ac66b96d(regime);
                    bencher.iter(|| rust_591083d8ac66b96d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_591083D8AC66B96D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_591083d8ac66b96d(regime);
                    bencher.iter(|| reference_591083d8ac66b96d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A3254F8ADD865543.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a3254f8add865543(regime);
                    bencher.iter(|| native_a3254f8add865543(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A3254F8ADD865543.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a3254f8add865543(regime);
                    bencher.iter(|| rust_a3254f8add865543(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A3254F8ADD865543.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a3254f8add865543(regime);
                    bencher.iter(|| reference_a3254f8add865543(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4F9C7F49588ACB91.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4f9c7f49588acb91(regime);
                    bencher.iter(|| native_4f9c7f49588acb91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4F9C7F49588ACB91.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4f9c7f49588acb91(regime);
                    bencher.iter(|| rust_4f9c7f49588acb91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4F9C7F49588ACB91.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4f9c7f49588acb91(regime);
                    bencher.iter(|| reference_4f9c7f49588acb91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_768B4AA7D5141D3C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_768b4aa7d5141d3c(regime);
                    bencher.iter(|| native_768b4aa7d5141d3c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_768B4AA7D5141D3C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_768b4aa7d5141d3c(regime);
                    bencher.iter(|| rust_768b4aa7d5141d3c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_768B4AA7D5141D3C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_768b4aa7d5141d3c(regime);
                    bencher.iter(|| reference_768b4aa7d5141d3c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_527758891B63134D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_527758891b63134d(regime);
                    bencher.iter(|| native_527758891b63134d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_527758891B63134D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_527758891b63134d(regime);
                    bencher.iter(|| rust_527758891b63134d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_527758891B63134D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_527758891b63134d(regime);
                    bencher.iter(|| reference_527758891b63134d(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_774CFE3DED87B4D9 , RUST_774CFE3DED87B4D9 , REFERENCE_774CFE3DED87B4D9 , NATIVE_926B30DE1E45EBC5 , RUST_926B30DE1E45EBC5 , REFERENCE_926B30DE1E45EBC5 , NATIVE_39C6FA160BE222DA , RUST_39C6FA160BE222DA , REFERENCE_39C6FA160BE222DA , NATIVE_D10298C6BB4F1987 , RUST_D10298C6BB4F1987 , REFERENCE_D10298C6BB4F1987 , NATIVE_45BB3EBD3039290C , RUST_45BB3EBD3039290C , REFERENCE_45BB3EBD3039290C , NATIVE_F88AD7AF1A59AF02 , RUST_F88AD7AF1A59AF02 , REFERENCE_F88AD7AF1A59AF02 , NATIVE_1F30A0BDC7C24DFC , RUST_1F30A0BDC7C24DFC , REFERENCE_1F30A0BDC7C24DFC , NATIVE_970807DC6B46C155 , RUST_970807DC6B46C155 , REFERENCE_970807DC6B46C155 , NATIVE_04ED728BC6930C27 , RUST_04ED728BC6930C27 , REFERENCE_04ED728BC6930C27 , NATIVE_84823253E97E03CD , RUST_84823253E97E03CD , REFERENCE_84823253E97E03CD , NATIVE_4C405786849C349B , RUST_4C405786849C349B , REFERENCE_4C405786849C349B , NATIVE_F75A9FC82E37BDE6 , RUST_F75A9FC82E37BDE6 , REFERENCE_F75A9FC82E37BDE6 , NATIVE_EB01B51A4B83E458 , RUST_EB01B51A4B83E458 , REFERENCE_EB01B51A4B83E458 , NATIVE_30F6E9EF1918D1FB , RUST_30F6E9EF1918D1FB , REFERENCE_30F6E9EF1918D1FB , NATIVE_67F606E18F5E1D83 , RUST_67F606E18F5E1D83 , REFERENCE_67F606E18F5E1D83 , NATIVE_586F14AF93A01BEC , RUST_586F14AF93A01BEC , REFERENCE_586F14AF93A01BEC , NATIVE_D92ED61A6075E474 , RUST_D92ED61A6075E474 , REFERENCE_D92ED61A6075E474 , NATIVE_37820459F64C29ED , RUST_37820459F64C29ED , REFERENCE_37820459F64C29ED , NATIVE_A398394959614AF5 , RUST_A398394959614AF5 , REFERENCE_A398394959614AF5 , NATIVE_F1D3A1F0E1A9DBE0 , RUST_F1D3A1F0E1A9DBE0 , REFERENCE_F1D3A1F0E1A9DBE0 , NATIVE_8163DB686FBB381B , RUST_8163DB686FBB381B , REFERENCE_8163DB686FBB381B , NATIVE_5A2D75BFD5B6756F , RUST_5A2D75BFD5B6756F , REFERENCE_5A2D75BFD5B6756F , NATIVE_BF43917ADDADF0FC , RUST_BF43917ADDADF0FC , REFERENCE_BF43917ADDADF0FC , NATIVE_0F877D9B66791C74 , RUST_0F877D9B66791C74 , REFERENCE_0F877D9B66791C74 , NATIVE_C42364B576DC0E96 , RUST_C42364B576DC0E96 , REFERENCE_C42364B576DC0E96 , RUST_33712BEB368E1152 , REFERENCE_33712BEB368E1152 , RUST_191E9E18592CC9FD , REFERENCE_191E9E18592CC9FD , NATIVE_591083D8AC66B96D , RUST_591083D8AC66B96D , REFERENCE_591083D8AC66B96D , NATIVE_A3254F8ADD865543 , RUST_A3254F8ADD865543 , REFERENCE_A3254F8ADD865543 , NATIVE_4F9C7F49588ACB91 , RUST_4F9C7F49588ACB91 , REFERENCE_4F9C7F49588ACB91 , NATIVE_768B4AA7D5141D3C , RUST_768B4AA7D5141D3C , REFERENCE_768B4AA7D5141D3C , NATIVE_527758891B63134D , RUST_527758891B63134D , REFERENCE_527758891B63134D] , } , } ,);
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
