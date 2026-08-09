//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_lookahead_001";
regexity::regex!(
    Native0,
    "^(?<title>.+?)(?:(?:_|-|\\s|\\.)+(?<absoluteepisode>\\d{3}(\\.\\d{1,2})(?!\\d+)))+(?:.+?)\\[(?<subgroup>.+?)\\].*?(?<hash>[(\\[]\\w{8}[)\\]])?$",
    dialect = DotNet
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "^(?<title>.+?)(?:[-._ ][e])(?<episode>\\d{2,3}(?!\\d+))(?:(?:\\-?[e])(?<episode>\\d{2,3}(?!\\d+)))+",
    dialect = DotNet
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "^(?<title>.+?)?[-_. ](?:e\\d{2,3}(?!\\d+))[-_. ](?<airyear>\\d{4})\\W+(?<airmonth>[0-1][0-9])\\W+(?<airday>[0-3][0-9])(?!\\W+[0-3][0-9]).+?(?:\\[[a-z]+\\])",
    dialect = DotNet
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "^(?<title>.+?)?\\W*(?<ambiguousairmonth>[0-1][0-9])[-_. ]+(?<ambiguousairday>[0-3][0-9])[-_. ]+(?<airyear>\\d{4})(?!\\d+)",
    dialect = DotNet
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "^(?<title>.+?)?\\W*(?<ambiguousairday>[0-3][0-9])[-_. ]+(?<ambiguousairmonth>[0-1][0-9])[-_. ]+(?<airyear>\\d{4})(?!\\d+)",
    dialect = DotNet
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "^(?<title>.+?)?\\W*(?<airyear>\\d{4})[-_. ]+(?<airmonth>[0-1][0-9])[-_. ]+(?<airday>[0-3][0-9])(?![-_. ]+[0-3][0-9])",
    dialect = DotNet
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "^(?<title>.+?)?\\W*(?<airyear>\\d{4})[-_. ]+(?<airmonth>[0-1][0-9])[-_. ]+(?<airday>[0-3][0-9])(?![-_. ]+[0-3][0-9])[-_. ]+Part[-_. ]?(?<part>[1-9])",
    dialect = DotNet
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "^(?<title>.+?)[-_. ](?<season>[0]?\\d?)(?:(?<episode>\\d{2}){2}(?!\\d+))[-_. ]",
    dialect = DotNet
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "^(?<title>.+?)[-_. ]+?(?:S|Season|Saison|Series|Stagione)[-_. ]?(?<season>\\d{1,2}(?![-_. ]?\\d+))(?:[-_. ]|$)+(?<extras>EXTRAS|SUBPACK)?(?!\\\\)",
    dialect = DotNet
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "^(?<title>.+?)[-_. ]+?(?:S|Season|Saison|Series|Stagione)[-_. ]?(?<season>\\d{1,2}(?=[-_. ]\\d{4}[-_. ]+))(?<extras>EXTRAS|SUBPACK)?(?!\\\\)",
    dialect = DotNet
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "^(?<title>.+?)[-_. ]+?(?:S|Season|Saison|Series|Stagione)[-_. ]?(?<season>\\d{4}(?![-_. ]?\\d+))(\\W+|_|$)(?<extras>EXTRAS|SUBPACK)?(?!\\\\)",
    dialect = DotNet
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "^(?<title>.+?)[-_. ]Episode(?:[-_. ]+(?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?(?!\\d+)))+(?:.+?)\\[(?<subgroup>.+?)\\].*?(?<hash>[(\\[]\\w{8}[)\\]])?$",
    dialect = DotNet
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "^(?<title>.+?)[_. ]-[_. ](?:Temporada)[-_. ]?(?<season>\\d{1,2}(?![_. ]?\\d+))(?:[_. ]|$)+(?<extras>EXTRAS|SUBPACK)?(?!\\\\)",
    dialect = DotNet
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "^(?<title>.+?\\d{4})(?:\\W+(?:(?:Part\\W?|e)(?<episode>\\d{1,2}(?!\\d+)))+)",
    dialect = DotNet
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "^(?<title>.+?S\\d{1,2})[-_. ]{3,}(?:EP)?(?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?(?!\\d+|[-]))",
    dialect = DotNet
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "^(?<airyear>\\d{2})(?<airmonth>[0-1][0-9])(?<airday>[0-3][0-9])(?![-_. ]+[0-3][0-9])[-_. ](?<title>.+?)[-_. ](?:Season[-_. ]?(?<season>\\d{1,2})[-_. ])?(?:ep|#)(?<episode>\\d{2,3})",
    dialect = DotNet
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Native16,
    "^(\\w[\\s\\S]*?\\w)$(?=(?:\\s+^\\w|\\z))",
    dialect = DotNet
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Native17, "^.*(?=[0-9]+).*$", dialect = DotNet);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Native18, "^.*(?=[A-Z]+).*$", dialect = DotNet);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Native19,
    "^[a-z0-9](?:[a-z0-9]|-(?=[a-z0-9])){2,62}$",
    dialect = DotNet
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Native20, "^\\*{2,}(?=[^/*])", dialect = DotNet);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Native21,
    "^\\[(?<subgroup>.+?)\\][-_. ]?(?<title>.+?)[-_. ]+\\(?(?:[-_. ]?#?(?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?(?!\\d+|-[a-z]+)))+\\)?(?:[-_. ]+(?<special>special|ova|ovd))?.*?(?<hash>[(\\[]\\w{8}[)\\]])?(?:$|\\.mkv)",
    dialect = DotNet
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Native22,
    "^\\[(?<subgroup>.+?)\\][-_. ]?(?<title>[^-]+?)[_. ]+?\\(Season[_. ](?<season>\\d+)\\)[-_. ]+?(?:[-_. ]?(?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?(?!\\d+)))+(?:[-_. ]+(?<special>special|ova|ovd))?.*?(?<hash>[(\\[]\\w{8}[)\\]])?(?:$|\\.mkv)",
    dialect = DotNet
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "^\\[(?<subgroup>[^\\]]+?)\\][-_. ]?(?<title>[^]]+?)(?:[-_. ]{3}?(?<absoluteepisode>\\d{2}(\\.\\d{1,2})?(?!-?\\d+|-[a-z]+)))+(?:[-_. ]+(?<special>special|ova|ovd))?.*?(?<hash>[(\\[]\\w{8}[)\\]])?(?:$|\\.mkv)",
    dialect = DotNet
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Native24,
    "^\\d+\\.\\d+\\.\\d+(-(?!rtm)[A-z]*\\.*\\d*)?",
    dialect = DotNet
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Native25,
    "^https://(?!.*\\.\\.)[a-zA-Z0-9][a-zA-Z0-9.-]+[a-zA-Z0-9]\\.(managedhsm.azure.net|managedhsm-preview.azure.net|vault.azure.net|vault-int.azure-int.net|vault.azure.cn|managedhsm.azure.cn|vault.usgovcloudapi.net|managedhsm.usgovcloudapi.net|vault.microsoftazure.de|managedhsm.microsoftazure.de|vault.cloudapi.eaglex.ic.gov|vault.cloudapi.microsoft.scloud|mdep.azure.net)(:443)?\\/keys/[^\\/]+(\\/[0-9a-zA-Z]+|\\/|)$",
    dialect = DotNet
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Native26, "log(?![0-9])\\s*\\(", dialect = DotNet);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Native27,
    "rss(24h)?\\.torrentleech\\.org/(?!rss)(?<secret>[0-9a-z]+)",
    dialect = DotNet
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Native28,
    "iptorrents\\.com/[/a-z0-9?&;]*?(?:[?&;](u|tp)=(?<secret>[^&=;]+?))+(?= |;|&|$)",
    dialect = DotNet
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
static ENTRIES: [support::Entry; 29usize] = [
    support::Entry {
        local: 0usize,
        index: 9403usize,
        id: "1332c22d523aeb7e",
        pattern: "^(?<title>.+?)(?:(?:_|-|\\s|\\.)+(?<absoluteepisode>\\d{3}(\\.\\d{1,2})(?!\\d+)))+(?:.+?)\\[(?<subgroup>.+?)\\].*?(?<hash>[(\\[]\\w{8}[)\\]])?$",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    ^(?<title>.+?)(?:(?:_|-|\\s|\\.)+(?<absoluteepisode>\\d{3}(\\.\\d{1,2})(?!\\d+)))+(?:.+?)\\[(?<subgroup>.+?)\\].*?(?<hash>[(\\[]\\w{8}[)\\]])?$\n                                                                      ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 9405usize,
        id: "94dab3ef93f44626",
        pattern: "^(?<title>.+?)(?:[-._ ][e])(?<episode>\\d{2,3}(?!\\d+))(?:(?:\\-?[e])(?<episode>\\d{2,3}(?!\\d+)))+",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    ^(?<title>.+?)(?:[-._ ][e])(?<episode>\\d{2,3}(?!\\d+))(?:(?:\\-?[e])(?<episode>\\d{2,3}(?!\\d+)))+\n                                                 ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 9422usize,
        id: "f8b9116c79017cdf",
        pattern: "^(?<title>.+?)?[-_. ](?:e\\d{2,3}(?!\\d+))[-_. ](?<airyear>\\d{4})\\W+(?<airmonth>[0-1][0-9])\\W+(?<airday>[0-3][0-9])(?!\\W+[0-3][0-9]).+?(?:\\[[a-z]+\\])",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    ^(?<title>.+?)?[-_. ](?:e\\d{2,3}(?!\\d+))[-_. ](?<airyear>\\d{4})\\W+(?<airmonth>[0-1][0-9])\\W+(?<airday>[0-3][0-9])(?!\\W+[0-3][0-9]).+?(?:\\[[a-z]+\\])\n                                    ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 9429usize,
        id: "497e0aae0cd6e81c",
        pattern: "^(?<title>.+?)?\\W*(?<ambiguousairmonth>[0-1][0-9])[-_. ]+(?<ambiguousairday>[0-3][0-9])[-_. ]+(?<airyear>\\d{4})(?!\\d+)",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    ^(?<title>.+?)?\\W*(?<ambiguousairmonth>[0-1][0-9])[-_. ]+(?<ambiguousairday>[0-3][0-9])[-_. ]+(?<airyear>\\d{4})(?!\\d+)\n                                                                                                                   ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 9428usize,
        id: "ff966b5ff59dbe14",
        pattern: "^(?<title>.+?)?\\W*(?<ambiguousairday>[0-3][0-9])[-_. ]+(?<ambiguousairmonth>[0-1][0-9])[-_. ]+(?<airyear>\\d{4})(?!\\d+)",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    ^(?<title>.+?)?\\W*(?<ambiguousairday>[0-3][0-9])[-_. ]+(?<ambiguousairmonth>[0-1][0-9])[-_. ]+(?<airyear>\\d{4})(?!\\d+)\n                                                                                                                   ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 9425usize,
        id: "c24566250dff55d6",
        pattern: "^(?<title>.+?)?\\W*(?<airyear>\\d{4})[-_. ]+(?<airmonth>[0-1][0-9])[-_. ]+(?<airday>[0-3][0-9])(?![-_. ]+[0-3][0-9])",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    ^(?<title>.+?)?\\W*(?<airyear>\\d{4})[-_. ]+(?<airmonth>[0-1][0-9])[-_. ]+(?<airday>[0-3][0-9])(?![-_. ]+[0-3][0-9])\n                                                                                                 ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 9426usize,
        id: "a3cfdab0d2eebd6b",
        pattern: "^(?<title>.+?)?\\W*(?<airyear>\\d{4})[-_. ]+(?<airmonth>[0-1][0-9])[-_. ]+(?<airday>[0-3][0-9])(?![-_. ]+[0-3][0-9])[-_. ]+Part[-_. ]?(?<part>[1-9])",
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
            "regex parse error:\n    ^(?<title>.+?)?\\W*(?<airyear>\\d{4})[-_. ]+(?<airmonth>[0-1][0-9])[-_. ]+(?<airday>[0-3][0-9])(?![-_. ]+[0-3][0-9])[-_. ]+Part[-_. ]?(?<part>[1-9])\n                                                                                                 ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 9432usize,
        id: "7b4afa65d13aede9",
        pattern: "^(?<title>.+?)[-_. ](?<season>[0]?\\d?)(?:(?<episode>\\d{2}){2}(?!\\d+))[-_. ]",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    ^(?<title>.+?)[-_. ](?<season>[0]?\\d?)(?:(?<episode>\\d{2}){2}(?!\\d+))[-_. ]\n                                                                 ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 9436usize,
        id: "07c02931e0173339",
        pattern: "^(?<title>.+?)[-_. ]+?(?:S|Season|Saison|Series|Stagione)[-_. ]?(?<season>\\d{1,2}(?![-_. ]?\\d+))(?:[-_. ]|$)+(?<extras>EXTRAS|SUBPACK)?(?!\\\\)",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    ^(?<title>.+?)[-_. ]+?(?:S|Season|Saison|Series|Stagione)[-_. ]?(?<season>\\d{1,2}(?![-_. ]?\\d+))(?:[-_. ]|$)+(?<extras>EXTRAS|SUBPACK)?(?!\\\\)\n                                                                                     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 9437usize,
        id: "59a0acbf6e1df3db",
        pattern: "^(?<title>.+?)[-_. ]+?(?:S|Season|Saison|Series|Stagione)[-_. ]?(?<season>\\d{1,2}(?=[-_. ]\\d{4}[-_. ]+))(?<extras>EXTRAS|SUBPACK)?(?!\\\\)",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    ^(?<title>.+?)[-_. ]+?(?:S|Season|Saison|Series|Stagione)[-_. ]?(?<season>\\d{1,2}(?=[-_. ]\\d{4}[-_. ]+))(?<extras>EXTRAS|SUBPACK)?(?!\\\\)\n                                                                                     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 9438usize,
        id: "c11d4984309cb903",
        pattern: "^(?<title>.+?)[-_. ]+?(?:S|Season|Saison|Series|Stagione)[-_. ]?(?<season>\\d{4}(?![-_. ]?\\d+))(\\W+|_|$)(?<extras>EXTRAS|SUBPACK)?(?!\\\\)",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    ^(?<title>.+?)[-_. ]+?(?:S|Season|Saison|Series|Stagione)[-_. ]?(?<season>\\d{4}(?![-_. ]?\\d+))(\\W+|_|$)(?<extras>EXTRAS|SUBPACK)?(?!\\\\)\n                                                                                   ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 9441usize,
        id: "cc20567371e1dc07",
        pattern: "^(?<title>.+?)[-_. ]Episode(?:[-_. ]+(?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?(?!\\d+)))+(?:.+?)\\[(?<subgroup>.+?)\\].*?(?<hash>[(\\[]\\w{8}[)\\]])?$",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    ^(?<title>.+?)[-_. ]Episode(?:[-_. ]+(?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?(?!\\d+)))+(?:.+?)\\[(?<subgroup>.+?)\\].*?(?<hash>[(\\[]\\w{8}[)\\]])?$\n                                                                               ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 9444usize,
        id: "ce2bb2ca1851bf83",
        pattern: "^(?<title>.+?)[_. ]-[_. ](?:Temporada)[-_. ]?(?<season>\\d{1,2}(?![_. ]?\\d+))(?:[_. ]|$)+(?<extras>EXTRAS|SUBPACK)?(?!\\\\)",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    ^(?<title>.+?)[_. ]-[_. ](?:Temporada)[-_. ]?(?<season>\\d{1,2}(?![_. ]?\\d+))(?:[_. ]|$)+(?<extras>EXTRAS|SUBPACK)?(?!\\\\)\n                                                                  ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 9446usize,
        id: "5e4788a5a46319b6",
        pattern: "^(?<title>.+?\\d{4})(?:\\W+(?:(?:Part\\W?|e)(?<episode>\\d{1,2}(?!\\d+)))+)",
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
            "regex parse error:\n    ^(?<title>.+?\\d{4})(?:\\W+(?:(?:Part\\W?|e)(?<episode>\\d{1,2}(?!\\d+)))+)\n                                                               ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 9445usize,
        id: "1f1aca1685ac30af",
        pattern: "^(?<title>.+?S\\d{1,2})[-_. ]{3,}(?:EP)?(?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?(?!\\d+|[-]))",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    ^(?<title>.+?S\\d{1,2})[-_. ]{3,}(?:EP)?(?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?(?!\\d+|[-]))\n                                                                                 ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 9338usize,
        id: "5716231f68d3d463",
        pattern: "^(?<airyear>\\d{2})(?<airmonth>[0-1][0-9])(?<airday>[0-3][0-9])(?![-_. ]+[0-3][0-9])[-_. ](?<title>.+?)[-_. ](?:Season[-_. ]?(?<season>\\d{1,2})[-_. ])?(?:ep|#)(?<episode>\\d{2,3})",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    ^(?<airyear>\\d{2})(?<airmonth>[0-1][0-9])(?<airday>[0-3][0-9])(?![-_. ]+[0-3][0-9])[-_. ](?<title>.+?)[-_. ](?:Season[-_. ]?(?<season>\\d{1,2})[-_. ])?(?:ep|#)(?<episode>\\d{2,3})\n                                                                  ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 10087usize,
        id: "7a61657de20fe603",
        pattern: "^(\\w[\\s\\S]*?\\w)$(?=(?:\\s+^\\w|\\z))",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/launcher/Plugins/Community.PowerToys.Run.Plugin.VSCodeWorkspaces/SshConfigParser/SshConfig.cs",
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
            "regex parse error:\n    ^(\\w[\\s\\S]*?\\w)$(?=(?:\\s+^\\w|\\z))\n                    ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 10378usize,
        id: "283e9b451bf464bf",
        pattern: "^.*(?=[0-9]+).*$",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/DataBoxEdge/DataBoxEdge/Common/Utils/PasswordUtility.cs",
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
            "regex parse error:\n    ^.*(?=[0-9]+).*$\n       ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 10379usize,
        id: "de1220f812471ab9",
        pattern: "^.*(?=[A-Z]+).*$",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/DataBoxEdge/DataBoxEdge/Common/Utils/PasswordUtility.cs",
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
            "regex parse error:\n    ^.*(?=[A-Z]+).*$\n       ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 11454usize,
        id: "9dd320f0a4c6129f",
        pattern: "^[a-z0-9](?:[a-z0-9]|-(?=[a-z0-9])){2,62}$",
        engine: ".NET Regex",
        url: "https://github.com/OrchardCMS/OrchardCore/blob/075db7b84a547818e5e1a1749ff0d9a8978ab1d9/src/OrchardCore/OrchardCore.FileStorage.AzureBlob/BlobContainerNameValidator.cs",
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
            "regex parse error:\n    ^[a-z0-9](?:[a-z0-9]|-(?=[a-z0-9])){2,62}$\n                          ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 11760usize,
        id: "ac0eb047551b3239",
        pattern: "^\\*{2,}(?=[^/*])",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/docfx/blob/99467658e2303a46aa238e330e8172c341d586de/src/Docfx.Glob/GlobMatcher.cs",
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
            "regex parse error:\n    ^\\*{2,}(?=[^/*])\n           ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 11887usize,
        id: "4d79357fbb65eb12",
        pattern: "^\\[(?<subgroup>.+?)\\][-_. ]?(?<title>.+?)[-_. ]+\\(?(?:[-_. ]?#?(?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?(?!\\d+|-[a-z]+)))+\\)?(?:[-_. ]+(?<special>special|ova|ovd))?.*?(?<hash>[(\\[]\\w{8}[)\\]])?(?:$|\\.mkv)",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    ^\\[(?<subgroup>.+?)\\][-_. ]?(?<title>.+?)[-_. ]+\\(?(?:[-_. ]?#?(?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?(?!\\d+|-[a-z]+)))+\\)?(?:[-_. ]+(?<special>special|ova|ovd))?.*?(?<hash>[(\\[]\\w{8}[)\\]])?(?:$|\\.mkv)\n                                                                                                         ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 22usize,
        index: 11891usize,
        id: "1689a4504fe33b51",
        pattern: "^\\[(?<subgroup>.+?)\\][-_. ]?(?<title>[^-]+?)[_. ]+?\\(Season[_. ](?<season>\\d+)\\)[-_. ]+?(?:[-_. ]?(?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?(?!\\d+)))+(?:[-_. ]+(?<special>special|ova|ovd))?.*?(?<hash>[(\\[]\\w{8}[)\\]])?(?:$|\\.mkv)",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    ^\\[(?<subgroup>.+?)\\][-_. ]?(?<title>[^-]+?)[_. ]+?\\(Season[_. ](?<season>\\d+)\\)[-_. ]+?(?:[-_. ]?(?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?(?!\\d+)))+(?:[-_. ]+(?<special>special|ova|ovd))?.*?(?<hash>[(\\[]\\w{8}[)\\]])?(?:$|\\.mkv)\n                                                                                                                                            ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 23usize,
        index: 11892usize,
        id: "9a2e51eba93cfffa",
        pattern: "^\\[(?<subgroup>[^\\]]+?)\\][-_. ]?(?<title>[^]]+?)(?:[-_. ]{3}?(?<absoluteepisode>\\d{2}(\\.\\d{1,2})?(?!-?\\d+|-[a-z]+)))+(?:[-_. ]+(?<special>special|ova|ovd))?.*?(?<hash>[(\\[]\\w{8}[)\\]])?(?:$|\\.mkv)",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    ^\\[(?<subgroup>[^\\]]+?)\\][-_. ]?(?<title>[^]]+?)(?:[-_. ]{3}?(?<absoluteepisode>\\d{2}(\\.\\d{1,2})?(?!-?\\d+|-[a-z]+)))+(?:[-_. ]+(?<special>special|ova|ovd))?.*?(?<hash>[(\\[]\\w{8}[)\\]])?(?:$|\\.mkv)\n                                                                                                     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 24usize,
        index: 11975usize,
        id: "a1d12c3cf0006a23",
        pattern: "^\\d+\\.\\d+\\.\\d+(-(?!rtm)[A-z]*\\.*\\d*)?",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/runtime/blob/cd254340926a9de135f596224d5d4daff12c2395/src/tasks/WorkloadBuildTasks/InstallWorkloadFromArtifacts.cs",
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
            "regex parse error:\n    ^\\d+\\.\\d+\\.\\d+(-(?!rtm)[A-z]*\\.*\\d*)?\n                    ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 25usize,
        index: 12600usize,
        id: "29b8eb9bcba3495f",
        pattern: "^https://(?!.*\\.\\.)[a-zA-Z0-9][a-zA-Z0-9.-]+[a-zA-Z0-9]\\.(managedhsm.azure.net|managedhsm-preview.azure.net|vault.azure.net|vault-int.azure-int.net|vault.azure.cn|managedhsm.azure.cn|vault.usgovcloudapi.net|managedhsm.usgovcloudapi.net|vault.microsoftazure.de|managedhsm.microsoftazure.de|vault.cloudapi.eaglex.ic.gov|vault.cloudapi.microsoft.scloud|mdep.azure.net)(:443)?\\/keys/[^\\/]+(\\/[0-9a-zA-Z]+|\\/|)$",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Sql/Sql/Common/TdeKeyHelper.cs",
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
            "regex parse error:\n    ^https://(?!.*\\.\\.)[a-zA-Z0-9][a-zA-Z0-9.-]+[a-zA-Z0-9]\\.(managedhsm.azure.net|managedhsm-preview.azure.net|vault.azure.net|vault-int.azure-int.net|vault.azure.cn|managedhsm.azure.cn|vault.usgovcloudapi.net|managedhsm.usgovcloudapi.net|vault.microsoftazure.de|managedhsm.microsoftazure.de|vault.cloudapi.eaglex.ic.gov|vault.cloudapi.microsoft.scloud|mdep.azure.net)(:443)?\\/keys/[^\\/]+(\\/[0-9a-zA-Z]+|\\/|)$\n             ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 26usize,
        index: 13529usize,
        id: "af5bf572a0356541",
        pattern: "log(?![0-9])\\s*\\(",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/ext/Microsoft.CmdPal.Ext.Calc/Helper/CalculateEngine.cs",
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
            "regex parse error:\n    log(?![0-9])\\s*\\(\n       ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 27usize,
        index: 13710usize,
        id: "a61a03cc505a6871",
        pattern: "rss(24h)?\\.torrentleech\\.org/(?!rss)(?<secret>[0-9a-z]+)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Utils/Logging/CleanseLogMessage.cs",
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
            "regex parse error:\n    rss(24h)?\\.torrentleech\\.org/(?!rss)(?<secret>[0-9a-z]+)\n                                 ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 28usize,
        index: 13485usize,
        id: "3f1f6fb702d3ef13",
        pattern: "iptorrents\\.com/[/a-z0-9?&;]*?(?:[?&;](u|tp)=(?<secret>[^&=;]+?))+(?= |;|&|$)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Utils/Logging/CleanseLogMessage.cs",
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
            "regex parse error:\n    iptorrents\\.com/[/a-z0-9?&;]*?(?:[?&;](u|tp)=(?<secret>[^&=;]+?))+(?= |;|&|$)\n                                                                      ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_1332c22d523aeb7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1332C22D523AEB7E,
        GROUP_NAME,
        "count_dotnet_title_s_absoluteepisode_d_1332c22d523aeb7e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1332c22d523aeb7e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1332c22d523aeb7e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1332c22d523aeb7e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1332c22d523aeb7e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1332c22d523aeb7e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1332c22d523aeb7e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1332c22d523aeb7e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1332c22d523aeb7e)]
    #[bench::space_run(args = (8usize), setup = setup_native_1332c22d523aeb7e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1332c22d523aeb7e)]
    #[bench::alternating(args = (10usize), setup = setup_native_1332c22d523aeb7e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1332c22d523aeb7e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1332c22d523aeb7e)]
    fn native_1332c22d523aeb7e(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1332c22d523aeb7e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_94dab3ef93f44626(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_94DAB3EF93F44626,
        GROUP_NAME,
        "count_dotnet_title_e_episode_d_94dab3ef93f44626"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_94dab3ef93f44626)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_94dab3ef93f44626)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_94dab3ef93f44626)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_94dab3ef93f44626)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_94dab3ef93f44626)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_94dab3ef93f44626)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_94dab3ef93f44626)]
    #[bench::zero_run(args = (7usize), setup = setup_native_94dab3ef93f44626)]
    #[bench::space_run(args = (8usize), setup = setup_native_94dab3ef93f44626)]
    #[bench::newline_run(args = (9usize), setup = setup_native_94dab3ef93f44626)]
    #[bench::alternating(args = (10usize), setup = setup_native_94dab3ef93f44626)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_94dab3ef93f44626)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_94dab3ef93f44626)]
    fn native_94dab3ef93f44626(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_94dab3ef93f44626"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f8b9116c79017cdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F8B9116C79017CDF,
        GROUP_NAME,
        "count_dotnet_title_e_d_2_f8b9116c79017cdf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f8b9116c79017cdf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f8b9116c79017cdf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f8b9116c79017cdf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f8b9116c79017cdf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f8b9116c79017cdf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f8b9116c79017cdf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f8b9116c79017cdf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f8b9116c79017cdf)]
    #[bench::space_run(args = (8usize), setup = setup_native_f8b9116c79017cdf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f8b9116c79017cdf)]
    #[bench::alternating(args = (10usize), setup = setup_native_f8b9116c79017cdf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f8b9116c79017cdf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f8b9116c79017cdf)]
    fn native_f8b9116c79017cdf(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f8b9116c79017cdf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_497e0aae0cd6e81c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_497E0AAE0CD6E81C,
        GROUP_NAME,
        "count_dotnet_title_w_ambiguousairmonth_0_497e0aae0cd6e81c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_497e0aae0cd6e81c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_497e0aae0cd6e81c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_497e0aae0cd6e81c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_497e0aae0cd6e81c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_497e0aae0cd6e81c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_497e0aae0cd6e81c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_497e0aae0cd6e81c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_497e0aae0cd6e81c)]
    #[bench::space_run(args = (8usize), setup = setup_native_497e0aae0cd6e81c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_497e0aae0cd6e81c)]
    #[bench::alternating(args = (10usize), setup = setup_native_497e0aae0cd6e81c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_497e0aae0cd6e81c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_497e0aae0cd6e81c)]
    fn native_497e0aae0cd6e81c(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_497e0aae0cd6e81c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ff966b5ff59dbe14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FF966B5FF59DBE14,
        GROUP_NAME,
        "count_dotnet_title_w_ambiguousairday_0_ff966b5ff59dbe14"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ff966b5ff59dbe14)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ff966b5ff59dbe14)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ff966b5ff59dbe14)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ff966b5ff59dbe14)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ff966b5ff59dbe14)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ff966b5ff59dbe14)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ff966b5ff59dbe14)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ff966b5ff59dbe14)]
    #[bench::space_run(args = (8usize), setup = setup_native_ff966b5ff59dbe14)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ff966b5ff59dbe14)]
    #[bench::alternating(args = (10usize), setup = setup_native_ff966b5ff59dbe14)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ff966b5ff59dbe14)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ff966b5ff59dbe14)]
    fn native_ff966b5ff59dbe14(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ff966b5ff59dbe14"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c24566250dff55d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C24566250DFF55D6,
        GROUP_NAME,
        "count_dotnet_title_w_airyear_d_c24566250dff55d6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c24566250dff55d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c24566250dff55d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c24566250dff55d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c24566250dff55d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c24566250dff55d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c24566250dff55d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c24566250dff55d6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c24566250dff55d6)]
    #[bench::space_run(args = (8usize), setup = setup_native_c24566250dff55d6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c24566250dff55d6)]
    #[bench::alternating(args = (10usize), setup = setup_native_c24566250dff55d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c24566250dff55d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c24566250dff55d6)]
    fn native_c24566250dff55d6(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c24566250dff55d6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a3cfdab0d2eebd6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A3CFDAB0D2EEBD6B,
        GROUP_NAME,
        "count_dotnet_title_w_airyear_d_a3cfdab0d2eebd6b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a3cfdab0d2eebd6b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a3cfdab0d2eebd6b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a3cfdab0d2eebd6b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a3cfdab0d2eebd6b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a3cfdab0d2eebd6b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a3cfdab0d2eebd6b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a3cfdab0d2eebd6b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a3cfdab0d2eebd6b)]
    #[bench::space_run(args = (8usize), setup = setup_native_a3cfdab0d2eebd6b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a3cfdab0d2eebd6b)]
    #[bench::alternating(args = (10usize), setup = setup_native_a3cfdab0d2eebd6b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a3cfdab0d2eebd6b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a3cfdab0d2eebd6b)]
    fn native_a3cfdab0d2eebd6b(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a3cfdab0d2eebd6b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7b4afa65d13aede9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7B4AFA65D13AEDE9,
        GROUP_NAME,
        "count_dotnet_title_season_0_d_7b4afa65d13aede9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7b4afa65d13aede9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7b4afa65d13aede9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7b4afa65d13aede9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7b4afa65d13aede9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7b4afa65d13aede9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7b4afa65d13aede9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7b4afa65d13aede9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7b4afa65d13aede9)]
    #[bench::space_run(args = (8usize), setup = setup_native_7b4afa65d13aede9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7b4afa65d13aede9)]
    #[bench::alternating(args = (10usize), setup = setup_native_7b4afa65d13aede9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7b4afa65d13aede9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7b4afa65d13aede9)]
    fn native_7b4afa65d13aede9(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7b4afa65d13aede9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_07c02931e0173339(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_07C02931E0173339,
        GROUP_NAME,
        "count_dotnet_title_s_season_saison_07c02931e0173339"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_07c02931e0173339)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_07c02931e0173339)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_07c02931e0173339)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_07c02931e0173339)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_07c02931e0173339)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_07c02931e0173339)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_07c02931e0173339)]
    #[bench::zero_run(args = (7usize), setup = setup_native_07c02931e0173339)]
    #[bench::space_run(args = (8usize), setup = setup_native_07c02931e0173339)]
    #[bench::newline_run(args = (9usize), setup = setup_native_07c02931e0173339)]
    #[bench::alternating(args = (10usize), setup = setup_native_07c02931e0173339)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_07c02931e0173339)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_07c02931e0173339)]
    fn native_07c02931e0173339(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_07c02931e0173339"
        );
        std::hint::black_box(result)
    }
    fn setup_native_59a0acbf6e1df3db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_59A0ACBF6E1DF3DB,
        GROUP_NAME,
        "count_dotnet_title_s_season_saison_59a0acbf6e1df3db"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_59a0acbf6e1df3db)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_59a0acbf6e1df3db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_59a0acbf6e1df3db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_59a0acbf6e1df3db)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_59a0acbf6e1df3db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_59a0acbf6e1df3db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_59a0acbf6e1df3db)]
    #[bench::zero_run(args = (7usize), setup = setup_native_59a0acbf6e1df3db)]
    #[bench::space_run(args = (8usize), setup = setup_native_59a0acbf6e1df3db)]
    #[bench::newline_run(args = (9usize), setup = setup_native_59a0acbf6e1df3db)]
    #[bench::alternating(args = (10usize), setup = setup_native_59a0acbf6e1df3db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_59a0acbf6e1df3db)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_59a0acbf6e1df3db)]
    fn native_59a0acbf6e1df3db(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_59a0acbf6e1df3db"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c11d4984309cb903(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C11D4984309CB903,
        GROUP_NAME,
        "count_dotnet_title_s_season_saison_c11d4984309cb903"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c11d4984309cb903)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c11d4984309cb903)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c11d4984309cb903)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c11d4984309cb903)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c11d4984309cb903)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c11d4984309cb903)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c11d4984309cb903)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c11d4984309cb903)]
    #[bench::space_run(args = (8usize), setup = setup_native_c11d4984309cb903)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c11d4984309cb903)]
    #[bench::alternating(args = (10usize), setup = setup_native_c11d4984309cb903)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c11d4984309cb903)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c11d4984309cb903)]
    fn native_c11d4984309cb903(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c11d4984309cb903"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cc20567371e1dc07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CC20567371E1DC07,
        GROUP_NAME,
        "count_dotnet_title_episode_absoluteepisod_cc20567371e1dc07"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cc20567371e1dc07)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cc20567371e1dc07)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cc20567371e1dc07)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cc20567371e1dc07)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cc20567371e1dc07)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cc20567371e1dc07)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cc20567371e1dc07)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cc20567371e1dc07)]
    #[bench::space_run(args = (8usize), setup = setup_native_cc20567371e1dc07)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cc20567371e1dc07)]
    #[bench::alternating(args = (10usize), setup = setup_native_cc20567371e1dc07)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cc20567371e1dc07)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cc20567371e1dc07)]
    fn native_cc20567371e1dc07(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cc20567371e1dc07"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ce2bb2ca1851bf83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CE2BB2CA1851BF83,
        GROUP_NAME,
        "count_dotnet_title_temporada_season_d_ce2bb2ca1851bf83"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ce2bb2ca1851bf83)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ce2bb2ca1851bf83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ce2bb2ca1851bf83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ce2bb2ca1851bf83)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ce2bb2ca1851bf83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ce2bb2ca1851bf83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ce2bb2ca1851bf83)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ce2bb2ca1851bf83)]
    #[bench::space_run(args = (8usize), setup = setup_native_ce2bb2ca1851bf83)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ce2bb2ca1851bf83)]
    #[bench::alternating(args = (10usize), setup = setup_native_ce2bb2ca1851bf83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ce2bb2ca1851bf83)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ce2bb2ca1851bf83)]
    fn native_ce2bb2ca1851bf83(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ce2bb2ca1851bf83"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5e4788a5a46319b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5E4788A5A46319B6,
        GROUP_NAME,
        "count_dotnet_title_d_4_w_5e4788a5a46319b6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5e4788a5a46319b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5e4788a5a46319b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5e4788a5a46319b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5e4788a5a46319b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5e4788a5a46319b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5e4788a5a46319b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5e4788a5a46319b6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5e4788a5a46319b6)]
    #[bench::space_run(args = (8usize), setup = setup_native_5e4788a5a46319b6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5e4788a5a46319b6)]
    #[bench::alternating(args = (10usize), setup = setup_native_5e4788a5a46319b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5e4788a5a46319b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5e4788a5a46319b6)]
    fn native_5e4788a5a46319b6(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5e4788a5a46319b6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1f1aca1685ac30af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1F1ACA1685AC30AF,
        GROUP_NAME,
        "count_dotnet_title_s_d_1_1f1aca1685ac30af"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1f1aca1685ac30af)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1f1aca1685ac30af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1f1aca1685ac30af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1f1aca1685ac30af)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1f1aca1685ac30af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1f1aca1685ac30af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1f1aca1685ac30af)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1f1aca1685ac30af)]
    #[bench::space_run(args = (8usize), setup = setup_native_1f1aca1685ac30af)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1f1aca1685ac30af)]
    #[bench::alternating(args = (10usize), setup = setup_native_1f1aca1685ac30af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1f1aca1685ac30af)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1f1aca1685ac30af)]
    fn native_1f1aca1685ac30af(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1f1aca1685ac30af"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5716231f68d3d463(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5716231F68D3D463,
        GROUP_NAME,
        "count_dotnet_airyear_d_2_airmonth_5716231f68d3d463"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5716231f68d3d463)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5716231f68d3d463)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5716231f68d3d463)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5716231f68d3d463)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5716231f68d3d463)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5716231f68d3d463)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5716231f68d3d463)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5716231f68d3d463)]
    #[bench::space_run(args = (8usize), setup = setup_native_5716231f68d3d463)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5716231f68d3d463)]
    #[bench::alternating(args = (10usize), setup = setup_native_5716231f68d3d463)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5716231f68d3d463)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5716231f68d3d463)]
    fn native_5716231f68d3d463(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5716231f68d3d463"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7a61657de20fe603(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7A61657DE20FE603,
        GROUP_NAME,
        "count_dotnet_w_s_s_w_7a61657de20fe603"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7a61657de20fe603)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7a61657de20fe603)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7a61657de20fe603)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7a61657de20fe603)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7a61657de20fe603)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7a61657de20fe603)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7a61657de20fe603)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7a61657de20fe603)]
    #[bench::space_run(args = (8usize), setup = setup_native_7a61657de20fe603)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7a61657de20fe603)]
    #[bench::alternating(args = (10usize), setup = setup_native_7a61657de20fe603)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7a61657de20fe603)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7a61657de20fe603)]
    fn native_7a61657de20fe603(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7a61657de20fe603"
        );
        std::hint::black_box(result)
    }
    fn setup_native_283e9b451bf464bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_283E9B451BF464BF,
        GROUP_NAME,
        "count_dotnet_0_9_283e9b451bf464bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_283e9b451bf464bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_283e9b451bf464bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_283e9b451bf464bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_283e9b451bf464bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_283e9b451bf464bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_283e9b451bf464bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_283e9b451bf464bf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_283e9b451bf464bf)]
    #[bench::space_run(args = (8usize), setup = setup_native_283e9b451bf464bf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_283e9b451bf464bf)]
    #[bench::alternating(args = (10usize), setup = setup_native_283e9b451bf464bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_283e9b451bf464bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_283e9b451bf464bf)]
    fn native_283e9b451bf464bf(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_283e9b451bf464bf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_de1220f812471ab9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DE1220F812471AB9,
        GROUP_NAME,
        "count_dotnet_a_z_de1220f812471ab9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_de1220f812471ab9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_de1220f812471ab9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_de1220f812471ab9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_de1220f812471ab9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_de1220f812471ab9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_de1220f812471ab9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_de1220f812471ab9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_de1220f812471ab9)]
    #[bench::space_run(args = (8usize), setup = setup_native_de1220f812471ab9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_de1220f812471ab9)]
    #[bench::alternating(args = (10usize), setup = setup_native_de1220f812471ab9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_de1220f812471ab9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_de1220f812471ab9)]
    fn native_de1220f812471ab9(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_de1220f812471ab9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9dd320f0a4c6129f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9DD320F0A4C6129F,
        GROUP_NAME,
        "count_dotnet_a_z0_9_a_9dd320f0a4c6129f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9dd320f0a4c6129f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9dd320f0a4c6129f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9dd320f0a4c6129f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9dd320f0a4c6129f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9dd320f0a4c6129f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9dd320f0a4c6129f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9dd320f0a4c6129f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9dd320f0a4c6129f)]
    #[bench::space_run(args = (8usize), setup = setup_native_9dd320f0a4c6129f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9dd320f0a4c6129f)]
    #[bench::alternating(args = (10usize), setup = setup_native_9dd320f0a4c6129f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9dd320f0a4c6129f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9dd320f0a4c6129f)]
    fn native_9dd320f0a4c6129f(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9dd320f0a4c6129f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ac0eb047551b3239(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_AC0EB047551B3239, GROUP_NAME, "count_dotnet_2_ac0eb047551b3239")]
    #[bench::empty(args = (0usize), setup = setup_native_ac0eb047551b3239)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ac0eb047551b3239)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ac0eb047551b3239)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ac0eb047551b3239)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ac0eb047551b3239)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ac0eb047551b3239)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ac0eb047551b3239)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ac0eb047551b3239)]
    #[bench::space_run(args = (8usize), setup = setup_native_ac0eb047551b3239)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ac0eb047551b3239)]
    #[bench::alternating(args = (10usize), setup = setup_native_ac0eb047551b3239)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ac0eb047551b3239)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ac0eb047551b3239)]
    fn native_ac0eb047551b3239(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ac0eb047551b3239"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4d79357fbb65eb12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4D79357FBB65EB12,
        GROUP_NAME,
        "count_dotnet_subgroup_title_absoluteepiso_4d79357fbb65eb12"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4d79357fbb65eb12)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4d79357fbb65eb12)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4d79357fbb65eb12)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4d79357fbb65eb12)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4d79357fbb65eb12)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4d79357fbb65eb12)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4d79357fbb65eb12)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4d79357fbb65eb12)]
    #[bench::space_run(args = (8usize), setup = setup_native_4d79357fbb65eb12)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4d79357fbb65eb12)]
    #[bench::alternating(args = (10usize), setup = setup_native_4d79357fbb65eb12)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4d79357fbb65eb12)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4d79357fbb65eb12)]
    fn native_4d79357fbb65eb12(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4d79357fbb65eb12"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1689a4504fe33b51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1689A4504FE33B51,
        GROUP_NAME,
        "count_dotnet_subgroup_title_season_season_1689a4504fe33b51"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1689a4504fe33b51)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1689a4504fe33b51)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1689a4504fe33b51)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1689a4504fe33b51)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1689a4504fe33b51)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1689a4504fe33b51)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1689a4504fe33b51)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1689a4504fe33b51)]
    #[bench::space_run(args = (8usize), setup = setup_native_1689a4504fe33b51)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1689a4504fe33b51)]
    #[bench::alternating(args = (10usize), setup = setup_native_1689a4504fe33b51)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1689a4504fe33b51)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1689a4504fe33b51)]
    fn native_1689a4504fe33b51(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1689a4504fe33b51"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9a2e51eba93cfffa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9A2E51EBA93CFFFA,
        GROUP_NAME,
        "count_dotnet_subgroup_title_3_absoluteepi_9a2e51eba93cfffa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9a2e51eba93cfffa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9a2e51eba93cfffa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9a2e51eba93cfffa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9a2e51eba93cfffa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9a2e51eba93cfffa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9a2e51eba93cfffa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9a2e51eba93cfffa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9a2e51eba93cfffa)]
    #[bench::space_run(args = (8usize), setup = setup_native_9a2e51eba93cfffa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9a2e51eba93cfffa)]
    #[bench::alternating(args = (10usize), setup = setup_native_9a2e51eba93cfffa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9a2e51eba93cfffa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9a2e51eba93cfffa)]
    fn native_9a2e51eba93cfffa(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9a2e51eba93cfffa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a1d12c3cf0006a23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A1D12C3CF0006A23,
        GROUP_NAME,
        "count_dotnet_d_d_d_rtm_a1d12c3cf0006a23"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a1d12c3cf0006a23)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a1d12c3cf0006a23)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a1d12c3cf0006a23)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a1d12c3cf0006a23)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a1d12c3cf0006a23)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a1d12c3cf0006a23)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a1d12c3cf0006a23)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a1d12c3cf0006a23)]
    #[bench::space_run(args = (8usize), setup = setup_native_a1d12c3cf0006a23)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a1d12c3cf0006a23)]
    #[bench::alternating(args = (10usize), setup = setup_native_a1d12c3cf0006a23)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a1d12c3cf0006a23)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a1d12c3cf0006a23)]
    fn native_a1d12c3cf0006a23(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a1d12c3cf0006a23"
        );
        std::hint::black_box(result)
    }
    fn setup_native_29b8eb9bcba3495f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_29B8EB9BCBA3495F,
        GROUP_NAME,
        "count_dotnet_https_a_za_z0_29b8eb9bcba3495f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_29b8eb9bcba3495f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_29b8eb9bcba3495f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_29b8eb9bcba3495f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_29b8eb9bcba3495f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_29b8eb9bcba3495f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_29b8eb9bcba3495f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_29b8eb9bcba3495f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_29b8eb9bcba3495f)]
    #[bench::space_run(args = (8usize), setup = setup_native_29b8eb9bcba3495f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_29b8eb9bcba3495f)]
    #[bench::alternating(args = (10usize), setup = setup_native_29b8eb9bcba3495f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_29b8eb9bcba3495f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_29b8eb9bcba3495f)]
    fn native_29b8eb9bcba3495f(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_29b8eb9bcba3495f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_af5bf572a0356541(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AF5BF572A0356541,
        GROUP_NAME,
        "count_dotnet_log_0_9_s_af5bf572a0356541"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_af5bf572a0356541)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_af5bf572a0356541)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_af5bf572a0356541)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_af5bf572a0356541)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_af5bf572a0356541)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_af5bf572a0356541)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_af5bf572a0356541)]
    #[bench::zero_run(args = (7usize), setup = setup_native_af5bf572a0356541)]
    #[bench::space_run(args = (8usize), setup = setup_native_af5bf572a0356541)]
    #[bench::newline_run(args = (9usize), setup = setup_native_af5bf572a0356541)]
    #[bench::alternating(args = (10usize), setup = setup_native_af5bf572a0356541)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_af5bf572a0356541)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_af5bf572a0356541)]
    fn native_af5bf572a0356541(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_af5bf572a0356541"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a61a03cc505a6871(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A61A03CC505A6871,
        GROUP_NAME,
        "count_dotnet_rss_24h_torrentleech_org_a61a03cc505a6871"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a61a03cc505a6871)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a61a03cc505a6871)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a61a03cc505a6871)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a61a03cc505a6871)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a61a03cc505a6871)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a61a03cc505a6871)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a61a03cc505a6871)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a61a03cc505a6871)]
    #[bench::space_run(args = (8usize), setup = setup_native_a61a03cc505a6871)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a61a03cc505a6871)]
    #[bench::alternating(args = (10usize), setup = setup_native_a61a03cc505a6871)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a61a03cc505a6871)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a61a03cc505a6871)]
    fn native_a61a03cc505a6871(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a61a03cc505a6871"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3f1f6fb702d3ef13(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3F1F6FB702D3EF13,
        GROUP_NAME,
        "count_dotnet_iptorrents_com_a_z0_3f1f6fb702d3ef13"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3f1f6fb702d3ef13)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3f1f6fb702d3ef13)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3f1f6fb702d3ef13)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3f1f6fb702d3ef13)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3f1f6fb702d3ef13)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3f1f6fb702d3ef13)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3f1f6fb702d3ef13)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3f1f6fb702d3ef13)]
    #[bench::space_run(args = (8usize), setup = setup_native_3f1f6fb702d3ef13)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3f1f6fb702d3ef13)]
    #[bench::alternating(args = (10usize), setup = setup_native_3f1f6fb702d3ef13)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3f1f6fb702d3ef13)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3f1f6fb702d3ef13)]
    fn native_3f1f6fb702d3ef13(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3f1f6fb702d3ef13"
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
                criterion::BenchmarkId::new(NATIVE_1332C22D523AEB7E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1332c22d523aeb7e(regime);
                    bencher.iter(|| native_1332c22d523aeb7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_94DAB3EF93F44626.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_94dab3ef93f44626(regime);
                    bencher.iter(|| native_94dab3ef93f44626(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F8B9116C79017CDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f8b9116c79017cdf(regime);
                    bencher.iter(|| native_f8b9116c79017cdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_497E0AAE0CD6E81C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_497e0aae0cd6e81c(regime);
                    bencher.iter(|| native_497e0aae0cd6e81c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FF966B5FF59DBE14.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ff966b5ff59dbe14(regime);
                    bencher.iter(|| native_ff966b5ff59dbe14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C24566250DFF55D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c24566250dff55d6(regime);
                    bencher.iter(|| native_c24566250dff55d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A3CFDAB0D2EEBD6B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a3cfdab0d2eebd6b(regime);
                    bencher.iter(|| native_a3cfdab0d2eebd6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7B4AFA65D13AEDE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7b4afa65d13aede9(regime);
                    bencher.iter(|| native_7b4afa65d13aede9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_07C02931E0173339.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_07c02931e0173339(regime);
                    bencher.iter(|| native_07c02931e0173339(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_59A0ACBF6E1DF3DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_59a0acbf6e1df3db(regime);
                    bencher.iter(|| native_59a0acbf6e1df3db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C11D4984309CB903.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c11d4984309cb903(regime);
                    bencher.iter(|| native_c11d4984309cb903(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CC20567371E1DC07.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cc20567371e1dc07(regime);
                    bencher.iter(|| native_cc20567371e1dc07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CE2BB2CA1851BF83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ce2bb2ca1851bf83(regime);
                    bencher.iter(|| native_ce2bb2ca1851bf83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5E4788A5A46319B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5e4788a5a46319b6(regime);
                    bencher.iter(|| native_5e4788a5a46319b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1F1ACA1685AC30AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1f1aca1685ac30af(regime);
                    bencher.iter(|| native_1f1aca1685ac30af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5716231F68D3D463.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5716231f68d3d463(regime);
                    bencher.iter(|| native_5716231f68d3d463(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7A61657DE20FE603.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7a61657de20fe603(regime);
                    bencher.iter(|| native_7a61657de20fe603(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_283E9B451BF464BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_283e9b451bf464bf(regime);
                    bencher.iter(|| native_283e9b451bf464bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DE1220F812471AB9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_de1220f812471ab9(regime);
                    bencher.iter(|| native_de1220f812471ab9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9DD320F0A4C6129F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9dd320f0a4c6129f(regime);
                    bencher.iter(|| native_9dd320f0a4c6129f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AC0EB047551B3239.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ac0eb047551b3239(regime);
                    bencher.iter(|| native_ac0eb047551b3239(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4D79357FBB65EB12.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4d79357fbb65eb12(regime);
                    bencher.iter(|| native_4d79357fbb65eb12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1689A4504FE33B51.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1689a4504fe33b51(regime);
                    bencher.iter(|| native_1689a4504fe33b51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9A2E51EBA93CFFFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9a2e51eba93cfffa(regime);
                    bencher.iter(|| native_9a2e51eba93cfffa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A1D12C3CF0006A23.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a1d12c3cf0006a23(regime);
                    bencher.iter(|| native_a1d12c3cf0006a23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_29B8EB9BCBA3495F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_29b8eb9bcba3495f(regime);
                    bencher.iter(|| native_29b8eb9bcba3495f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AF5BF572A0356541.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_af5bf572a0356541(regime);
                    bencher.iter(|| native_af5bf572a0356541(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A61A03CC505A6871.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a61a03cc505a6871(regime);
                    bencher.iter(|| native_a61a03cc505a6871(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3F1F6FB702D3EF13.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3f1f6fb702d3ef13(regime);
                    bencher.iter(|| native_3f1f6fb702d3ef13(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_1332C22D523AEB7E , NATIVE_94DAB3EF93F44626 , NATIVE_F8B9116C79017CDF , NATIVE_497E0AAE0CD6E81C , NATIVE_FF966B5FF59DBE14 , NATIVE_C24566250DFF55D6 , NATIVE_A3CFDAB0D2EEBD6B , NATIVE_7B4AFA65D13AEDE9 , NATIVE_07C02931E0173339 , NATIVE_59A0ACBF6E1DF3DB , NATIVE_C11D4984309CB903 , NATIVE_CC20567371E1DC07 , NATIVE_CE2BB2CA1851BF83 , NATIVE_5E4788A5A46319B6 , NATIVE_1F1ACA1685AC30AF , NATIVE_5716231F68D3D463 , NATIVE_7A61657DE20FE603 , NATIVE_283E9B451BF464BF , NATIVE_DE1220F812471AB9 , NATIVE_9DD320F0A4C6129F , NATIVE_AC0EB047551B3239 , NATIVE_4D79357FBB65EB12 , NATIVE_1689A4504FE33B51 , NATIVE_9A2E51EBA93CFFFA , NATIVE_A1D12C3CF0006A23 , NATIVE_29B8EB9BCBA3495F , NATIVE_AF5BF572A0356541 , NATIVE_A61A03CC505A6871 , NATIVE_3F1F6FB702D3EF13] , } , } ,);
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
