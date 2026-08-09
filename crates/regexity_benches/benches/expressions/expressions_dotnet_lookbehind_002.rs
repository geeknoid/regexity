//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_lookbehind_002";
regexity::regex!(
    Native0,
    "(?<separator>(?<=})[- ._]+?)?(?<seasonEpisode>s?{season(?:\\:0+)?}(?<episodeSeparator>[- ._]?[ex])(?<episode>{episode(?:\\:0+)?}))(?<separator>[- ._]+?(?={))?",
    dialect = DotNet
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "(?<separator>(?<=})[- ._]+?)?(?<absolute>{absolute(?:\\:0+)?})(?<separator>[- ._]+?(?={))?",
    dialect = DotNet
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "(?<tag>\\{(?<prefix>[-{ ._\\[(]*)(?:imdb(?:id)?-|edition-))?\\{(?<prefix>[-{ ._\\[(]*)(?<token>(?:[a-z0-9]+)(?:(?<separator>[- ._]+)(?:[a-z0-9]+))?)(?::(?<customFormat>[ ,a-z0-9|+-]+(?<![- ])))?(?<suffix>[-} ._)\\]]*)\\}",
    dialect = DotNet
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "(?<escaped>\\{\\{|\\}\\})|\\{(?<prefix>[- ._\\[(]*)(?<token>(?:[a-z0-9]+)(?:(?<separator>[- ._]+)(?:[a-z0-9]+))?)(?::(?<customFormat>[ ,a-z0-9+-]+(?<![- ])))?(?<suffix>[- ._)\\]]*)\\}",
    dialect = DotNet
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "(?xi)\n# ---------- boundaries ----------\n(?<!\\w)                          # not after a letter/digit/underscore\n(?<![A-Za-z0-9]-)                # avoid starting inside hyphenated tokens (GUID middles, etc.)\n\n# ---------- global do-not-match guards ----------\n(?!                              # ISO date (yyyy-mm-dd / yyyy.mm.dd / yyyy/mm/dd)\n   (?:19|20)\\d{2}[-./](?:0[1-9]|1[0-2])[-./](?:0[1-9]|[12]\\d|3[01])\\b\n)\n(?!                              # EU date (dd-mm-yyyy / dd.mm.yyyy / dd/mm/yyyy)\n   (?:0[1-9]|[12]\\d|3[01])[-./](?:0[1-9]|1[0-2])[-./](?:19|20)\\d{2}\\b\n)\n(?!                              # ISO datetime like 2025-08-24T14:32[:ss][Z|±hh:mm]\n   (?:19|20)\\d{2}-\\d{2}-\\d{2}[T\\s]\\d{2}:\\d{2}(?::\\d{2})?(?:Z|[+-]\\d{2}:\\d{2})?\\b\n)\n(?!\\b(?:\\d{1,3}\\.){3}\\d{1,3}(?::\\d{1,5})?\\b)   # IPv4 with optional :port\n(?!\\b[0-9a-f]{8}-(?:[0-9a-f]{4}-){3}[0-9a-f]{12}\\b)  # GUID, lowercase\n(?!\\b[0-9A-F]{8}-(?:[0-9A-F]{4}-){3}[0-9A-F]{12}\\b)  # GUID, uppercase\n(?!\\bv?\\d+(?:\\.\\d+){2,}\\b)       # semantic/file versions like 1.2.3 or 10.0.22631.3448\n(?!\\b(?:[0-9A-F]{2}[:-]){5}[0-9A-F]{2}\\b)       # MAC address\n\n# ---------- digit budget ----------\n(?=(?:[^\\r\\n]*\\d){7,15}[^\\r\\n]*(?:\\r\\n|$))\n(?=(?:\\D*\\d){7,15})              # 7–15 digits in total\n\n# ---------- number body ----------\n(?:\n# A with explicit country code, allow compact digits (E.164-ish) or grouped\n  (?:\\+|00)[1-9]\\d{0,2}\n  (?:\n    [\\p{Zs}.\\-\\/]*\\d{6,14}\n    |\n    [\\p{Zs}.\\-\\/]* (?:\\(\\d{1,4}\\)|\\d{1,4})\n    (?:[\\p{Zs}.\\-\\/]+(?:\\(\\d{2,4}\\)|\\d{2,4})){1,6}\n  )\n  |\n      # B no country code => require separators between blocks (avoid plain big ints)\n  (?:\\(\\d{1,4}\\)|\\d{1,4})\n  (?:[\\p{Zs}.\\-\\/]+(?:\\(\\d{2,4}\\)|\\d{2,4})){1,6}\n)\n\n# ---------- optional extension ----------\n(?:[\\p{Zs}.\\-,:;]* (?:ext\\.?|x) [\\p{Zs}]* (?<ext>\\d{1,6}))?\n\n# ---------- end boundary (allow whitespace/newlines at edges) ----------\n(?!-\\w)                          # don't end just before '-letter'/'-digit'\n(?!\\w)                           # don't be immediately followed by a word char",
    dialect = DotNet
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "(?ix)                                  # ignore case/whitespace\n      (?<![A-F0-9:])                        # left edge\n      (\n        (?:[A-F0-9]{1,4}:){7}[A-F0-9]{1,4}                | # 1:2:3:4:5:6:7:8\n        (?:[A-F0-9]{1,4}:){1,7}:                           | # 1:: 1:2:...:7::\n        (?:[A-F0-9]{1,4}:){1,6}:[A-F0-9]{1,4}             |\n        (?:[A-F0-9]{1,4}:){1,5}(?::[A-F0-9]{1,4}){1,2}    |\n        (?:[A-F0-9]{1,4}:){1,4}(?::[A-F0-9]{1,4}){1,3}    |\n        (?:[A-F0-9]{1,4}:){1,3}(?::[A-F0-9]{1,4}){1,4}    |\n        (?:[A-F0-9]{1,4}:){1,2}(?::[A-F0-9]{1,4}){1,5}    |\n        [A-F0-9]{1,4}:(?::[A-F0-9]{1,4}){1,6}             |\n        :(?::[A-F0-9]{1,4}){1,7}                          | # ::, ::1, etc.\n        (?:[A-F0-9]{1,4}:){6}\\d{1,3}(?:\\.\\d{1,3}){3}      | # IPv4 tail\n        (?:[A-F0-9]{1,4}:){1,5}:(?:\\d{1,3}\\.){3}\\d{1,3}   |\n        (?:[A-F0-9]{1,4}:){1,4}:(?:\\d{1,3}\\.){3}\\d{1,3}   |\n        (?:[A-F0-9]{1,4}:){1,3}:(?:\\d{1,3}\\.){3}\\d{1,3}   |\n        (?:[A-F0-9]{1,4}:){1,2}:(?:\\d{1,3}\\.){3}\\d{1,3}   |\n        [A-F0-9]{1,4}:(?:\\d{1,3}\\.){3}\\d{1,3}             |\n        :(?:\\d{1,3}\\.){3}\\d{1,3}\n      )\n      (?:%\\w+)?                               # optional zone id\n      (?![A-F0-9:])                           # right edge",
    dialect = DotNet
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "([\\s;]*(?![\\s;])(?<key>([^=\\s\\p{Cc}]|\\s+[^=\\s\\p{Cc}]|\\s+==|==)+)\\s*=(?!=)\\s*(?<value>(\"([^\"\0]|\"\")*\")|('([^'\0]|'')*')|((?![\"'\\s])([^;\\s\\p{Cc}]|\\s+[^;\\s\\p{Cc}])*(?<![\"'])))(\\s*)(;|[\0\\s]*$))*[\\s;]*[\0\\s]*",
    dialect = DotNet
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "([\\ud800-\\udbff](?![\\udc00-\\udfff]))|((?<![\\ud800-\\udbff])[\\udc00-\\udfff])|(�)",
    dialect = DotNet
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "/(?<=^(?:[^\"]*\"[^\"]*\")*[^\"]*)(?<!//.+)",
    dialect = DotNet
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "\\B(?<!`)`\\d+", dialect = DotNet);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "\\b((?<hcsub>(\\w+(?<!SOFT|MULTI|HORRIBLE)SUBS?))|(?<hc>(HC|SUBBED)))\\b",
    dialect = DotNet
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "\\b(?<!(Part|No\\.)[- ._])(?<!\\d[/])(?<!\\#)(?:S)?(?<season>[2-9])$",
    dialect = DotNet
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "\\b(\\w*)?(_?(?<!use|get_)token|username|passwo?rd)=(?<secret>[^&=]+?)(?= |&|$|;)",
    dialect = DotNet
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "^\"(?!\")|(?<!\")\"$|^\"\"$", dialect = DotNet);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "^\"(?=(\"{2})+)|(?<=(\"{2})+)\"$",
    dialect = DotNet
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "^((?<title>.*?)[ ._]\\/[ ._])+\\(?S(?<season>(?<!\\d+)\\d{1,2}(?!\\d+))(?:\\W|_)?E?[ ._]?(?<episode>(?<!\\d+)\\d{1,2}(?!\\d+))(?:-(?<episode>(?<!\\d+)\\d{1,2}(?!\\d+)))?(?:[ ._]of[ ._](?<episodecount>\\d{1,2}))?\\)?[ ._][\\(\\[]",
    dialect = DotNet
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Native16,
    "^((?<title>.+) - )?(?<copy>(?<!\\d+)\\d{1,3}(?!\\d+))$",
    dialect = DotNet
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Native17,
    "^(?![;\\s])[^\\p{Cc}]+(?<!\\s)$",
    dialect = DotNet
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Native18,
    "^(?!\\s)[\\w\\ \\-'._@+]+(?<!\\s)$",
    dialect = DotNet
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Native19,
    "^(?:(?:[-_\\W](?<![)!]))*(?<year>(19|20)\\d{2}(?!p|i|\\d+|\\W\\d+)))+(\\W+|_|$)(?<title>.+?)?$",
    dialect = DotNet
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Native20,
    "^(?:(?<season>(?<!\\d+)(?:\\d{1,2})(?!\\d+))(?:-(?<episode>\\d{2,3}(?!\\d+))))",
    dialect = DotNet
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Native21,
    "^(?:(?<title>.+?)(?:_|-|\\s|\\.)+)(?:S?(?<season>(?<!\\d+)\\d{1,2}(?!\\d+)))(?:(?:[-_. ]{1,3}ep){1,2}(?<episode>(?<!\\d+)\\d{5}(?!\\d+)))+",
    dialect = DotNet
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Native22,
    "^(?:(?<title>.+?)(?:_|-|\\s|\\.)+)(?:S?(?<season>(?<!\\d+)\\d{1,2}(?!\\d+)))(?:(?:\\-|[ex]|\\W[ex]|_){1,2}(?<episode>(?<!\\d+)\\d{5}(?!\\d+)))",
    dialect = DotNet
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "^(?:(?<scheme>[a-z]+):)?(?://(?<host>[-_A-Z0-9.]+|\\[[[A-F0-9:]+\\])(?::(?<port>[0-9]{1,5}))?)?(?<path>(?:(?:(?<=^)|/+)[^/?#\\r\\n]+)+/*|/+)?(?:\\?(?<query>[^#\\r\\n]*))?(?:\\#(?<fragment>.*))?$",
    dialect = DotNet
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Native24,
    "^(?:\\W*(?<season>(?<!\\d+)(?:\\d{1,2}|\\d{4})(?!\\d+))(?:x{1,2}(?<episode>\\d{1,3}(?!\\d+)))+){2,}",
    dialect = DotNet
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Native25,
    "^(?:\\W*S(?<season>(?<!\\d+)(?:\\d{1,2}|\\d{4})(?!\\d+))(?:e{1,2}(?<episode>\\d{1,3}(?!\\d+)))+){2,}",
    dialect = DotNet
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Native26,
    "^(?:\\[(?<subgroup>.+?)\\](?:_|-|\\s|\\.)?)(?<title>.+?)(?:(?:[-_\\W](?<![()\\[!]))+(?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?))+(?:_|-|\\s|\\.)+(?:S?(?<season>(?<!\\d+)\\d{1,2}(?!\\d+))(?:(?:\\-|[ex]|\\W[ex]){1,2}(?<episode>\\d{2}(?!\\d+)))+).*?(?<hash>[(\\[]\\w{8}[)\\]])?(?:$|\\.)",
    dialect = DotNet
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Native27,
    "^(?:\\[(?<subgroup>.+?)\\](?:_|-|\\s|\\.)?)(?<title>.+?)(?:[-_\\W](?<![()\\[!]))+(?:S?(?<season>(?<!\\d+)\\d{1,2}(?!\\d+))(?:(?:[ex]|\\W[ex]){1,2}(?<episode>\\d{2}(?!\\d+)))+)(?:v\\d+)?(?:[_. ](?!\\d+)).*?(?<hash>[(\\[]\\w{8}[)\\]])?$",
    dialect = DotNet
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Native28,
    "^(?:\\[(?<subgroup>.+?)\\](?:_|-|\\s|\\.)?)(?<title>.+?)(?:[-_\\W](?<![()\\[!]))+(?:S?(?<season>(?<!\\d+)\\d{1,2}(?!\\d+))(?:(?:\\-|[ex]|\\W[ex]){1,2}(?<episode>\\d{2}(?!\\d+)))+)(?:(?:_|-|\\s|\\.)+(?<absoluteepisode>(?<!\\d+)\\d{2,3}(\\.\\d{1,2})?(?!\\d+|\\-[a-z])))+.*?(?<hash>[(\\[]\\w{8}[)\\]])?$",
    dialect = DotNet
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Native29,
    "^(?:\\[(?<subgroup>.+?)\\](?:_|-|\\s|\\.)?)(?<title>.+?)[-_. ]+(?<absoluteepisode>(?<!\\d+)\\d{2,3}(\\.\\d{1,2})?(?!\\d+))(?:[-_. ](?<![()\\[!]))+(?:S(?<season>(?<!\\d+)\\d{1,2}(?!\\d+))(?:(?:[ex]|\\W[ex]){1,2}(?<episode>\\d{2}(?!\\d+))))(?:v\\d+)?(?:[_. ](?!\\d+)).*?(?<hash>[(\\[]\\w{8}[)\\]])$",
    dialect = DotNet
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Native30,
    "^(?:\\[(?<subgroup>.+?)\\](?:_|-|\\s|\\.)?)(?<title>.+?)[-_. ]+(?<absoluteepisode>(?<!\\d+)\\d{2,3}(\\.\\d{1,2})?(?!\\d+))(?:[-_. ])+\\((?:S(?<season>(?<!\\d+)\\d{1,2}(?!\\d+))(?:(?:[ex]|\\W[ex]){1,2}(?<episode>\\d{2}(?!\\d+))))(?:v\\d+)?(?:\\)(?!\\d+)).*?(?<hash>[(\\[]\\w{8}[)\\]])?$",
    dialect = DotNet
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Native31,
    "^(?:\\[(?<subgroup>.+?)\\][-_. ]?)(?<title>(?![(\\[]).+?)?(?:(?:[-_\\W](?<![)\\[!]))*(?<year>(1(8|9)|20)\\d{2}(?!p|i|x|\\d+|\\]|\\W\\d+)))+.*?(?<hash>\\[\\w{8}\\])?(?:$|\\.)",
    dialect = DotNet
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 1362usize,
        id: "b67b3d3bc23d281c",
        pattern: "(?<separator>(?<=})[- ._]+?)?(?<seasonEpisode>s?{season(?:\\:0+)?}(?<episodeSeparator>[- ._]?[ex])(?<episode>{episode(?:\\:0+)?}))(?<separator>[- ._]+?(?={))?",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Organizer/FileNameBuilder.cs",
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
            "regex parse error:\n    (?<separator>(?<=})[- ._]+?)?(?<seasonEpisode>s?{season(?:\\:0+)?}(?<episodeSeparator>[- ._]?[ex])(?<episode>{episode(?:\\:0+)?}))(?<separator>[- ._]+?(?={))?\n                 ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 1361usize,
        id: "335f52c7dc2f2cc3",
        pattern: "(?<separator>(?<=})[- ._]+?)?(?<absolute>{absolute(?:\\:0+)?})(?<separator>[- ._]+?(?={))?",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Organizer/FileNameBuilder.cs",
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
            "regex parse error:\n    (?<separator>(?<=})[- ._]+?)?(?<absolute>{absolute(?:\\:0+)?})(?<separator>[- ._]+?(?={))?\n                 ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 1365usize,
        id: "78b10bb8fd671e4f",
        pattern: "(?<tag>\\{(?<prefix>[-{ ._\\[(]*)(?:imdb(?:id)?-|edition-))?\\{(?<prefix>[-{ ._\\[(]*)(?<token>(?:[a-z0-9]+)(?:(?<separator>[- ._]+)(?:[a-z0-9]+))?)(?::(?<customFormat>[ ,a-z0-9|+-]+(?<![- ])))?(?<suffix>[-} ._)\\]]*)\\}",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Organizer/FileNameBuilder.cs",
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
            "regex parse error:\n    (?<tag>\\{(?<prefix>[-{ ._\\[(]*)(?:imdb(?:id)?-|edition-))?\\{(?<prefix>[-{ ._\\[(]*)(?<token>(?:[a-z0-9]+)(?:(?<separator>[- ._]+)(?:[a-z0-9]+))?)(?::(?<customFormat>[ ,a-z0-9|+-]+(?<![- ])))?(?<suffix>[-} ._)\\]]*)\\}\n                ^^^^^^                                             ^^^^^^\nerror: duplicate capture group name",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 1320usize,
        id: "fb711a6257ac95da",
        pattern: "(?<escaped>\\{\\{|\\}\\})|\\{(?<prefix>[- ._\\[(]*)(?<token>(?:[a-z0-9]+)(?:(?<separator>[- ._]+)(?:[a-z0-9]+))?)(?::(?<customFormat>[ ,a-z0-9+-]+(?<![- ])))?(?<suffix>[- ._)\\]]*)\\}",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Organizer/FileNameBuilder.cs",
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
            "regex parse error:\n    (?<escaped>\\{\\{|\\}\\})|\\{(?<prefix>[- ._\\[(]*)(?<token>(?:[a-z0-9]+)(?:(?<separator>[- ._]+)(?:[a-z0-9]+))?)(?::(?<customFormat>[ ,a-z0-9+-]+(?<![- ])))?(?<suffix>[- ._)\\]]*)\\}\n                                                                                                                                                ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 1781usize,
        id: "0b95048e62c25676",
        pattern: "(?xi)\n# ---------- boundaries ----------\n(?<!\\w)                          # not after a letter/digit/underscore\n(?<![A-Za-z0-9]-)                # avoid starting inside hyphenated tokens (GUID middles, etc.)\n\n# ---------- global do-not-match guards ----------\n(?!                              # ISO date (yyyy-mm-dd / yyyy.mm.dd / yyyy/mm/dd)\n   (?:19|20)\\d{2}[-./](?:0[1-9]|1[0-2])[-./](?:0[1-9]|[12]\\d|3[01])\\b\n)\n(?!                              # EU date (dd-mm-yyyy / dd.mm.yyyy / dd/mm/yyyy)\n   (?:0[1-9]|[12]\\d|3[01])[-./](?:0[1-9]|1[0-2])[-./](?:19|20)\\d{2}\\b\n)\n(?!                              # ISO datetime like 2025-08-24T14:32[:ss][Z|±hh:mm]\n   (?:19|20)\\d{2}-\\d{2}-\\d{2}[T\\s]\\d{2}:\\d{2}(?::\\d{2})?(?:Z|[+-]\\d{2}:\\d{2})?\\b\n)\n(?!\\b(?:\\d{1,3}\\.){3}\\d{1,3}(?::\\d{1,5})?\\b)   # IPv4 with optional :port\n(?!\\b[0-9a-f]{8}-(?:[0-9a-f]{4}-){3}[0-9a-f]{12}\\b)  # GUID, lowercase\n(?!\\b[0-9A-F]{8}-(?:[0-9A-F]{4}-){3}[0-9A-F]{12}\\b)  # GUID, uppercase\n(?!\\bv?\\d+(?:\\.\\d+){2,}\\b)       # semantic/file versions like 1.2.3 or 10.0.22631.3448\n(?!\\b(?:[0-9A-F]{2}[:-]){5}[0-9A-F]{2}\\b)       # MAC address\n\n# ---------- digit budget ----------\n(?=(?:[^\\r\\n]*\\d){7,15}[^\\r\\n]*(?:\\r\\n|$))\n(?=(?:\\D*\\d){7,15})              # 7–15 digits in total\n\n# ---------- number body ----------\n(?:\n# A with explicit country code, allow compact digits (E.164-ish) or grouped\n  (?:\\+|00)[1-9]\\d{0,2}\n  (?:\n    [\\p{Zs}.\\-\\/]*\\d{6,14}\n    |\n    [\\p{Zs}.\\-\\/]* (?:\\(\\d{1,4}\\)|\\d{1,4})\n    (?:[\\p{Zs}.\\-\\/]+(?:\\(\\d{2,4}\\)|\\d{2,4})){1,6}\n  )\n  |\n      # B no country code => require separators between blocks (avoid plain big ints)\n  (?:\\(\\d{1,4}\\)|\\d{1,4})\n  (?:[\\p{Zs}.\\-\\/]+(?:\\(\\d{2,4}\\)|\\d{2,4})){1,6}\n)\n\n# ---------- optional extension ----------\n(?:[\\p{Zs}.\\-,:;]* (?:ext\\.?|x) [\\p{Zs}]* (?<ext>\\d{1,6}))?\n\n# ---------- end boundary (allow whitespace/newlines at edges) ----------\n(?!-\\w)                          # don't end just before '-letter'/'-digit'\n(?!\\w)                           # don't be immediately followed by a word char",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/Microsoft.CmdPal.Common/Services/Sanitizer/PiiRuleProvider.cs",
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
            "regex parse error:\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\n 1: (?xi)\n 2: # ---------- boundaries ----------\n 3: (?<!\\w)                          # not after a letter/digit/underscore\n    ^^^^\n 4: (?<![A-Za-z0-9]-)                # avoid starting inside hyphenated tokens (GUID middles, etc.)\n 5: \n 6: # ---------- global do-not-match guards ----------\n 7: (?!                              # ISO date (yyyy-mm-dd / yyyy.mm.dd / yyyy/mm/dd)\n 8:    (?:19|20)\\d{2}[-./](?:0[1-9]|1[0-2])[-./](?:0[1-9]|[12]\\d|3[01])\\b\n 9: )\n10: (?!                              # EU date (dd-mm-yyyy / dd.mm.yyyy / dd/mm/yyyy)\n11:    (?:0[1-9]|[12]\\d|3[01])[-./](?:0[1-9]|1[0-2])[-./](?:19|20)\\d{2}\\b\n12: )\n13: (?!                              # ISO datetime like 2025-08-24T14:32[:ss][Z|±hh:mm]\n14:    (?:19|20)\\d{2}-\\d{2}-\\d{2}[T\\s]\\d{2}:\\d{2}(?::\\d{2})?(?:Z|[+-]\\d{2}:\\d{2})?\\b\n15: )\n16: (?!\\b(?:\\d{1,3}\\.){3}\\d{1,3}(?::\\d{1,5})?\\b)   # IPv4 with optional :port\n17: (?!\\b[0-9a-f]{8}-(?:[0-9a-f]{4}-){3}[0-9a-f]{12}\\b)  # GUID, lowercase\n18: (?!\\b[0-9A-F]{8}-(?:[0-9A-F]{4}-){3}[0-9A-F]{12}\\b)  # GUID, uppercase\n19: (?!\\bv?\\d+(?:\\.\\d+){2,}\\b)       # semantic/file versions like 1.2.3 or 10.0.22631.3448\n20: (?!\\b(?:[0-9A-F]{2}[:-]){5}[0-9A-F]{2}\\b)       # MAC address\n21: \n22: # ---------- digit budget ----------\n23: (?=(?:[^\\r\\n]*\\d){7,15}[^\\r\\n]*(?:\\r\\n|$))\n24: (?=(?:\\D*\\d){7,15})              # 7–15 digits in total\n25: \n26: # ---------- number body ----------\n27: (?:\n28: # A with explicit country code, allow compact digits (E.164-ish) or grouped\n29:   (?:\\+|00)[1-9]\\d{0,2}\n30:   (?:\n31:     [\\p{Zs}.\\-\\/]*\\d{6,14}\n32:     |\n33:     [\\p{Zs}.\\-\\/]* (?:\\(\\d{1,4}\\)|\\d{1,4})\n34:     (?:[\\p{Zs}.\\-\\/]+(?:\\(\\d{2,4}\\)|\\d{2,4})){1,6}\n35:   )\n36:   |\n37:       # B no country code => require separators between blocks (avoid plain big ints)\n38:   (?:\\(\\d{1,4}\\)|\\d{1,4})\n39:   (?:[\\p{Zs}.\\-\\/]+(?:\\(\\d{2,4}\\)|\\d{2,4})){1,6}\n40: )\n41: \n42: # ---------- optional extension ----------\n43: (?:[\\p{Zs}.\\-,:;]* (?:ext\\.?|x) [\\p{Zs}]* (?<ext>\\d{1,6}))?\n44: \n45: # ---------- end boundary (allow whitespace/newlines at edges) ----------\n46: (?!-\\w)                          # don't end just before '-letter'/'-digit'\n47: (?!\\w)                           # don't be immediately followed by a word char\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 1637usize,
        id: "d3fa1ced6005e64a",
        pattern: "(?ix)                                  # ignore case/whitespace\n      (?<![A-F0-9:])                        # left edge\n      (\n        (?:[A-F0-9]{1,4}:){7}[A-F0-9]{1,4}                | # 1:2:3:4:5:6:7:8\n        (?:[A-F0-9]{1,4}:){1,7}:                           | # 1:: 1:2:...:7::\n        (?:[A-F0-9]{1,4}:){1,6}:[A-F0-9]{1,4}             |\n        (?:[A-F0-9]{1,4}:){1,5}(?::[A-F0-9]{1,4}){1,2}    |\n        (?:[A-F0-9]{1,4}:){1,4}(?::[A-F0-9]{1,4}){1,3}    |\n        (?:[A-F0-9]{1,4}:){1,3}(?::[A-F0-9]{1,4}){1,4}    |\n        (?:[A-F0-9]{1,4}:){1,2}(?::[A-F0-9]{1,4}){1,5}    |\n        [A-F0-9]{1,4}:(?::[A-F0-9]{1,4}){1,6}             |\n        :(?::[A-F0-9]{1,4}){1,7}                          | # ::, ::1, etc.\n        (?:[A-F0-9]{1,4}:){6}\\d{1,3}(?:\\.\\d{1,3}){3}      | # IPv4 tail\n        (?:[A-F0-9]{1,4}:){1,5}:(?:\\d{1,3}\\.){3}\\d{1,3}   |\n        (?:[A-F0-9]{1,4}:){1,4}:(?:\\d{1,3}\\.){3}\\d{1,3}   |\n        (?:[A-F0-9]{1,4}:){1,3}:(?:\\d{1,3}\\.){3}\\d{1,3}   |\n        (?:[A-F0-9]{1,4}:){1,2}:(?:\\d{1,3}\\.){3}\\d{1,3}   |\n        [A-F0-9]{1,4}:(?:\\d{1,3}\\.){3}\\d{1,3}             |\n        :(?:\\d{1,3}\\.){3}\\d{1,3}\n      )\n      (?:%\\w+)?                               # optional zone id\n      (?![A-F0-9:])                           # right edge",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/Microsoft.CmdPal.Common/Services/Sanitizer/NetworkRuleProvider.cs",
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
            "regex parse error:\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\n 1: (?ix)                                  # ignore case/whitespace\n 2:       (?<![A-F0-9:])                        # left edge\n          ^^^^\n 3:       (\n 4:         (?:[A-F0-9]{1,4}:){7}[A-F0-9]{1,4}                | # 1:2:3:4:5:6:7:8\n 5:         (?:[A-F0-9]{1,4}:){1,7}:                           | # 1:: 1:2:...:7::\n 6:         (?:[A-F0-9]{1,4}:){1,6}:[A-F0-9]{1,4}             |\n 7:         (?:[A-F0-9]{1,4}:){1,5}(?::[A-F0-9]{1,4}){1,2}    |\n 8:         (?:[A-F0-9]{1,4}:){1,4}(?::[A-F0-9]{1,4}){1,3}    |\n 9:         (?:[A-F0-9]{1,4}:){1,3}(?::[A-F0-9]{1,4}){1,4}    |\n10:         (?:[A-F0-9]{1,4}:){1,2}(?::[A-F0-9]{1,4}){1,5}    |\n11:         [A-F0-9]{1,4}:(?::[A-F0-9]{1,4}){1,6}             |\n12:         :(?::[A-F0-9]{1,4}){1,7}                          | # ::, ::1, etc.\n13:         (?:[A-F0-9]{1,4}:){6}\\d{1,3}(?:\\.\\d{1,3}){3}      | # IPv4 tail\n14:         (?:[A-F0-9]{1,4}:){1,5}:(?:\\d{1,3}\\.){3}\\d{1,3}   |\n15:         (?:[A-F0-9]{1,4}:){1,4}:(?:\\d{1,3}\\.){3}\\d{1,3}   |\n16:         (?:[A-F0-9]{1,4}:){1,3}:(?:\\d{1,3}\\.){3}\\d{1,3}   |\n17:         (?:[A-F0-9]{1,4}:){1,2}:(?:\\d{1,3}\\.){3}\\d{1,3}   |\n18:         [A-F0-9]{1,4}:(?:\\d{1,3}\\.){3}\\d{1,3}             |\n19:         :(?:\\d{1,3}\\.){3}\\d{1,3}\n20:       )\n21:       (?:%\\w+)?                               # optional zone id\n22:       (?![A-F0-9:])                           # right edge\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 2427usize,
        id: "e323d1df5baa8276",
        pattern: "([\\s;]*(?![\\s;])(?<key>([^=\\s\\p{Cc}]|\\s+[^=\\s\\p{Cc}]|\\s+==|==)+)\\s*=(?!=)\\s*(?<value>(\"([^\"\0]|\"\")*\")|('([^'\0]|'')*')|((?![\"'\\s])([^;\\s\\p{Cc}]|\\s+[^;\\s\\p{Cc}])*(?<![\"'])))(\\s*)(;|[\0\\s]*$))*[\\s;]*[\0\\s]*",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/runtime/blob/cd254340926a9de135f596224d5d4daff12c2395/src/libraries/System.Data.OleDb/src/DbConnectionOptions.cs",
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
            "regex parse error:\n    ([\\s;]*(?![\\s;])(?<key>([^=\\s\\p{Cc}]|\\s+[^=\\s\\p{Cc}]|\\s+==|==)+)\\s*=(?!=)\\s*(?<value>(\"([^\"\0]|\"\")*\")|('([^'\0]|'')*')|((?![\"'\\s])([^;\\s\\p{Cc}]|\\s+[^;\\s\\p{Cc}])*(?<![\"'])))(\\s*)(;|[\0\\s]*$))*[\\s;]*[\0\\s]*\n           ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 2435usize,
        id: "ec948e99478d4f47",
        pattern: "([\\ud800-\\udbff](?![\\udc00-\\udfff]))|((?<![\\ud800-\\udbff])[\\udc00-\\udfff])|(�)",
        engine: ".NET Regex",
        url: "https://github.com/jellyfin/jellyfin/blob/904699ba21be3479f6133f3903f87f8adfe81c53/src/Jellyfin.Extensions/StringExtensions.cs",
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
            "regex parse error:\n    ([\\ud800-\\udbff](?![\\udc00-\\udfff]))|((?<![\\ud800-\\udbff])[\\udc00-\\udfff])|(�)\n        ^^^^\nerror: hexadecimal literal is not a Unicode scalar value",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 3568usize,
        id: "3d9333009acda39d",
        pattern: "/(?<=^(?:[^\"]*\"[^\"]*\")*[^\"]*)(?<!//.+)",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/ext/Microsoft.CmdPal.Ext.Registry/Helpers/QueryHelper.cs",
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
            "regex parse error:\n    /(?<=^(?:[^\"]*\"[^\"]*\")*[^\"]*)(?<!//.+)\n     ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 7270usize,
        id: "991a37f2a91f029b",
        pattern: "\\B(?<!`)`\\d+",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/docfx/blob/99467658e2303a46aa238e330e8172c341d586de/src/Docfx.Dotnet/ManagedReference/Visitors/SpecIdHelper.cs",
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
            "regex parse error:\n    \\B(?<!`)`\\d+\n      ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 7570usize,
        id: "0fdb4ec1b61683db",
        pattern: "\\b((?<hcsub>(\\w+(?<!SOFT|MULTI|HORRIBLE)SUBS?))|(?<hc>(HC|SUBBED)))\\b",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    \\b((?<hcsub>(\\w+(?<!SOFT|MULTI|HORRIBLE)SUBS?))|(?<hc>(HC|SUBBED)))\\b\n                    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 7615usize,
        id: "b66806ff0de9f37a",
        pattern: "\\b(?<!(Part|No\\.)[- ._])(?<!\\d[/])(?<!\\#)(?:S)?(?<season>[2-9])$",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/AnimeBytes.cs",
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
            "regex parse error:\n    \\b(?<!(Part|No\\.)[- ._])(?<!\\d[/])(?<!\\#)(?:S)?(?<season>[2-9])$\n      ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 7661usize,
        id: "5e20ca46e19ccf71",
        pattern: "\\b(\\w*)?(_?(?<!use|get_)token|username|passwo?rd)=(?<secret>[^&=]+?)(?= |&|$|;)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Utils/Logging/CleanseLogMessage.cs",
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
            "regex parse error:\n    \\b(\\w*)?(_?(?<!use|get_)token|username|passwo?rd)=(?<secret>[^&=]+?)(?= |&|$|;)\n               ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 8616usize,
        id: "7a2d19733b08832b",
        pattern: "^\"(?!\")|(?<!\")\"$|^\"\"$",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/AdvancedPaste/AdvancedPaste/Helpers/JsonHelper.cs",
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
            "regex parse error:\n    ^\"(?!\")|(?<!\")\"$|^\"\"$\n      ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 8619usize,
        id: "e297fb302fa4112f",
        pattern: "^\"(?=(\"{2})+)|(?<=(\"{2})+)\"$",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/AdvancedPaste/AdvancedPaste/Helpers/JsonHelper.cs",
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
            "regex parse error:\n    ^\"(?=(\"{2})+)|(?<=(\"{2})+)\"$\n      ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 8786usize,
        id: "25c61e227a9a9b27",
        pattern: "^((?<title>.*?)[ ._]\\/[ ._])+\\(?S(?<season>(?<!\\d+)\\d{1,2}(?!\\d+))(?:\\W|_)?E?[ ._]?(?<episode>(?<!\\d+)\\d{1,2}(?!\\d+))(?:-(?<episode>(?<!\\d+)\\d{1,2}(?!\\d+)))?(?:[ ._]of[ ._](?<episodecount>\\d{1,2}))?\\)?[ ._][\\(\\[]",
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
            "regex parse error:\n    ^((?<title>.*?)[ ._]\\/[ ._])+\\(?S(?<season>(?<!\\d+)\\d{1,2}(?!\\d+))(?:\\W|_)?E?[ ._]?(?<episode>(?<!\\d+)\\d{1,2}(?!\\d+))(?:-(?<episode>(?<!\\d+)\\d{1,2}(?!\\d+)))?(?:[ ._]of[ ._](?<episodecount>\\d{1,2}))?\\)?[ ._][\\(\\[]\n                                               ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 8787usize,
        id: "5b4e34b692d4065e",
        pattern: "^((?<title>.+) - )?(?<copy>(?<!\\d+)\\d{1,3}(?!\\d+))$",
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
            "regex parse error:\n    ^((?<title>.+) - )?(?<copy>(?<!\\d+)\\d{1,3}(?!\\d+))$\n                               ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 8996usize,
        id: "1a07de8647ef8e43",
        pattern: "^(?![;\\s])[^\\p{Cc}]+(?<!\\s)$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/runtime/blob/cd254340926a9de135f596224d5d4daff12c2395/src/libraries/System.Data.OleDb/src/DbConnectionOptions.cs",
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
            "regex parse error:\n    ^(?![;\\s])[^\\p{Cc}]+(?<!\\s)$\n     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 9003usize,
        id: "4efe019798bd83bd",
        pattern: "^(?!\\s)[\\w\\ \\-'._@+]+(?<!\\s)$",
        engine: ".NET Regex",
        url: "https://github.com/jellyfin/jellyfin/blob/904699ba21be3479f6133f3903f87f8adfe81c53/Jellyfin.Server.Implementations/Users/UserManager.cs",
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
            "regex parse error:\n    ^(?!\\s)[\\w\\ \\-'._@+]+(?<!\\s)$\n     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 9020usize,
        id: "e4d85e08706ae25e",
        pattern: "^(?:(?:[-_\\W](?<![)!]))*(?<year>(19|20)\\d{2}(?!p|i|\\d+|\\W\\d+)))+(\\W+|_|$)(?<title>.+?)?$",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    ^(?:(?:[-_\\W](?<![)!]))*(?<year>(19|20)\\d{2}(?!p|i|\\d+|\\W\\d+)))+(\\W+|_|$)(?<title>.+?)?$\n                 ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 9029usize,
        id: "142847b7fcec7146",
        pattern: "^(?:(?<season>(?<!\\d+)(?:\\d{1,2})(?!\\d+))(?:-(?<episode>\\d{2,3}(?!\\d+))))",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    ^(?:(?<season>(?<!\\d+)(?:\\d{1,2})(?!\\d+))(?:-(?<episode>\\d{2,3}(?!\\d+))))\n                  ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 9031usize,
        id: "b3820f441c00becc",
        pattern: "^(?:(?<title>.+?)(?:_|-|\\s|\\.)+)(?:S?(?<season>(?<!\\d+)\\d{1,2}(?!\\d+)))(?:(?:[-_. ]{1,3}ep){1,2}(?<episode>(?<!\\d+)\\d{5}(?!\\d+)))+",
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
            "regex parse error:\n    ^(?:(?<title>.+?)(?:_|-|\\s|\\.)+)(?:S?(?<season>(?<!\\d+)\\d{1,2}(?!\\d+)))(?:(?:[-_. ]{1,3}ep){1,2}(?<episode>(?<!\\d+)\\d{5}(?!\\d+)))+\n                                                   ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 22usize,
        index: 9032usize,
        id: "3db3b86383d8e1ab",
        pattern: "^(?:(?<title>.+?)(?:_|-|\\s|\\.)+)(?:S?(?<season>(?<!\\d+)\\d{1,2}(?!\\d+)))(?:(?:\\-|[ex]|\\W[ex]|_){1,2}(?<episode>(?<!\\d+)\\d{5}(?!\\d+)))",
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
            "regex parse error:\n    ^(?:(?<title>.+?)(?:_|-|\\s|\\.)+)(?:S?(?<season>(?<!\\d+)\\d{1,2}(?!\\d+)))(?:(?:\\-|[ex]|\\W[ex]|_){1,2}(?<episode>(?<!\\d+)\\d{5}(?!\\d+)))\n                                                   ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 23usize,
        index: 9028usize,
        id: "48b851fd71a000ca",
        pattern: "^(?:(?<scheme>[a-z]+):)?(?://(?<host>[-_A-Z0-9.]+|\\[[[A-F0-9:]+\\])(?::(?<port>[0-9]{1,5}))?)?(?<path>(?:(?:(?<=^)|/+)[^/?#\\r\\n]+)+/*|/+)?(?:\\?(?<query>[^#\\r\\n]*))?(?:\\#(?<fragment>.*))?$",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Common/Http/HttpUri.cs",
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
            "regex parse error:\n    ^(?:(?<scheme>[a-z]+):)?(?://(?<host>[-_A-Z0-9.]+|\\[[[A-F0-9:]+\\])(?::(?<port>[0-9]{1,5}))?)?(?<path>(?:(?:(?<=^)|/+)[^/?#\\r\\n]+)+/*|/+)?(?:\\?(?<query>[^#\\r\\n]*))?(?:\\#(?<fragment>.*))?$\n                                                        ^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 24usize,
        index: 9185usize,
        id: "4b63ee9cb7ebb019",
        pattern: "^(?:\\W*(?<season>(?<!\\d+)(?:\\d{1,2}|\\d{4})(?!\\d+))(?:x{1,2}(?<episode>\\d{1,3}(?!\\d+)))+){2,}",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    ^(?:\\W*(?<season>(?<!\\d+)(?:\\d{1,2}|\\d{4})(?!\\d+))(?:x{1,2}(?<episode>\\d{1,3}(?!\\d+)))+){2,}\n                     ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 25usize,
        index: 9186usize,
        id: "3fa70504b4b7aa2b",
        pattern: "^(?:\\W*S(?<season>(?<!\\d+)(?:\\d{1,2}|\\d{4})(?!\\d+))(?:e{1,2}(?<episode>\\d{1,3}(?!\\d+)))+){2,}",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    ^(?:\\W*S(?<season>(?<!\\d+)(?:\\d{1,2}|\\d{4})(?!\\d+))(?:e{1,2}(?<episode>\\d{1,3}(?!\\d+)))+){2,}\n                      ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 26usize,
        index: 9188usize,
        id: "526fc60c96ec7b2c",
        pattern: "^(?:\\[(?<subgroup>.+?)\\](?:_|-|\\s|\\.)?)(?<title>.+?)(?:(?:[-_\\W](?<![()\\[!]))+(?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?))+(?:_|-|\\s|\\.)+(?:S?(?<season>(?<!\\d+)\\d{1,2}(?!\\d+))(?:(?:\\-|[ex]|\\W[ex]){1,2}(?<episode>\\d{2}(?!\\d+)))+).*?(?<hash>[(\\[]\\w{8}[)\\]])?(?:$|\\.)",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    ^(?:\\[(?<subgroup>.+?)\\](?:_|-|\\s|\\.)?)(?<title>.+?)(?:(?:[-_\\W](?<![()\\[!]))+(?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?))+(?:_|-|\\s|\\.)+(?:S?(?<season>(?<!\\d+)\\d{1,2}(?!\\d+))(?:(?:\\-|[ex]|\\W[ex]){1,2}(?<episode>\\d{2}(?!\\d+)))+).*?(?<hash>[(\\[]\\w{8}[)\\]])?(?:$|\\.)\n                                                                    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 27usize,
        index: 9189usize,
        id: "11ca28fc9ad27409",
        pattern: "^(?:\\[(?<subgroup>.+?)\\](?:_|-|\\s|\\.)?)(?<title>.+?)(?:[-_\\W](?<![()\\[!]))+(?:S?(?<season>(?<!\\d+)\\d{1,2}(?!\\d+))(?:(?:[ex]|\\W[ex]){1,2}(?<episode>\\d{2}(?!\\d+)))+)(?:v\\d+)?(?:[_. ](?!\\d+)).*?(?<hash>[(\\[]\\w{8}[)\\]])?$",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    ^(?:\\[(?<subgroup>.+?)\\](?:_|-|\\s|\\.)?)(?<title>.+?)(?:[-_\\W](?<![()\\[!]))+(?:S?(?<season>(?<!\\d+)\\d{1,2}(?!\\d+))(?:(?:[ex]|\\W[ex]){1,2}(?<episode>\\d{2}(?!\\d+)))+)(?:v\\d+)?(?:[_. ](?!\\d+)).*?(?<hash>[(\\[]\\w{8}[)\\]])?$\n                                                                 ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 28usize,
        index: 9190usize,
        id: "a50530276404097f",
        pattern: "^(?:\\[(?<subgroup>.+?)\\](?:_|-|\\s|\\.)?)(?<title>.+?)(?:[-_\\W](?<![()\\[!]))+(?:S?(?<season>(?<!\\d+)\\d{1,2}(?!\\d+))(?:(?:\\-|[ex]|\\W[ex]){1,2}(?<episode>\\d{2}(?!\\d+)))+)(?:(?:_|-|\\s|\\.)+(?<absoluteepisode>(?<!\\d+)\\d{2,3}(\\.\\d{1,2})?(?!\\d+|\\-[a-z])))+.*?(?<hash>[(\\[]\\w{8}[)\\]])?$",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    ^(?:\\[(?<subgroup>.+?)\\](?:_|-|\\s|\\.)?)(?<title>.+?)(?:[-_\\W](?<![()\\[!]))+(?:S?(?<season>(?<!\\d+)\\d{1,2}(?!\\d+))(?:(?:\\-|[ex]|\\W[ex]){1,2}(?<episode>\\d{2}(?!\\d+)))+)(?:(?:_|-|\\s|\\.)+(?<absoluteepisode>(?<!\\d+)\\d{2,3}(\\.\\d{1,2})?(?!\\d+|\\-[a-z])))+.*?(?<hash>[(\\[]\\w{8}[)\\]])?$\n                                                                 ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 29usize,
        index: 9191usize,
        id: "7a83363416eab7cc",
        pattern: "^(?:\\[(?<subgroup>.+?)\\](?:_|-|\\s|\\.)?)(?<title>.+?)[-_. ]+(?<absoluteepisode>(?<!\\d+)\\d{2,3}(\\.\\d{1,2})?(?!\\d+))(?:[-_. ](?<![()\\[!]))+(?:S(?<season>(?<!\\d+)\\d{1,2}(?!\\d+))(?:(?:[ex]|\\W[ex]){1,2}(?<episode>\\d{2}(?!\\d+))))(?:v\\d+)?(?:[_. ](?!\\d+)).*?(?<hash>[(\\[]\\w{8}[)\\]])$",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    ^(?:\\[(?<subgroup>.+?)\\](?:_|-|\\s|\\.)?)(?<title>.+?)[-_. ]+(?<absoluteepisode>(?<!\\d+)\\d{2,3}(\\.\\d{1,2})?(?!\\d+))(?:[-_. ](?<![()\\[!]))+(?:S(?<season>(?<!\\d+)\\d{1,2}(?!\\d+))(?:(?:[ex]|\\W[ex]){1,2}(?<episode>\\d{2}(?!\\d+))))(?:v\\d+)?(?:[_. ](?!\\d+)).*?(?<hash>[(\\[]\\w{8}[)\\]])$\n                                                                                  ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 30usize,
        index: 9192usize,
        id: "7b29657b6d099a57",
        pattern: "^(?:\\[(?<subgroup>.+?)\\](?:_|-|\\s|\\.)?)(?<title>.+?)[-_. ]+(?<absoluteepisode>(?<!\\d+)\\d{2,3}(\\.\\d{1,2})?(?!\\d+))(?:[-_. ])+\\((?:S(?<season>(?<!\\d+)\\d{1,2}(?!\\d+))(?:(?:[ex]|\\W[ex]){1,2}(?<episode>\\d{2}(?!\\d+))))(?:v\\d+)?(?:\\)(?!\\d+)).*?(?<hash>[(\\[]\\w{8}[)\\]])?$",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    ^(?:\\[(?<subgroup>.+?)\\](?:_|-|\\s|\\.)?)(?<title>.+?)[-_. ]+(?<absoluteepisode>(?<!\\d+)\\d{2,3}(\\.\\d{1,2})?(?!\\d+))(?:[-_. ])+\\((?:S(?<season>(?<!\\d+)\\d{1,2}(?!\\d+))(?:(?:[ex]|\\W[ex]){1,2}(?<episode>\\d{2}(?!\\d+))))(?:v\\d+)?(?:\\)(?!\\d+)).*?(?<hash>[(\\[]\\w{8}[)\\]])?$\n                                                                                  ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 31usize,
        index: 9197usize,
        id: "365f325be5b9fdbe",
        pattern: "^(?:\\[(?<subgroup>.+?)\\][-_. ]?)(?<title>(?![(\\[]).+?)?(?:(?:[-_\\W](?<![)\\[!]))*(?<year>(1(8|9)|20)\\d{2}(?!p|i|x|\\d+|\\]|\\W\\d+)))+.*?(?<hash>\\[\\w{8}\\])?(?:$|\\.)",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    ^(?:\\[(?<subgroup>.+?)\\][-_. ]?)(?<title>(?![(\\[]).+?)?(?:(?:[-_\\W](?<![)\\[!]))*(?<year>(1(8|9)|20)\\d{2}(?!p|i|x|\\d+|\\]|\\W\\d+)))+.*?(?<hash>\\[\\w{8}\\])?(?:$|\\.)\n                                             ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_b67b3d3bc23d281c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B67B3D3BC23D281C,
        GROUP_NAME,
        "count_dotnet_separator_seasonepisode_s_se_b67b3d3bc23d281c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b67b3d3bc23d281c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b67b3d3bc23d281c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b67b3d3bc23d281c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b67b3d3bc23d281c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b67b3d3bc23d281c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b67b3d3bc23d281c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b67b3d3bc23d281c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b67b3d3bc23d281c)]
    #[bench::space_run(args = (8usize), setup = setup_native_b67b3d3bc23d281c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b67b3d3bc23d281c)]
    #[bench::alternating(args = (10usize), setup = setup_native_b67b3d3bc23d281c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b67b3d3bc23d281c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b67b3d3bc23d281c)]
    fn native_b67b3d3bc23d281c(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b67b3d3bc23d281c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_335f52c7dc2f2cc3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_335F52C7DC2F2CC3,
        GROUP_NAME,
        "count_dotnet_separator_absolute_absolute_335f52c7dc2f2cc3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_335f52c7dc2f2cc3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_335f52c7dc2f2cc3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_335f52c7dc2f2cc3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_335f52c7dc2f2cc3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_335f52c7dc2f2cc3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_335f52c7dc2f2cc3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_335f52c7dc2f2cc3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_335f52c7dc2f2cc3)]
    #[bench::space_run(args = (8usize), setup = setup_native_335f52c7dc2f2cc3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_335f52c7dc2f2cc3)]
    #[bench::alternating(args = (10usize), setup = setup_native_335f52c7dc2f2cc3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_335f52c7dc2f2cc3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_335f52c7dc2f2cc3)]
    fn native_335f52c7dc2f2cc3(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_335f52c7dc2f2cc3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_78b10bb8fd671e4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_78B10BB8FD671E4F,
        GROUP_NAME,
        "count_dotnet_tag_prefix_imdb_id_78b10bb8fd671e4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_78b10bb8fd671e4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_78b10bb8fd671e4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_78b10bb8fd671e4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_78b10bb8fd671e4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_78b10bb8fd671e4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_78b10bb8fd671e4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_78b10bb8fd671e4f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_78b10bb8fd671e4f)]
    #[bench::space_run(args = (8usize), setup = setup_native_78b10bb8fd671e4f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_78b10bb8fd671e4f)]
    #[bench::alternating(args = (10usize), setup = setup_native_78b10bb8fd671e4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_78b10bb8fd671e4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_78b10bb8fd671e4f)]
    fn native_78b10bb8fd671e4f(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_78b10bb8fd671e4f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fb711a6257ac95da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FB711A6257AC95DA,
        GROUP_NAME,
        "count_dotnet_escaped_prefix_token_a_fb711a6257ac95da"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fb711a6257ac95da)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fb711a6257ac95da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fb711a6257ac95da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fb711a6257ac95da)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fb711a6257ac95da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fb711a6257ac95da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fb711a6257ac95da)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fb711a6257ac95da)]
    #[bench::space_run(args = (8usize), setup = setup_native_fb711a6257ac95da)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fb711a6257ac95da)]
    #[bench::alternating(args = (10usize), setup = setup_native_fb711a6257ac95da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fb711a6257ac95da)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fb711a6257ac95da)]
    fn native_fb711a6257ac95da(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fb711a6257ac95da"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0b95048e62c25676(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0B95048E62C25676,
        GROUP_NAME,
        "count_dotnet_xi_boundaries_w_not_0b95048e62c25676"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0b95048e62c25676)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0b95048e62c25676)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0b95048e62c25676)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0b95048e62c25676)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0b95048e62c25676)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0b95048e62c25676)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0b95048e62c25676)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0b95048e62c25676)]
    #[bench::space_run(args = (8usize), setup = setup_native_0b95048e62c25676)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0b95048e62c25676)]
    #[bench::alternating(args = (10usize), setup = setup_native_0b95048e62c25676)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0b95048e62c25676)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0b95048e62c25676)]
    fn native_0b95048e62c25676(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0b95048e62c25676"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d3fa1ced6005e64a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D3FA1CED6005E64A,
        GROUP_NAME,
        "count_dotnet_ix_ignore_case_whitespace_d3fa1ced6005e64a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d3fa1ced6005e64a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d3fa1ced6005e64a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d3fa1ced6005e64a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d3fa1ced6005e64a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d3fa1ced6005e64a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d3fa1ced6005e64a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d3fa1ced6005e64a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d3fa1ced6005e64a)]
    #[bench::space_run(args = (8usize), setup = setup_native_d3fa1ced6005e64a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d3fa1ced6005e64a)]
    #[bench::alternating(args = (10usize), setup = setup_native_d3fa1ced6005e64a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d3fa1ced6005e64a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d3fa1ced6005e64a)]
    fn native_d3fa1ced6005e64a(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d3fa1ced6005e64a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e323d1df5baa8276(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E323D1DF5BAA8276,
        GROUP_NAME,
        "count_dotnet_s_s_key_s_e323d1df5baa8276"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e323d1df5baa8276)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e323d1df5baa8276)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e323d1df5baa8276)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e323d1df5baa8276)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e323d1df5baa8276)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e323d1df5baa8276)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e323d1df5baa8276)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e323d1df5baa8276)]
    #[bench::space_run(args = (8usize), setup = setup_native_e323d1df5baa8276)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e323d1df5baa8276)]
    #[bench::alternating(args = (10usize), setup = setup_native_e323d1df5baa8276)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e323d1df5baa8276)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e323d1df5baa8276)]
    fn native_e323d1df5baa8276(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e323d1df5baa8276"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ec948e99478d4f47(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EC948E99478D4F47,
        GROUP_NAME,
        "count_dotnet_ud800_udbff_udc00_udfff_ec948e99478d4f47"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ec948e99478d4f47)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ec948e99478d4f47)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ec948e99478d4f47)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ec948e99478d4f47)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ec948e99478d4f47)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ec948e99478d4f47)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ec948e99478d4f47)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ec948e99478d4f47)]
    #[bench::space_run(args = (8usize), setup = setup_native_ec948e99478d4f47)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ec948e99478d4f47)]
    #[bench::alternating(args = (10usize), setup = setup_native_ec948e99478d4f47)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ec948e99478d4f47)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ec948e99478d4f47)]
    fn native_ec948e99478d4f47(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ec948e99478d4f47"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3d9333009acda39d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3D9333009ACDA39D,
        GROUP_NAME,
        "count_dotnet_pattern_3d9333009acda39d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3d9333009acda39d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3d9333009acda39d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3d9333009acda39d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3d9333009acda39d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3d9333009acda39d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3d9333009acda39d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3d9333009acda39d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3d9333009acda39d)]
    #[bench::space_run(args = (8usize), setup = setup_native_3d9333009acda39d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3d9333009acda39d)]
    #[bench::alternating(args = (10usize), setup = setup_native_3d9333009acda39d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3d9333009acda39d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3d9333009acda39d)]
    fn native_3d9333009acda39d(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3d9333009acda39d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_991a37f2a91f029b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_991A37F2A91F029B,
        GROUP_NAME,
        "count_dotnet_b_d_991a37f2a91f029b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_991a37f2a91f029b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_991a37f2a91f029b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_991a37f2a91f029b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_991a37f2a91f029b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_991a37f2a91f029b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_991a37f2a91f029b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_991a37f2a91f029b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_991a37f2a91f029b)]
    #[bench::space_run(args = (8usize), setup = setup_native_991a37f2a91f029b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_991a37f2a91f029b)]
    #[bench::alternating(args = (10usize), setup = setup_native_991a37f2a91f029b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_991a37f2a91f029b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_991a37f2a91f029b)]
    fn native_991a37f2a91f029b(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_991a37f2a91f029b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0fdb4ec1b61683db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0FDB4EC1B61683DB,
        GROUP_NAME,
        "count_dotnet_b_hcsub_w_soft_0fdb4ec1b61683db"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0fdb4ec1b61683db)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0fdb4ec1b61683db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0fdb4ec1b61683db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0fdb4ec1b61683db)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0fdb4ec1b61683db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0fdb4ec1b61683db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0fdb4ec1b61683db)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0fdb4ec1b61683db)]
    #[bench::space_run(args = (8usize), setup = setup_native_0fdb4ec1b61683db)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0fdb4ec1b61683db)]
    #[bench::alternating(args = (10usize), setup = setup_native_0fdb4ec1b61683db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0fdb4ec1b61683db)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0fdb4ec1b61683db)]
    fn native_0fdb4ec1b61683db(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0fdb4ec1b61683db"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b66806ff0de9f37a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B66806FF0DE9F37A,
        GROUP_NAME,
        "count_dotnet_b_part_no_d_b66806ff0de9f37a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b66806ff0de9f37a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b66806ff0de9f37a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b66806ff0de9f37a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b66806ff0de9f37a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b66806ff0de9f37a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b66806ff0de9f37a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b66806ff0de9f37a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b66806ff0de9f37a)]
    #[bench::space_run(args = (8usize), setup = setup_native_b66806ff0de9f37a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b66806ff0de9f37a)]
    #[bench::alternating(args = (10usize), setup = setup_native_b66806ff0de9f37a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b66806ff0de9f37a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b66806ff0de9f37a)]
    fn native_b66806ff0de9f37a(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b66806ff0de9f37a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5e20ca46e19ccf71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5E20CA46E19CCF71,
        GROUP_NAME,
        "count_dotnet_b_w_use_get_5e20ca46e19ccf71"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5e20ca46e19ccf71)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5e20ca46e19ccf71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5e20ca46e19ccf71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5e20ca46e19ccf71)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5e20ca46e19ccf71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5e20ca46e19ccf71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5e20ca46e19ccf71)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5e20ca46e19ccf71)]
    #[bench::space_run(args = (8usize), setup = setup_native_5e20ca46e19ccf71)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5e20ca46e19ccf71)]
    #[bench::alternating(args = (10usize), setup = setup_native_5e20ca46e19ccf71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5e20ca46e19ccf71)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5e20ca46e19ccf71)]
    fn native_5e20ca46e19ccf71(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5e20ca46e19ccf71"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7a2d19733b08832b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7A2D19733B08832B,
        GROUP_NAME,
        "count_dotnet_pattern_7a2d19733b08832b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7a2d19733b08832b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7a2d19733b08832b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7a2d19733b08832b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7a2d19733b08832b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7a2d19733b08832b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7a2d19733b08832b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7a2d19733b08832b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7a2d19733b08832b)]
    #[bench::space_run(args = (8usize), setup = setup_native_7a2d19733b08832b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7a2d19733b08832b)]
    #[bench::alternating(args = (10usize), setup = setup_native_7a2d19733b08832b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7a2d19733b08832b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7a2d19733b08832b)]
    fn native_7a2d19733b08832b(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7a2d19733b08832b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e297fb302fa4112f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E297FB302FA4112F,
        GROUP_NAME,
        "count_dotnet_2_2_e297fb302fa4112f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e297fb302fa4112f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e297fb302fa4112f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e297fb302fa4112f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e297fb302fa4112f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e297fb302fa4112f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e297fb302fa4112f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e297fb302fa4112f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e297fb302fa4112f)]
    #[bench::space_run(args = (8usize), setup = setup_native_e297fb302fa4112f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e297fb302fa4112f)]
    #[bench::alternating(args = (10usize), setup = setup_native_e297fb302fa4112f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e297fb302fa4112f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e297fb302fa4112f)]
    fn native_e297fb302fa4112f(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e297fb302fa4112f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_25c61e227a9a9b27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_25C61E227A9A9B27,
        GROUP_NAME,
        "count_dotnet_title_s_season_d_25c61e227a9a9b27"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_25c61e227a9a9b27)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_25c61e227a9a9b27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_25c61e227a9a9b27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_25c61e227a9a9b27)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_25c61e227a9a9b27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_25c61e227a9a9b27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_25c61e227a9a9b27)]
    #[bench::zero_run(args = (7usize), setup = setup_native_25c61e227a9a9b27)]
    #[bench::space_run(args = (8usize), setup = setup_native_25c61e227a9a9b27)]
    #[bench::newline_run(args = (9usize), setup = setup_native_25c61e227a9a9b27)]
    #[bench::alternating(args = (10usize), setup = setup_native_25c61e227a9a9b27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_25c61e227a9a9b27)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_25c61e227a9a9b27)]
    fn native_25c61e227a9a9b27(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_25c61e227a9a9b27"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5b4e34b692d4065e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5B4E34B692D4065E,
        GROUP_NAME,
        "count_dotnet_title_copy_d_d_5b4e34b692d4065e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5b4e34b692d4065e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5b4e34b692d4065e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5b4e34b692d4065e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5b4e34b692d4065e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5b4e34b692d4065e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5b4e34b692d4065e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5b4e34b692d4065e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5b4e34b692d4065e)]
    #[bench::space_run(args = (8usize), setup = setup_native_5b4e34b692d4065e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5b4e34b692d4065e)]
    #[bench::alternating(args = (10usize), setup = setup_native_5b4e34b692d4065e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5b4e34b692d4065e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5b4e34b692d4065e)]
    fn native_5b4e34b692d4065e(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5b4e34b692d4065e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1a07de8647ef8e43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1A07DE8647EF8E43,
        GROUP_NAME,
        "count_dotnet_s_p_cc_s_1a07de8647ef8e43"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1a07de8647ef8e43)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1a07de8647ef8e43)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1a07de8647ef8e43)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1a07de8647ef8e43)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1a07de8647ef8e43)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1a07de8647ef8e43)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1a07de8647ef8e43)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1a07de8647ef8e43)]
    #[bench::space_run(args = (8usize), setup = setup_native_1a07de8647ef8e43)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1a07de8647ef8e43)]
    #[bench::alternating(args = (10usize), setup = setup_native_1a07de8647ef8e43)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1a07de8647ef8e43)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1a07de8647ef8e43)]
    fn native_1a07de8647ef8e43(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1a07de8647ef8e43"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4efe019798bd83bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4EFE019798BD83BD,
        GROUP_NAME,
        "count_dotnet_s_w_s_4efe019798bd83bd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4efe019798bd83bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4efe019798bd83bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4efe019798bd83bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4efe019798bd83bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4efe019798bd83bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4efe019798bd83bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4efe019798bd83bd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4efe019798bd83bd)]
    #[bench::space_run(args = (8usize), setup = setup_native_4efe019798bd83bd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4efe019798bd83bd)]
    #[bench::alternating(args = (10usize), setup = setup_native_4efe019798bd83bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4efe019798bd83bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4efe019798bd83bd)]
    fn native_4efe019798bd83bd(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4efe019798bd83bd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e4d85e08706ae25e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E4D85E08706AE25E,
        GROUP_NAME,
        "count_dotnet_w_year_19_20_e4d85e08706ae25e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e4d85e08706ae25e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e4d85e08706ae25e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e4d85e08706ae25e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e4d85e08706ae25e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e4d85e08706ae25e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e4d85e08706ae25e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e4d85e08706ae25e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e4d85e08706ae25e)]
    #[bench::space_run(args = (8usize), setup = setup_native_e4d85e08706ae25e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e4d85e08706ae25e)]
    #[bench::alternating(args = (10usize), setup = setup_native_e4d85e08706ae25e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e4d85e08706ae25e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e4d85e08706ae25e)]
    fn native_e4d85e08706ae25e(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e4d85e08706ae25e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_142847b7fcec7146(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_142847B7FCEC7146,
        GROUP_NAME,
        "count_dotnet_season_d_d_1_142847b7fcec7146"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_142847b7fcec7146)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_142847b7fcec7146)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_142847b7fcec7146)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_142847b7fcec7146)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_142847b7fcec7146)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_142847b7fcec7146)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_142847b7fcec7146)]
    #[bench::zero_run(args = (7usize), setup = setup_native_142847b7fcec7146)]
    #[bench::space_run(args = (8usize), setup = setup_native_142847b7fcec7146)]
    #[bench::newline_run(args = (9usize), setup = setup_native_142847b7fcec7146)]
    #[bench::alternating(args = (10usize), setup = setup_native_142847b7fcec7146)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_142847b7fcec7146)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_142847b7fcec7146)]
    fn native_142847b7fcec7146(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_142847b7fcec7146"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b3820f441c00becc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B3820F441C00BECC,
        GROUP_NAME,
        "count_dotnet_title_s_s_season_b3820f441c00becc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b3820f441c00becc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b3820f441c00becc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b3820f441c00becc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b3820f441c00becc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b3820f441c00becc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b3820f441c00becc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b3820f441c00becc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b3820f441c00becc)]
    #[bench::space_run(args = (8usize), setup = setup_native_b3820f441c00becc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b3820f441c00becc)]
    #[bench::alternating(args = (10usize), setup = setup_native_b3820f441c00becc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b3820f441c00becc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b3820f441c00becc)]
    fn native_b3820f441c00becc(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b3820f441c00becc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3db3b86383d8e1ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3DB3B86383D8E1AB,
        GROUP_NAME,
        "count_dotnet_title_s_s_season_3db3b86383d8e1ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3db3b86383d8e1ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3db3b86383d8e1ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3db3b86383d8e1ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3db3b86383d8e1ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3db3b86383d8e1ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3db3b86383d8e1ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3db3b86383d8e1ab)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3db3b86383d8e1ab)]
    #[bench::space_run(args = (8usize), setup = setup_native_3db3b86383d8e1ab)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3db3b86383d8e1ab)]
    #[bench::alternating(args = (10usize), setup = setup_native_3db3b86383d8e1ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3db3b86383d8e1ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3db3b86383d8e1ab)]
    fn native_3db3b86383d8e1ab(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3db3b86383d8e1ab"
        );
        std::hint::black_box(result)
    }
    fn setup_native_48b851fd71a000ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_48B851FD71A000CA,
        GROUP_NAME,
        "count_dotnet_scheme_a_z_host_48b851fd71a000ca"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_48b851fd71a000ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_48b851fd71a000ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_48b851fd71a000ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_48b851fd71a000ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_48b851fd71a000ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_48b851fd71a000ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_48b851fd71a000ca)]
    #[bench::zero_run(args = (7usize), setup = setup_native_48b851fd71a000ca)]
    #[bench::space_run(args = (8usize), setup = setup_native_48b851fd71a000ca)]
    #[bench::newline_run(args = (9usize), setup = setup_native_48b851fd71a000ca)]
    #[bench::alternating(args = (10usize), setup = setup_native_48b851fd71a000ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_48b851fd71a000ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_48b851fd71a000ca)]
    fn native_48b851fd71a000ca(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_48b851fd71a000ca"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4b63ee9cb7ebb019(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4B63EE9CB7EBB019,
        GROUP_NAME,
        "count_dotnet_w_season_d_d_4b63ee9cb7ebb019"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4b63ee9cb7ebb019)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4b63ee9cb7ebb019)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4b63ee9cb7ebb019)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4b63ee9cb7ebb019)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4b63ee9cb7ebb019)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4b63ee9cb7ebb019)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4b63ee9cb7ebb019)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4b63ee9cb7ebb019)]
    #[bench::space_run(args = (8usize), setup = setup_native_4b63ee9cb7ebb019)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4b63ee9cb7ebb019)]
    #[bench::alternating(args = (10usize), setup = setup_native_4b63ee9cb7ebb019)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4b63ee9cb7ebb019)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4b63ee9cb7ebb019)]
    fn native_4b63ee9cb7ebb019(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4b63ee9cb7ebb019"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3fa70504b4b7aa2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3FA70504B4B7AA2B,
        GROUP_NAME,
        "count_dotnet_w_s_season_d_3fa70504b4b7aa2b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3fa70504b4b7aa2b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3fa70504b4b7aa2b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3fa70504b4b7aa2b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3fa70504b4b7aa2b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3fa70504b4b7aa2b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3fa70504b4b7aa2b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3fa70504b4b7aa2b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3fa70504b4b7aa2b)]
    #[bench::space_run(args = (8usize), setup = setup_native_3fa70504b4b7aa2b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3fa70504b4b7aa2b)]
    #[bench::alternating(args = (10usize), setup = setup_native_3fa70504b4b7aa2b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3fa70504b4b7aa2b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3fa70504b4b7aa2b)]
    fn native_3fa70504b4b7aa2b(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3fa70504b4b7aa2b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_526fc60c96ec7b2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_526FC60C96EC7B2C,
        GROUP_NAME,
        "count_dotnet_subgroup_s_title_w_526fc60c96ec7b2c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_526fc60c96ec7b2c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_526fc60c96ec7b2c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_526fc60c96ec7b2c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_526fc60c96ec7b2c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_526fc60c96ec7b2c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_526fc60c96ec7b2c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_526fc60c96ec7b2c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_526fc60c96ec7b2c)]
    #[bench::space_run(args = (8usize), setup = setup_native_526fc60c96ec7b2c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_526fc60c96ec7b2c)]
    #[bench::alternating(args = (10usize), setup = setup_native_526fc60c96ec7b2c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_526fc60c96ec7b2c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_526fc60c96ec7b2c)]
    fn native_526fc60c96ec7b2c(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_526fc60c96ec7b2c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_11ca28fc9ad27409(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_11CA28FC9AD27409,
        GROUP_NAME,
        "count_dotnet_subgroup_s_title_w_11ca28fc9ad27409"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_11ca28fc9ad27409)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_11ca28fc9ad27409)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_11ca28fc9ad27409)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_11ca28fc9ad27409)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_11ca28fc9ad27409)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_11ca28fc9ad27409)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_11ca28fc9ad27409)]
    #[bench::zero_run(args = (7usize), setup = setup_native_11ca28fc9ad27409)]
    #[bench::space_run(args = (8usize), setup = setup_native_11ca28fc9ad27409)]
    #[bench::newline_run(args = (9usize), setup = setup_native_11ca28fc9ad27409)]
    #[bench::alternating(args = (10usize), setup = setup_native_11ca28fc9ad27409)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_11ca28fc9ad27409)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_11ca28fc9ad27409)]
    fn native_11ca28fc9ad27409(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_11ca28fc9ad27409"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a50530276404097f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A50530276404097F,
        GROUP_NAME,
        "count_dotnet_subgroup_s_title_w_a50530276404097f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a50530276404097f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a50530276404097f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a50530276404097f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a50530276404097f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a50530276404097f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a50530276404097f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a50530276404097f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a50530276404097f)]
    #[bench::space_run(args = (8usize), setup = setup_native_a50530276404097f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a50530276404097f)]
    #[bench::alternating(args = (10usize), setup = setup_native_a50530276404097f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a50530276404097f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a50530276404097f)]
    fn native_a50530276404097f(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a50530276404097f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7a83363416eab7cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7A83363416EAB7CC,
        GROUP_NAME,
        "count_dotnet_subgroup_s_title_absoluteepi_7a83363416eab7cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7a83363416eab7cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7a83363416eab7cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7a83363416eab7cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7a83363416eab7cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7a83363416eab7cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7a83363416eab7cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7a83363416eab7cc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7a83363416eab7cc)]
    #[bench::space_run(args = (8usize), setup = setup_native_7a83363416eab7cc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7a83363416eab7cc)]
    #[bench::alternating(args = (10usize), setup = setup_native_7a83363416eab7cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7a83363416eab7cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7a83363416eab7cc)]
    fn native_7a83363416eab7cc(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7a83363416eab7cc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7b29657b6d099a57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7B29657B6D099A57,
        GROUP_NAME,
        "count_dotnet_subgroup_s_title_absoluteepi_7b29657b6d099a57"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7b29657b6d099a57)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7b29657b6d099a57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7b29657b6d099a57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7b29657b6d099a57)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7b29657b6d099a57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7b29657b6d099a57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7b29657b6d099a57)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7b29657b6d099a57)]
    #[bench::space_run(args = (8usize), setup = setup_native_7b29657b6d099a57)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7b29657b6d099a57)]
    #[bench::alternating(args = (10usize), setup = setup_native_7b29657b6d099a57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7b29657b6d099a57)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7b29657b6d099a57)]
    fn native_7b29657b6d099a57(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7b29657b6d099a57"
        );
        std::hint::black_box(result)
    }
    fn setup_native_365f325be5b9fdbe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_365F325BE5B9FDBE,
        GROUP_NAME,
        "count_dotnet_subgroup_title_w_year_365f325be5b9fdbe"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_365f325be5b9fdbe)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_365f325be5b9fdbe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_365f325be5b9fdbe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_365f325be5b9fdbe)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_365f325be5b9fdbe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_365f325be5b9fdbe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_365f325be5b9fdbe)]
    #[bench::zero_run(args = (7usize), setup = setup_native_365f325be5b9fdbe)]
    #[bench::space_run(args = (8usize), setup = setup_native_365f325be5b9fdbe)]
    #[bench::newline_run(args = (9usize), setup = setup_native_365f325be5b9fdbe)]
    #[bench::alternating(args = (10usize), setup = setup_native_365f325be5b9fdbe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_365f325be5b9fdbe)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_365f325be5b9fdbe)]
    fn native_365f325be5b9fdbe(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_365f325be5b9fdbe"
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
                criterion::BenchmarkId::new(NATIVE_B67B3D3BC23D281C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b67b3d3bc23d281c(regime);
                    bencher.iter(|| native_b67b3d3bc23d281c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_335F52C7DC2F2CC3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_335f52c7dc2f2cc3(regime);
                    bencher.iter(|| native_335f52c7dc2f2cc3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_78B10BB8FD671E4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_78b10bb8fd671e4f(regime);
                    bencher.iter(|| native_78b10bb8fd671e4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FB711A6257AC95DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fb711a6257ac95da(regime);
                    bencher.iter(|| native_fb711a6257ac95da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0B95048E62C25676.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0b95048e62c25676(regime);
                    bencher.iter(|| native_0b95048e62c25676(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D3FA1CED6005E64A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d3fa1ced6005e64a(regime);
                    bencher.iter(|| native_d3fa1ced6005e64a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E323D1DF5BAA8276.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e323d1df5baa8276(regime);
                    bencher.iter(|| native_e323d1df5baa8276(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EC948E99478D4F47.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ec948e99478d4f47(regime);
                    bencher.iter(|| native_ec948e99478d4f47(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3D9333009ACDA39D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3d9333009acda39d(regime);
                    bencher.iter(|| native_3d9333009acda39d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_991A37F2A91F029B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_991a37f2a91f029b(regime);
                    bencher.iter(|| native_991a37f2a91f029b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0FDB4EC1B61683DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0fdb4ec1b61683db(regime);
                    bencher.iter(|| native_0fdb4ec1b61683db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B66806FF0DE9F37A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b66806ff0de9f37a(regime);
                    bencher.iter(|| native_b66806ff0de9f37a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5E20CA46E19CCF71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5e20ca46e19ccf71(regime);
                    bencher.iter(|| native_5e20ca46e19ccf71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7A2D19733B08832B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7a2d19733b08832b(regime);
                    bencher.iter(|| native_7a2d19733b08832b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E297FB302FA4112F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e297fb302fa4112f(regime);
                    bencher.iter(|| native_e297fb302fa4112f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_25C61E227A9A9B27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_25c61e227a9a9b27(regime);
                    bencher.iter(|| native_25c61e227a9a9b27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5B4E34B692D4065E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5b4e34b692d4065e(regime);
                    bencher.iter(|| native_5b4e34b692d4065e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1A07DE8647EF8E43.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1a07de8647ef8e43(regime);
                    bencher.iter(|| native_1a07de8647ef8e43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4EFE019798BD83BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4efe019798bd83bd(regime);
                    bencher.iter(|| native_4efe019798bd83bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E4D85E08706AE25E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e4d85e08706ae25e(regime);
                    bencher.iter(|| native_e4d85e08706ae25e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_142847B7FCEC7146.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_142847b7fcec7146(regime);
                    bencher.iter(|| native_142847b7fcec7146(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B3820F441C00BECC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b3820f441c00becc(regime);
                    bencher.iter(|| native_b3820f441c00becc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3DB3B86383D8E1AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3db3b86383d8e1ab(regime);
                    bencher.iter(|| native_3db3b86383d8e1ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_48B851FD71A000CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_48b851fd71a000ca(regime);
                    bencher.iter(|| native_48b851fd71a000ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4B63EE9CB7EBB019.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4b63ee9cb7ebb019(regime);
                    bencher.iter(|| native_4b63ee9cb7ebb019(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3FA70504B4B7AA2B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3fa70504b4b7aa2b(regime);
                    bencher.iter(|| native_3fa70504b4b7aa2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_526FC60C96EC7B2C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_526fc60c96ec7b2c(regime);
                    bencher.iter(|| native_526fc60c96ec7b2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_11CA28FC9AD27409.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_11ca28fc9ad27409(regime);
                    bencher.iter(|| native_11ca28fc9ad27409(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A50530276404097F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a50530276404097f(regime);
                    bencher.iter(|| native_a50530276404097f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7A83363416EAB7CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7a83363416eab7cc(regime);
                    bencher.iter(|| native_7a83363416eab7cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7B29657B6D099A57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7b29657b6d099a57(regime);
                    bencher.iter(|| native_7b29657b6d099a57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_365F325BE5B9FDBE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_365f325be5b9fdbe(regime);
                    bencher.iter(|| native_365f325be5b9fdbe(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_B67B3D3BC23D281C , NATIVE_335F52C7DC2F2CC3 , NATIVE_78B10BB8FD671E4F , NATIVE_FB711A6257AC95DA , NATIVE_0B95048E62C25676 , NATIVE_D3FA1CED6005E64A , NATIVE_E323D1DF5BAA8276 , NATIVE_EC948E99478D4F47 , NATIVE_3D9333009ACDA39D , NATIVE_991A37F2A91F029B , NATIVE_0FDB4EC1B61683DB , NATIVE_B66806FF0DE9F37A , NATIVE_5E20CA46E19CCF71 , NATIVE_7A2D19733B08832B , NATIVE_E297FB302FA4112F , NATIVE_25C61E227A9A9B27 , NATIVE_5B4E34B692D4065E , NATIVE_1A07DE8647EF8E43 , NATIVE_4EFE019798BD83BD , NATIVE_E4D85E08706AE25E , NATIVE_142847B7FCEC7146 , NATIVE_B3820F441C00BECC , NATIVE_3DB3B86383D8E1AB , NATIVE_48B851FD71A000CA , NATIVE_4B63EE9CB7EBB019 , NATIVE_3FA70504B4B7AA2B , NATIVE_526FC60C96EC7B2C , NATIVE_11CA28FC9AD27409 , NATIVE_A50530276404097F , NATIVE_7A83363416EAB7CC , NATIVE_7B29657B6D099A57 , NATIVE_365F325BE5B9FDBE] , } , } ,);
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
