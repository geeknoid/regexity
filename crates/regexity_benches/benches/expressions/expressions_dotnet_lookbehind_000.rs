//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_lookbehind_000";
regexity::regex!(Native0, "(((?<=\\.)|^)(?=\\d)|\\W)", dialect = DotNet);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "((?:\\b|_)(?<!^|[^a-zA-Z0-9_']\\w[^a-zA-Z0-9_'])([aà](?!$|[^a-zA-Z0-9_']\\w[^a-zA-Z0-9_'])|an|the|and|or|of)(?!$)(?:\\b|_))|\\W|_",
    dialect = DotNet
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "((?<=\\d{4}).*German.*([DM]L)?)(?=.*\\b(AVC|HEVC|VC[_. -]?1|MVC|MPEG[_. -]?2))(?=.*Blu-?ray)",
    dialect = DotNet
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "(?:(?i)(?<!SUB[\\W|_|^]))(?:(?<english>\\bEN\\b)|\n                                                                                                          (?<lithuanian>\\bLT\\b)|\n                                                                                                          (?<czech>\\bCZ\\b)|\n                                                                                                          (?<polish>\\bPL\\b)|\n                                                                                                          (?<bulgarian>\\bBG\\b)|\n                                                                                                          (?<slovak>\\bSK\\b)|\n                                                                                                          (?<german>\\bDE\\b)|\n                                                                                                          (?<spanish>\\b(?<!DTS[._ -])ES\\b))(?:(?i)(?![\\W|_|^]SUB))",
    dialect = DotNet
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "(?:.*(?:\\\"|^))(?<title>.*?)(?:[-_\\W](?<![()\\[]))+(?:\\W?Season\\W?)(?<season>(?<!\\d+)\\d{1,2}(?!\\d+))(?:\\W|_)+(?:Episode\\W)(?:[-_. ]?(?<episode>(?<!\\d+)\\d{1,2}(?!\\d+)))+",
    dialect = DotNet
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "(?:.*(?:\\\"|^))(?<title>.*?)(?:\\W?|_)S(?<season>(?<!\\d+)\\d{1,2}(?!\\d+))(?:\\W|_)?Ep?[ ._]?(?<episode>(?<!\\d+)\\d{1,2}(?!\\d+))",
    dialect = DotNet
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "(?:.*(?:\\\"|^))(?<title>.*?)(?:\\W?|_)S(?<season>(?<!\\d+)\\d{3}(?!\\d+))(?:\\W|_)?E(?<episode>(?<!\\d+)\\d{1,2}(?!\\d+))",
    dialect = DotNet
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "(?:.*(?:^))(?<title>.*?)[-._ ]+\\(S(?<season>(?<!\\d+)\\d{2}(?!\\d+))(?:[E-]{1,2}(?<episode>(?<!\\d+)\\d{1,2}(?!\\d+)))+([._ ]+of[._ ]+[\\dx]+)?\\)",
    dialect = DotNet
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "(?:.*(?:^))(?<title>.*?)[-._ ]+\\(S(?<season>(?<!\\d+)\\d{1}(?!\\d+))(?:[E-]{1,2}(?<episode>(?<!\\d+)\\d{1,2}(?!\\d+)))+([._ ]+of[._ ]+[\\dx]+)?\\)",
    dialect = DotNet
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "(?:.*(?:^))(?<title>.*?)[-._ ]+\\[S(?<season>(?<!\\d+)\\d{2}(?!\\d+))(?:[E-]{1,2}(?<episode>(?<!\\d+)\\d{2}(?!\\d+)))+\\]",
    dialect = DotNet
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "(?:.*(?:^))(?<title>.*?)S(?<season>(?<!\\d+)\\d{2}(?!\\d+))(?:E(?<episode>(?<!\\d+)\\d{2}(?!\\d+)))+",
    dialect = DotNet
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "(?<![\\uD800-\\uDBFF])[\\uDC00-\\uDFFF]|[\\uD800-\\uDBFF](?![\\uDC00-\\uDFFF])|[\\x00-\\x08\\x0B\\x0C\\x0E-\\x1F\\x7F-\\x9F\\uFEFF\\uFFFE\\uFFFF]",
    dialect = DotNet
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "(?<![\\w/\\[(`])@(?<user>[A-Za-z0-9](?:[A-Za-z0-9-]{0,38}))\\b",
    dialect = DotNet
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "(?<![^\\\\]\\\\),", dialect = DotNet);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "(?<!\\(|(\\d|\\.)+)(\\d|\\.)+(?!\\)|(\\d|\\.)+)",
    dialect = DotNet
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Native15, "(?<!\\[)#(\\d+)(?!\\])", dialect = DotNet);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Native16,
    "(?<!\\\\)(DOW|DIM|WOM|WOY|EAB|WFT|UXT|UMS|OAD|EXC|EXF)",
    dialect = DotNet
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Native17, "(?<!\\\\)DIM", dialect = DotNet);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Native18, "(?<!\\\\)DOW", dialect = DotNet);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Native19, "(?<!\\\\)EAB", dialect = DotNet);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Native20, "(?<!\\\\)EXF", dialect = DotNet);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Native21, "(?<!\\\\)EXC", dialect = DotNet);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Native22, "(?<!\\\\)WFT", dialect = DotNet);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Native23, "(?<!\\\\)WOM", dialect = DotNet);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Native24, "(?<!\\\\)WOY", dialect = DotNet);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Native25, "(?<!\\\\)UXT", dialect = DotNet);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Native26, "(?<!\\\\)UMS", dialect = DotNet);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Native27, "(?<!\\\\)OAD", dialect = DotNet);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Native28, "(?<!\\d)\\.(?!\\d)", dialect = DotNet);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Native29,
    "(?<!^)(?<identifier>[ _.-]*(?:cd|dvd|p(?:(?:ar)?t)?|dis[ck])[ _.-]*[a-d]+)",
    dialect = DotNet
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Native30,
    "(?<!^)(?<identifier>[ _.-]*(?:cd|dvd|p(?:(?:ar)?t)?|dis[ck])[ _.-]*[0-9]+)",
    dialect = DotNet
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Native31, "(?<!^)(?=[A-Z])|\\.", dialect = DotNet);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 535usize,
        id: "53ae51d39e00fb02",
        pattern: "(((?<=\\.)|^)(?=\\d)|\\W)",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/sdk/blob/dc0c776d17d3d00a98381d32c2ed3b7f8c749823/src/TemplateEngine/Microsoft.TemplateEngine.Orchestrator.RunnableProjects/ValueForms/DefaultSafeNameValueFormFactory.cs",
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
            "regex parse error:\n    (((?<=\\.)|^)(?=\\d)|\\W)\n      ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 561usize,
        id: "fdda08d0c9f6b869",
        pattern: "((?:\\b|_)(?<!^|[^a-zA-Z0-9_']\\w[^a-zA-Z0-9_'])([aà](?!$|[^a-zA-Z0-9_']\\w[^a-zA-Z0-9_'])|an|the|and|or|of)(?!$)(?:\\b|_))|\\W|_",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    ((?:\\b|_)(?<!^|[^a-zA-Z0-9_']\\w[^a-zA-Z0-9_'])([aà](?!$|[^a-zA-Z0-9_']\\w[^a-zA-Z0-9_'])|an|the|and|or|of)(?!$)(?:\\b|_))|\\W|_\n             ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 575usize,
        id: "e693e289ba94b7d3",
        pattern: "((?<=\\d{4}).*German.*([DM]L)?)(?=.*\\b(AVC|HEVC|VC[_. -]?1|MVC|MPEG[_. -]?2))(?=.*Blu-?ray)",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Parser/QualityParser.cs",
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
            "regex parse error:\n    ((?<=\\d{4}).*German.*([DM]L)?)(?=.*\\b(AVC|HEVC|VC[_. -]?1|MVC|MPEG[_. -]?2))(?=.*Blu-?ray)\n     ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 861usize,
        id: "fa44b33d271c513b",
        pattern: "(?:(?i)(?<!SUB[\\W|_|^]))(?:(?<english>\\bEN\\b)|\n                                                                                                          (?<lithuanian>\\bLT\\b)|\n                                                                                                          (?<czech>\\bCZ\\b)|\n                                                                                                          (?<polish>\\bPL\\b)|\n                                                                                                          (?<bulgarian>\\bBG\\b)|\n                                                                                                          (?<slovak>\\bSK\\b)|\n                                                                                                          (?<german>\\bDE\\b)|\n                                                                                                          (?<spanish>\\b(?<!DTS[._ -])ES\\b))(?:(?i)(?![\\W|_|^]SUB))",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Parser/LanguageParser.cs",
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
            "regex parse error:\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\n1: (?:(?i)(?<!SUB[\\W|_|^]))(?:(?<english>\\bEN\\b)|\n          ^^^^\n2:                                                                                                           (?<lithuanian>\\bLT\\b)|\n3:                                                                                                           (?<czech>\\bCZ\\b)|\n4:                                                                                                           (?<polish>\\bPL\\b)|\n5:                                                                                                           (?<bulgarian>\\bBG\\b)|\n6:                                                                                                           (?<slovak>\\bSK\\b)|\n7:                                                                                                           (?<german>\\bDE\\b)|\n8:                                                                                                           (?<spanish>\\b(?<!DTS[._ -])ES\\b))(?:(?i)(?![\\W|_|^]SUB))\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 871usize,
        id: "d6f042eec7dfa40f",
        pattern: "(?:.*(?:\\\"|^))(?<title>.*?)(?:[-_\\W](?<![()\\[]))+(?:\\W?Season\\W?)(?<season>(?<!\\d+)\\d{1,2}(?!\\d+))(?:\\W|_)+(?:Episode\\W)(?:[-_. ]?(?<episode>(?<!\\d+)\\d{1,2}(?!\\d+)))+",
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
            "regex parse error:\n    (?:.*(?:\\\"|^))(?<title>.*?)(?:[-_\\W](?<![()\\[]))+(?:\\W?Season\\W?)(?<season>(?<!\\d+)\\d{1,2}(?!\\d+))(?:\\W|_)+(?:Episode\\W)(?:[-_. ]?(?<episode>(?<!\\d+)\\d{1,2}(?!\\d+)))+\n                                        ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 872usize,
        id: "fcea9da9d940eda7",
        pattern: "(?:.*(?:\\\"|^))(?<title>.*?)(?:\\W?|_)S(?<season>(?<!\\d+)\\d{1,2}(?!\\d+))(?:\\W|_)?Ep?[ ._]?(?<episode>(?<!\\d+)\\d{1,2}(?!\\d+))",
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
            "regex parse error:\n    (?:.*(?:\\\"|^))(?<title>.*?)(?:\\W?|_)S(?<season>(?<!\\d+)\\d{1,2}(?!\\d+))(?:\\W|_)?Ep?[ ._]?(?<episode>(?<!\\d+)\\d{1,2}(?!\\d+))\n                                                   ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 873usize,
        id: "922667d5d222b42a",
        pattern: "(?:.*(?:\\\"|^))(?<title>.*?)(?:\\W?|_)S(?<season>(?<!\\d+)\\d{3}(?!\\d+))(?:\\W|_)?E(?<episode>(?<!\\d+)\\d{1,2}(?!\\d+))",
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
            "regex parse error:\n    (?:.*(?:\\\"|^))(?<title>.*?)(?:\\W?|_)S(?<season>(?<!\\d+)\\d{3}(?!\\d+))(?:\\W|_)?E(?<episode>(?<!\\d+)\\d{1,2}(?!\\d+))\n                                                   ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 876usize,
        id: "2ca29f34419fc82a",
        pattern: "(?:.*(?:^))(?<title>.*?)[-._ ]+\\(S(?<season>(?<!\\d+)\\d{2}(?!\\d+))(?:[E-]{1,2}(?<episode>(?<!\\d+)\\d{1,2}(?!\\d+)))+([._ ]+of[._ ]+[\\dx]+)?\\)",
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
            "regex parse error:\n    (?:.*(?:^))(?<title>.*?)[-._ ]+\\(S(?<season>(?<!\\d+)\\d{2}(?!\\d+))(?:[E-]{1,2}(?<episode>(?<!\\d+)\\d{1,2}(?!\\d+)))+([._ ]+of[._ ]+[\\dx]+)?\\)\n                                                ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 875usize,
        id: "5435ef48dee689ff",
        pattern: "(?:.*(?:^))(?<title>.*?)[-._ ]+\\(S(?<season>(?<!\\d+)\\d{1}(?!\\d+))(?:[E-]{1,2}(?<episode>(?<!\\d+)\\d{1,2}(?!\\d+)))+([._ ]+of[._ ]+[\\dx]+)?\\)",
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
            "regex parse error:\n    (?:.*(?:^))(?<title>.*?)[-._ ]+\\(S(?<season>(?<!\\d+)\\d{1}(?!\\d+))(?:[E-]{1,2}(?<episode>(?<!\\d+)\\d{1,2}(?!\\d+)))+([._ ]+of[._ ]+[\\dx]+)?\\)\n                                                ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 877usize,
        id: "2fcc8090cc6f73e2",
        pattern: "(?:.*(?:^))(?<title>.*?)[-._ ]+\\[S(?<season>(?<!\\d+)\\d{2}(?!\\d+))(?:[E-]{1,2}(?<episode>(?<!\\d+)\\d{2}(?!\\d+)))+\\]",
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
            "regex parse error:\n    (?:.*(?:^))(?<title>.*?)[-._ ]+\\[S(?<season>(?<!\\d+)\\d{2}(?!\\d+))(?:[E-]{1,2}(?<episode>(?<!\\d+)\\d{2}(?!\\d+)))+\\]\n                                                ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 874usize,
        id: "58a4f4c67a051135",
        pattern: "(?:.*(?:^))(?<title>.*?)S(?<season>(?<!\\d+)\\d{2}(?!\\d+))(?:E(?<episode>(?<!\\d+)\\d{2}(?!\\d+)))+",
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
            "regex parse error:\n    (?:.*(?:^))(?<title>.*?)S(?<season>(?<!\\d+)\\d{2}(?!\\d+))(?:E(?<episode>(?<!\\d+)\\d{2}(?!\\d+)))+\n                                       ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 1152usize,
        id: "673c48b4f0f5e9b8",
        pattern: "(?<![\\uD800-\\uDBFF])[\\uDC00-\\uDFFF]|[\\uD800-\\uDBFF](?![\\uDC00-\\uDFFF])|[\\x00-\\x08\\x0B\\x0C\\x0E-\\x1F\\x7F-\\x9F\\uFEFF\\uFFFE\\uFFFF]",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Utils/ParseUtil.cs",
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
            "regex parse error:\n    (?<![\\uD800-\\uDBFF])[\\uDC00-\\uDFFF]|[\\uD800-\\uDBFF](?![\\uDC00-\\uDFFF])|[\\x00-\\x08\\x0B\\x0C\\x0E-\\x1F\\x7F-\\x9F\\uFEFF\\uFFFE\\uFFFF]\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 1154usize,
        id: "65f982613a3f573e",
        pattern: "(?<![\\w/\\[(`])@(?<user>[A-Za-z0-9](?:[A-Za-z0-9-]{0,38}))\\b",
        engine: ".NET Regex",
        url: "https://github.com/MudBlazor/MudBlazor/blob/e311c3edf9110b2c5391c1b68f25af1952b5b119/src/MudBlazor.Docs/Utilities/MarkdownToHtml.cs",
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
            "regex parse error:\n    (?<![\\w/\\[(`])@(?<user>[A-Za-z0-9](?:[A-Za-z0-9-]{0,38}))\\b\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 1160usize,
        id: "bbcefa713d0e3854",
        pattern: "(?<![^\\\\]\\\\),",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/aspnetcore/blob/d013315aeca63d9ade8a0e70f7d28b64582b6346/src/Security/Authentication/Negotiate/src/Internal/LdapAdapter.cs",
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
            "regex parse error:\n    (?<![^\\\\]\\\\),\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 1162usize,
        id: "8dc24464230ad6ca",
        pattern: "(?<!\\(|(\\d|\\.)+)(\\d|\\.)+(?!\\)|(\\d|\\.)+)",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Download/Clients/Transmission/Transmission.cs",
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
            "regex parse error:\n    (?<!\\(|(\\d|\\.)+)(\\d|\\.)+(?!\\)|(\\d|\\.)+)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 1172usize,
        id: "eaccf6bddeeadd78",
        pattern: "(?<!\\[)#(\\d+)(?!\\])",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/settings-ui/Settings.UI/SettingsXAML/OOBE/Views/ScoobeReleaseNotesPage.xaml.cs",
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
            "regex parse error:\n    (?<!\\[)#(\\d+)(?!\\])\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 1181usize,
        id: "588d9a03f67e982d",
        pattern: "(?<!\\\\)(DOW|DIM|WOM|WOY|EAB|WFT|UXT|UMS|OAD|EXC|EXF)",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/ext/Microsoft.CmdPal.Ext.TimeDate/Helpers/TimeAndDateHelper.cs",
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
            "regex parse error:\n    (?<!\\\\)(DOW|DIM|WOM|WOY|EAB|WFT|UXT|UMS|OAD|EXC|EXF)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 1187usize,
        id: "3266eaca2ebac42c",
        pattern: "(?<!\\\\)DIM",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/ext/Microsoft.CmdPal.Ext.TimeDate/Helpers/TimeAndDateHelper.cs",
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
            "regex parse error:\n    (?<!\\\\)DIM\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 1188usize,
        id: "326dc4ca2ec0a248",
        pattern: "(?<!\\\\)DOW",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/ext/Microsoft.CmdPal.Ext.TimeDate/Helpers/TimeAndDateHelper.cs",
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
            "regex parse error:\n    (?<!\\\\)DOW\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 1189usize,
        id: "3971d0ca32428d32",
        pattern: "(?<!\\\\)EAB",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/ext/Microsoft.CmdPal.Ext.TimeDate/Helpers/TimeAndDateHelper.cs",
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
            "regex parse error:\n    (?<!\\\\)EAB\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 1191usize,
        id: "3990deca325d558b",
        pattern: "(?<!\\\\)EXF",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/ext/Microsoft.CmdPal.Ext.TimeDate/Helpers/TimeAndDateHelper.cs",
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
            "regex parse error:\n    (?<!\\\\)EXF\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 1190usize,
        id: "3990e1ca325d5aa4",
        pattern: "(?<!\\\\)EXC",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/ext/Microsoft.CmdPal.Ext.TimeDate/Helpers/TimeAndDateHelper.cs",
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
            "regex parse error:\n    (?<!\\\\)EXC\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 22usize,
        index: 1195usize,
        id: "9d763ec9d9e453f5",
        pattern: "(?<!\\\\)WFT",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/ext/Microsoft.CmdPal.Ext.TimeDate/Helpers/TimeAndDateHelper.cs",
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
            "regex parse error:\n    (?<!\\\\)WFT\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 23usize,
        index: 1196usize,
        id: "9d8df1c9d9f862ff",
        pattern: "(?<!\\\\)WOM",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/ext/Microsoft.CmdPal.Ext.TimeDate/Helpers/TimeAndDateHelper.cs",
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
            "regex parse error:\n    (?<!\\\\)WOM\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 24usize,
        index: 1197usize,
        id: "9d8dfdc9d9f87763",
        pattern: "(?<!\\\\)WOY",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/ext/Microsoft.CmdPal.Ext.TimeDate/Helpers/TimeAndDateHelper.cs",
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
            "regex parse error:\n    (?<!\\\\)WOY\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 25usize,
        index: 1194usize,
        id: "b03f60c9e4f28271",
        pattern: "(?<!\\\\)UXT",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/ext/Microsoft.CmdPal.Ext.TimeDate/Helpers/TimeAndDateHelper.cs",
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
            "regex parse error:\n    (?<!\\\\)UXT\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 26usize,
        index: 1193usize,
        id: "b06449c9e5117799",
        pattern: "(?<!\\\\)UMS",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/ext/Microsoft.CmdPal.Ext.TimeDate/Helpers/TimeAndDateHelper.cs",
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
            "regex parse error:\n    (?<!\\\\)UMS\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 27usize,
        index: 1192usize,
        id: "e2d384ca0133776a",
        pattern: "(?<!\\\\)OAD",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/ext/Microsoft.CmdPal.Ext.TimeDate/Helpers/TimeAndDateHelper.cs",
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
            "regex parse error:\n    (?<!\\\\)OAD\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 28usize,
        index: 1205usize,
        id: "0861e17eb790a5e3",
        pattern: "(?<!\\d)\\.(?!\\d)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Abstract/PublicBrazilianIndexerBase.cs",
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
            "regex parse error:\n    (?<!\\d)\\.(?!\\d)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 29usize,
        index: 1211usize,
        id: "2b9ae5f46ae3253c",
        pattern: "(?<!^)(?<identifier>[ _.-]*(?:cd|dvd|p(?:(?:ar)?t)?|dis[ck])[ _.-]*[a-d]+)",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/MediaFiles/MovieImport/Specifications/NotMultiPartSpecification.cs",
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
            "regex parse error:\n    (?<!^)(?<identifier>[ _.-]*(?:cd|dvd|p(?:(?:ar)?t)?|dis[ck])[ _.-]*[a-d]+)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 30usize,
        index: 1210usize,
        id: "46bf4c965a1d2f8c",
        pattern: "(?<!^)(?<identifier>[ _.-]*(?:cd|dvd|p(?:(?:ar)?t)?|dis[ck])[ _.-]*[0-9]+)",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/MediaFiles/MovieImport/Specifications/NotMultiPartSpecification.cs",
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
            "regex parse error:\n    (?<!^)(?<identifier>[ _.-]*(?:cd|dvd|p(?:(?:ar)?t)?|dis[ck])[ _.-]*[0-9]+)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 31usize,
        index: 1212usize,
        id: "eba76baf0f690227",
        pattern: "(?<!^)(?=[A-Z])|\\.",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/dsc/PowerToys.Settings.DSC.Schema.Generator/Common.cs",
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
            "regex parse error:\n    (?<!^)(?=[A-Z])|\\.\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_53ae51d39e00fb02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_53AE51D39E00FB02,
        GROUP_NAME,
        "count_dotnet_d_w_53ae51d39e00fb02"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_53ae51d39e00fb02)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_53ae51d39e00fb02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_53ae51d39e00fb02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_53ae51d39e00fb02)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_53ae51d39e00fb02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_53ae51d39e00fb02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_53ae51d39e00fb02)]
    #[bench::zero_run(args = (7usize), setup = setup_native_53ae51d39e00fb02)]
    #[bench::space_run(args = (8usize), setup = setup_native_53ae51d39e00fb02)]
    #[bench::newline_run(args = (9usize), setup = setup_native_53ae51d39e00fb02)]
    #[bench::alternating(args = (10usize), setup = setup_native_53ae51d39e00fb02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_53ae51d39e00fb02)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_53ae51d39e00fb02)]
    fn native_53ae51d39e00fb02(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_53ae51d39e00fb02"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fdda08d0c9f6b869(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FDDA08D0C9F6B869,
        GROUP_NAME,
        "count_dotnet_b_a_za_z0_fdda08d0c9f6b869"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fdda08d0c9f6b869)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fdda08d0c9f6b869)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fdda08d0c9f6b869)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fdda08d0c9f6b869)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fdda08d0c9f6b869)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fdda08d0c9f6b869)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fdda08d0c9f6b869)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fdda08d0c9f6b869)]
    #[bench::space_run(args = (8usize), setup = setup_native_fdda08d0c9f6b869)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fdda08d0c9f6b869)]
    #[bench::alternating(args = (10usize), setup = setup_native_fdda08d0c9f6b869)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fdda08d0c9f6b869)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fdda08d0c9f6b869)]
    fn native_fdda08d0c9f6b869(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fdda08d0c9f6b869"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e693e289ba94b7d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E693E289BA94B7D3,
        GROUP_NAME,
        "count_dotnet_d_4_german_dm_e693e289ba94b7d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e693e289ba94b7d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e693e289ba94b7d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e693e289ba94b7d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e693e289ba94b7d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e693e289ba94b7d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e693e289ba94b7d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e693e289ba94b7d3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e693e289ba94b7d3)]
    #[bench::space_run(args = (8usize), setup = setup_native_e693e289ba94b7d3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e693e289ba94b7d3)]
    #[bench::alternating(args = (10usize), setup = setup_native_e693e289ba94b7d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e693e289ba94b7d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e693e289ba94b7d3)]
    fn native_e693e289ba94b7d3(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e693e289ba94b7d3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fa44b33d271c513b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FA44B33D271C513B,
        GROUP_NAME,
        "count_dotnet_i_sub_w_english_fa44b33d271c513b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fa44b33d271c513b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fa44b33d271c513b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fa44b33d271c513b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fa44b33d271c513b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fa44b33d271c513b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fa44b33d271c513b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fa44b33d271c513b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fa44b33d271c513b)]
    #[bench::space_run(args = (8usize), setup = setup_native_fa44b33d271c513b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fa44b33d271c513b)]
    #[bench::alternating(args = (10usize), setup = setup_native_fa44b33d271c513b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fa44b33d271c513b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fa44b33d271c513b)]
    fn native_fa44b33d271c513b(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fa44b33d271c513b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d6f042eec7dfa40f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D6F042EEC7DFA40F,
        GROUP_NAME,
        "count_dotnet_title_w_w_season_d6f042eec7dfa40f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d6f042eec7dfa40f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d6f042eec7dfa40f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d6f042eec7dfa40f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d6f042eec7dfa40f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d6f042eec7dfa40f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d6f042eec7dfa40f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d6f042eec7dfa40f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d6f042eec7dfa40f)]
    #[bench::space_run(args = (8usize), setup = setup_native_d6f042eec7dfa40f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d6f042eec7dfa40f)]
    #[bench::alternating(args = (10usize), setup = setup_native_d6f042eec7dfa40f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d6f042eec7dfa40f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d6f042eec7dfa40f)]
    fn native_d6f042eec7dfa40f(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d6f042eec7dfa40f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fcea9da9d940eda7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FCEA9DA9D940EDA7,
        GROUP_NAME,
        "count_dotnet_title_w_s_season_fcea9da9d940eda7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fcea9da9d940eda7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fcea9da9d940eda7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fcea9da9d940eda7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fcea9da9d940eda7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fcea9da9d940eda7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fcea9da9d940eda7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fcea9da9d940eda7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fcea9da9d940eda7)]
    #[bench::space_run(args = (8usize), setup = setup_native_fcea9da9d940eda7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fcea9da9d940eda7)]
    #[bench::alternating(args = (10usize), setup = setup_native_fcea9da9d940eda7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fcea9da9d940eda7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fcea9da9d940eda7)]
    fn native_fcea9da9d940eda7(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fcea9da9d940eda7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_922667d5d222b42a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_922667D5D222B42A,
        GROUP_NAME,
        "count_dotnet_title_w_s_season_922667d5d222b42a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_922667d5d222b42a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_922667d5d222b42a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_922667d5d222b42a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_922667d5d222b42a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_922667d5d222b42a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_922667d5d222b42a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_922667d5d222b42a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_922667d5d222b42a)]
    #[bench::space_run(args = (8usize), setup = setup_native_922667d5d222b42a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_922667d5d222b42a)]
    #[bench::alternating(args = (10usize), setup = setup_native_922667d5d222b42a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_922667d5d222b42a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_922667d5d222b42a)]
    fn native_922667d5d222b42a(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_922667d5d222b42a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2ca29f34419fc82a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2CA29F34419FC82A,
        GROUP_NAME,
        "count_dotnet_title_s_season_d_2ca29f34419fc82a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2ca29f34419fc82a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2ca29f34419fc82a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2ca29f34419fc82a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2ca29f34419fc82a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2ca29f34419fc82a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2ca29f34419fc82a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2ca29f34419fc82a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2ca29f34419fc82a)]
    #[bench::space_run(args = (8usize), setup = setup_native_2ca29f34419fc82a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2ca29f34419fc82a)]
    #[bench::alternating(args = (10usize), setup = setup_native_2ca29f34419fc82a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2ca29f34419fc82a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2ca29f34419fc82a)]
    fn native_2ca29f34419fc82a(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2ca29f34419fc82a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5435ef48dee689ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5435EF48DEE689FF,
        GROUP_NAME,
        "count_dotnet_title_s_season_d_5435ef48dee689ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5435ef48dee689ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5435ef48dee689ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5435ef48dee689ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5435ef48dee689ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5435ef48dee689ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5435ef48dee689ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5435ef48dee689ff)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5435ef48dee689ff)]
    #[bench::space_run(args = (8usize), setup = setup_native_5435ef48dee689ff)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5435ef48dee689ff)]
    #[bench::alternating(args = (10usize), setup = setup_native_5435ef48dee689ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5435ef48dee689ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5435ef48dee689ff)]
    fn native_5435ef48dee689ff(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5435ef48dee689ff"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2fcc8090cc6f73e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2FCC8090CC6F73E2,
        GROUP_NAME,
        "count_dotnet_title_s_season_d_2fcc8090cc6f73e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2fcc8090cc6f73e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2fcc8090cc6f73e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2fcc8090cc6f73e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2fcc8090cc6f73e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2fcc8090cc6f73e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2fcc8090cc6f73e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2fcc8090cc6f73e2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2fcc8090cc6f73e2)]
    #[bench::space_run(args = (8usize), setup = setup_native_2fcc8090cc6f73e2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2fcc8090cc6f73e2)]
    #[bench::alternating(args = (10usize), setup = setup_native_2fcc8090cc6f73e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2fcc8090cc6f73e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2fcc8090cc6f73e2)]
    fn native_2fcc8090cc6f73e2(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2fcc8090cc6f73e2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_58a4f4c67a051135(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_58A4F4C67A051135,
        GROUP_NAME,
        "count_dotnet_title_s_season_d_58a4f4c67a051135"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_58a4f4c67a051135)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_58a4f4c67a051135)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_58a4f4c67a051135)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_58a4f4c67a051135)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_58a4f4c67a051135)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_58a4f4c67a051135)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_58a4f4c67a051135)]
    #[bench::zero_run(args = (7usize), setup = setup_native_58a4f4c67a051135)]
    #[bench::space_run(args = (8usize), setup = setup_native_58a4f4c67a051135)]
    #[bench::newline_run(args = (9usize), setup = setup_native_58a4f4c67a051135)]
    #[bench::alternating(args = (10usize), setup = setup_native_58a4f4c67a051135)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_58a4f4c67a051135)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_58a4f4c67a051135)]
    fn native_58a4f4c67a051135(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_58a4f4c67a051135"
        );
        std::hint::black_box(result)
    }
    fn setup_native_673c48b4f0f5e9b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_673C48B4F0F5E9B8,
        GROUP_NAME,
        "count_dotnet_ud800_udbff_udc00_udfff_673c48b4f0f5e9b8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_673c48b4f0f5e9b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_673c48b4f0f5e9b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_673c48b4f0f5e9b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_673c48b4f0f5e9b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_673c48b4f0f5e9b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_673c48b4f0f5e9b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_673c48b4f0f5e9b8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_673c48b4f0f5e9b8)]
    #[bench::space_run(args = (8usize), setup = setup_native_673c48b4f0f5e9b8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_673c48b4f0f5e9b8)]
    #[bench::alternating(args = (10usize), setup = setup_native_673c48b4f0f5e9b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_673c48b4f0f5e9b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_673c48b4f0f5e9b8)]
    fn native_673c48b4f0f5e9b8(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_673c48b4f0f5e9b8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_65f982613a3f573e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_65F982613A3F573E,
        GROUP_NAME,
        "count_dotnet_w_user_a_za_65f982613a3f573e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_65f982613a3f573e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_65f982613a3f573e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_65f982613a3f573e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_65f982613a3f573e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_65f982613a3f573e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_65f982613a3f573e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_65f982613a3f573e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_65f982613a3f573e)]
    #[bench::space_run(args = (8usize), setup = setup_native_65f982613a3f573e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_65f982613a3f573e)]
    #[bench::alternating(args = (10usize), setup = setup_native_65f982613a3f573e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_65f982613a3f573e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_65f982613a3f573e)]
    fn native_65f982613a3f573e(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_65f982613a3f573e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bbcefa713d0e3854(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BBCEFA713D0E3854,
        GROUP_NAME,
        "count_dotnet_pattern_bbcefa713d0e3854"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bbcefa713d0e3854)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bbcefa713d0e3854)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bbcefa713d0e3854)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bbcefa713d0e3854)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bbcefa713d0e3854)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bbcefa713d0e3854)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bbcefa713d0e3854)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bbcefa713d0e3854)]
    #[bench::space_run(args = (8usize), setup = setup_native_bbcefa713d0e3854)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bbcefa713d0e3854)]
    #[bench::alternating(args = (10usize), setup = setup_native_bbcefa713d0e3854)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bbcefa713d0e3854)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bbcefa713d0e3854)]
    fn native_bbcefa713d0e3854(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bbcefa713d0e3854"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8dc24464230ad6ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8DC24464230AD6CA,
        GROUP_NAME,
        "count_dotnet_d_d_d_8dc24464230ad6ca"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8dc24464230ad6ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8dc24464230ad6ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8dc24464230ad6ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8dc24464230ad6ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8dc24464230ad6ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8dc24464230ad6ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8dc24464230ad6ca)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8dc24464230ad6ca)]
    #[bench::space_run(args = (8usize), setup = setup_native_8dc24464230ad6ca)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8dc24464230ad6ca)]
    #[bench::alternating(args = (10usize), setup = setup_native_8dc24464230ad6ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8dc24464230ad6ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8dc24464230ad6ca)]
    fn native_8dc24464230ad6ca(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8dc24464230ad6ca"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eaccf6bddeeadd78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_EACCF6BDDEEADD78, GROUP_NAME, "count_dotnet_d_eaccf6bddeeadd78")]
    #[bench::empty(args = (0usize), setup = setup_native_eaccf6bddeeadd78)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eaccf6bddeeadd78)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eaccf6bddeeadd78)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eaccf6bddeeadd78)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eaccf6bddeeadd78)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eaccf6bddeeadd78)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eaccf6bddeeadd78)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eaccf6bddeeadd78)]
    #[bench::space_run(args = (8usize), setup = setup_native_eaccf6bddeeadd78)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eaccf6bddeeadd78)]
    #[bench::alternating(args = (10usize), setup = setup_native_eaccf6bddeeadd78)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eaccf6bddeeadd78)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eaccf6bddeeadd78)]
    fn native_eaccf6bddeeadd78(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eaccf6bddeeadd78"
        );
        std::hint::black_box(result)
    }
    fn setup_native_588d9a03f67e982d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_588D9A03F67E982D,
        GROUP_NAME,
        "count_dotnet_dow_dim_wom_woy_588d9a03f67e982d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_588d9a03f67e982d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_588d9a03f67e982d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_588d9a03f67e982d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_588d9a03f67e982d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_588d9a03f67e982d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_588d9a03f67e982d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_588d9a03f67e982d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_588d9a03f67e982d)]
    #[bench::space_run(args = (8usize), setup = setup_native_588d9a03f67e982d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_588d9a03f67e982d)]
    #[bench::alternating(args = (10usize), setup = setup_native_588d9a03f67e982d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_588d9a03f67e982d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_588d9a03f67e982d)]
    fn native_588d9a03f67e982d(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_588d9a03f67e982d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3266eaca2ebac42c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3266EACA2EBAC42C,
        GROUP_NAME,
        "count_dotnet_dim_3266eaca2ebac42c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3266eaca2ebac42c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3266eaca2ebac42c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3266eaca2ebac42c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3266eaca2ebac42c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3266eaca2ebac42c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3266eaca2ebac42c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3266eaca2ebac42c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3266eaca2ebac42c)]
    #[bench::space_run(args = (8usize), setup = setup_native_3266eaca2ebac42c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3266eaca2ebac42c)]
    #[bench::alternating(args = (10usize), setup = setup_native_3266eaca2ebac42c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3266eaca2ebac42c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3266eaca2ebac42c)]
    fn native_3266eaca2ebac42c(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3266eaca2ebac42c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_326dc4ca2ec0a248(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_326DC4CA2EC0A248,
        GROUP_NAME,
        "count_dotnet_dow_326dc4ca2ec0a248"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_326dc4ca2ec0a248)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_326dc4ca2ec0a248)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_326dc4ca2ec0a248)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_326dc4ca2ec0a248)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_326dc4ca2ec0a248)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_326dc4ca2ec0a248)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_326dc4ca2ec0a248)]
    #[bench::zero_run(args = (7usize), setup = setup_native_326dc4ca2ec0a248)]
    #[bench::space_run(args = (8usize), setup = setup_native_326dc4ca2ec0a248)]
    #[bench::newline_run(args = (9usize), setup = setup_native_326dc4ca2ec0a248)]
    #[bench::alternating(args = (10usize), setup = setup_native_326dc4ca2ec0a248)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_326dc4ca2ec0a248)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_326dc4ca2ec0a248)]
    fn native_326dc4ca2ec0a248(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_326dc4ca2ec0a248"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3971d0ca32428d32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3971D0CA32428D32,
        GROUP_NAME,
        "count_dotnet_eab_3971d0ca32428d32"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3971d0ca32428d32)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3971d0ca32428d32)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3971d0ca32428d32)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3971d0ca32428d32)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3971d0ca32428d32)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3971d0ca32428d32)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3971d0ca32428d32)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3971d0ca32428d32)]
    #[bench::space_run(args = (8usize), setup = setup_native_3971d0ca32428d32)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3971d0ca32428d32)]
    #[bench::alternating(args = (10usize), setup = setup_native_3971d0ca32428d32)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3971d0ca32428d32)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3971d0ca32428d32)]
    fn native_3971d0ca32428d32(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3971d0ca32428d32"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3990deca325d558b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3990DECA325D558B,
        GROUP_NAME,
        "count_dotnet_exf_3990deca325d558b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3990deca325d558b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3990deca325d558b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3990deca325d558b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3990deca325d558b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3990deca325d558b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3990deca325d558b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3990deca325d558b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3990deca325d558b)]
    #[bench::space_run(args = (8usize), setup = setup_native_3990deca325d558b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3990deca325d558b)]
    #[bench::alternating(args = (10usize), setup = setup_native_3990deca325d558b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3990deca325d558b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3990deca325d558b)]
    fn native_3990deca325d558b(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3990deca325d558b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3990e1ca325d5aa4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3990E1CA325D5AA4,
        GROUP_NAME,
        "count_dotnet_exc_3990e1ca325d5aa4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3990e1ca325d5aa4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3990e1ca325d5aa4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3990e1ca325d5aa4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3990e1ca325d5aa4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3990e1ca325d5aa4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3990e1ca325d5aa4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3990e1ca325d5aa4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3990e1ca325d5aa4)]
    #[bench::space_run(args = (8usize), setup = setup_native_3990e1ca325d5aa4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3990e1ca325d5aa4)]
    #[bench::alternating(args = (10usize), setup = setup_native_3990e1ca325d5aa4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3990e1ca325d5aa4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3990e1ca325d5aa4)]
    fn native_3990e1ca325d5aa4(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3990e1ca325d5aa4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9d763ec9d9e453f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9D763EC9D9E453F5,
        GROUP_NAME,
        "count_dotnet_wft_9d763ec9d9e453f5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9d763ec9d9e453f5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9d763ec9d9e453f5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9d763ec9d9e453f5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9d763ec9d9e453f5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9d763ec9d9e453f5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9d763ec9d9e453f5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9d763ec9d9e453f5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9d763ec9d9e453f5)]
    #[bench::space_run(args = (8usize), setup = setup_native_9d763ec9d9e453f5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9d763ec9d9e453f5)]
    #[bench::alternating(args = (10usize), setup = setup_native_9d763ec9d9e453f5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9d763ec9d9e453f5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9d763ec9d9e453f5)]
    fn native_9d763ec9d9e453f5(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9d763ec9d9e453f5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9d8df1c9d9f862ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9D8DF1C9D9F862FF,
        GROUP_NAME,
        "count_dotnet_wom_9d8df1c9d9f862ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9d8df1c9d9f862ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9d8df1c9d9f862ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9d8df1c9d9f862ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9d8df1c9d9f862ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9d8df1c9d9f862ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9d8df1c9d9f862ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9d8df1c9d9f862ff)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9d8df1c9d9f862ff)]
    #[bench::space_run(args = (8usize), setup = setup_native_9d8df1c9d9f862ff)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9d8df1c9d9f862ff)]
    #[bench::alternating(args = (10usize), setup = setup_native_9d8df1c9d9f862ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9d8df1c9d9f862ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9d8df1c9d9f862ff)]
    fn native_9d8df1c9d9f862ff(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9d8df1c9d9f862ff"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9d8dfdc9d9f87763(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9D8DFDC9D9F87763,
        GROUP_NAME,
        "count_dotnet_woy_9d8dfdc9d9f87763"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9d8dfdc9d9f87763)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9d8dfdc9d9f87763)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9d8dfdc9d9f87763)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9d8dfdc9d9f87763)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9d8dfdc9d9f87763)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9d8dfdc9d9f87763)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9d8dfdc9d9f87763)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9d8dfdc9d9f87763)]
    #[bench::space_run(args = (8usize), setup = setup_native_9d8dfdc9d9f87763)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9d8dfdc9d9f87763)]
    #[bench::alternating(args = (10usize), setup = setup_native_9d8dfdc9d9f87763)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9d8dfdc9d9f87763)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9d8dfdc9d9f87763)]
    fn native_9d8dfdc9d9f87763(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9d8dfdc9d9f87763"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b03f60c9e4f28271(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B03F60C9E4F28271,
        GROUP_NAME,
        "count_dotnet_uxt_b03f60c9e4f28271"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b03f60c9e4f28271)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b03f60c9e4f28271)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b03f60c9e4f28271)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b03f60c9e4f28271)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b03f60c9e4f28271)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b03f60c9e4f28271)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b03f60c9e4f28271)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b03f60c9e4f28271)]
    #[bench::space_run(args = (8usize), setup = setup_native_b03f60c9e4f28271)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b03f60c9e4f28271)]
    #[bench::alternating(args = (10usize), setup = setup_native_b03f60c9e4f28271)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b03f60c9e4f28271)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b03f60c9e4f28271)]
    fn native_b03f60c9e4f28271(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b03f60c9e4f28271"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b06449c9e5117799(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B06449C9E5117799,
        GROUP_NAME,
        "count_dotnet_ums_b06449c9e5117799"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b06449c9e5117799)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b06449c9e5117799)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b06449c9e5117799)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b06449c9e5117799)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b06449c9e5117799)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b06449c9e5117799)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b06449c9e5117799)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b06449c9e5117799)]
    #[bench::space_run(args = (8usize), setup = setup_native_b06449c9e5117799)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b06449c9e5117799)]
    #[bench::alternating(args = (10usize), setup = setup_native_b06449c9e5117799)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b06449c9e5117799)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b06449c9e5117799)]
    fn native_b06449c9e5117799(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b06449c9e5117799"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e2d384ca0133776a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E2D384CA0133776A,
        GROUP_NAME,
        "count_dotnet_oad_e2d384ca0133776a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e2d384ca0133776a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e2d384ca0133776a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e2d384ca0133776a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e2d384ca0133776a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e2d384ca0133776a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e2d384ca0133776a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e2d384ca0133776a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e2d384ca0133776a)]
    #[bench::space_run(args = (8usize), setup = setup_native_e2d384ca0133776a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e2d384ca0133776a)]
    #[bench::alternating(args = (10usize), setup = setup_native_e2d384ca0133776a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e2d384ca0133776a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e2d384ca0133776a)]
    fn native_e2d384ca0133776a(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e2d384ca0133776a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0861e17eb790a5e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0861E17EB790A5E3,
        GROUP_NAME,
        "count_dotnet_d_d_0861e17eb790a5e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0861e17eb790a5e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0861e17eb790a5e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0861e17eb790a5e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0861e17eb790a5e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0861e17eb790a5e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0861e17eb790a5e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0861e17eb790a5e3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0861e17eb790a5e3)]
    #[bench::space_run(args = (8usize), setup = setup_native_0861e17eb790a5e3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0861e17eb790a5e3)]
    #[bench::alternating(args = (10usize), setup = setup_native_0861e17eb790a5e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0861e17eb790a5e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0861e17eb790a5e3)]
    fn native_0861e17eb790a5e3(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0861e17eb790a5e3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2b9ae5f46ae3253c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2B9AE5F46AE3253C,
        GROUP_NAME,
        "count_dotnet_identifier_cd_dvd_p_2b9ae5f46ae3253c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2b9ae5f46ae3253c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2b9ae5f46ae3253c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2b9ae5f46ae3253c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2b9ae5f46ae3253c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2b9ae5f46ae3253c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2b9ae5f46ae3253c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2b9ae5f46ae3253c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2b9ae5f46ae3253c)]
    #[bench::space_run(args = (8usize), setup = setup_native_2b9ae5f46ae3253c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2b9ae5f46ae3253c)]
    #[bench::alternating(args = (10usize), setup = setup_native_2b9ae5f46ae3253c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2b9ae5f46ae3253c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2b9ae5f46ae3253c)]
    fn native_2b9ae5f46ae3253c(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2b9ae5f46ae3253c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_46bf4c965a1d2f8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_46BF4C965A1D2F8C,
        GROUP_NAME,
        "count_dotnet_identifier_cd_dvd_p_46bf4c965a1d2f8c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_46bf4c965a1d2f8c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_46bf4c965a1d2f8c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_46bf4c965a1d2f8c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_46bf4c965a1d2f8c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_46bf4c965a1d2f8c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_46bf4c965a1d2f8c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_46bf4c965a1d2f8c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_46bf4c965a1d2f8c)]
    #[bench::space_run(args = (8usize), setup = setup_native_46bf4c965a1d2f8c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_46bf4c965a1d2f8c)]
    #[bench::alternating(args = (10usize), setup = setup_native_46bf4c965a1d2f8c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_46bf4c965a1d2f8c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_46bf4c965a1d2f8c)]
    fn native_46bf4c965a1d2f8c(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_46bf4c965a1d2f8c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eba76baf0f690227(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EBA76BAF0F690227,
        GROUP_NAME,
        "count_dotnet_a_z_eba76baf0f690227"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eba76baf0f690227)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eba76baf0f690227)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eba76baf0f690227)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eba76baf0f690227)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eba76baf0f690227)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eba76baf0f690227)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eba76baf0f690227)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eba76baf0f690227)]
    #[bench::space_run(args = (8usize), setup = setup_native_eba76baf0f690227)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eba76baf0f690227)]
    #[bench::alternating(args = (10usize), setup = setup_native_eba76baf0f690227)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eba76baf0f690227)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eba76baf0f690227)]
    fn native_eba76baf0f690227(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eba76baf0f690227"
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
                criterion::BenchmarkId::new(NATIVE_53AE51D39E00FB02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_53ae51d39e00fb02(regime);
                    bencher.iter(|| native_53ae51d39e00fb02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FDDA08D0C9F6B869.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fdda08d0c9f6b869(regime);
                    bencher.iter(|| native_fdda08d0c9f6b869(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E693E289BA94B7D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e693e289ba94b7d3(regime);
                    bencher.iter(|| native_e693e289ba94b7d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FA44B33D271C513B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fa44b33d271c513b(regime);
                    bencher.iter(|| native_fa44b33d271c513b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D6F042EEC7DFA40F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d6f042eec7dfa40f(regime);
                    bencher.iter(|| native_d6f042eec7dfa40f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FCEA9DA9D940EDA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fcea9da9d940eda7(regime);
                    bencher.iter(|| native_fcea9da9d940eda7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_922667D5D222B42A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_922667d5d222b42a(regime);
                    bencher.iter(|| native_922667d5d222b42a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2CA29F34419FC82A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2ca29f34419fc82a(regime);
                    bencher.iter(|| native_2ca29f34419fc82a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5435EF48DEE689FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5435ef48dee689ff(regime);
                    bencher.iter(|| native_5435ef48dee689ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2FCC8090CC6F73E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2fcc8090cc6f73e2(regime);
                    bencher.iter(|| native_2fcc8090cc6f73e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_58A4F4C67A051135.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_58a4f4c67a051135(regime);
                    bencher.iter(|| native_58a4f4c67a051135(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_673C48B4F0F5E9B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_673c48b4f0f5e9b8(regime);
                    bencher.iter(|| native_673c48b4f0f5e9b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_65F982613A3F573E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_65f982613a3f573e(regime);
                    bencher.iter(|| native_65f982613a3f573e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BBCEFA713D0E3854.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bbcefa713d0e3854(regime);
                    bencher.iter(|| native_bbcefa713d0e3854(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8DC24464230AD6CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8dc24464230ad6ca(regime);
                    bencher.iter(|| native_8dc24464230ad6ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EACCF6BDDEEADD78.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eaccf6bddeeadd78(regime);
                    bencher.iter(|| native_eaccf6bddeeadd78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_588D9A03F67E982D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_588d9a03f67e982d(regime);
                    bencher.iter(|| native_588d9a03f67e982d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3266EACA2EBAC42C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3266eaca2ebac42c(regime);
                    bencher.iter(|| native_3266eaca2ebac42c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_326DC4CA2EC0A248.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_326dc4ca2ec0a248(regime);
                    bencher.iter(|| native_326dc4ca2ec0a248(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3971D0CA32428D32.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3971d0ca32428d32(regime);
                    bencher.iter(|| native_3971d0ca32428d32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3990DECA325D558B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3990deca325d558b(regime);
                    bencher.iter(|| native_3990deca325d558b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3990E1CA325D5AA4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3990e1ca325d5aa4(regime);
                    bencher.iter(|| native_3990e1ca325d5aa4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9D763EC9D9E453F5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9d763ec9d9e453f5(regime);
                    bencher.iter(|| native_9d763ec9d9e453f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9D8DF1C9D9F862FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9d8df1c9d9f862ff(regime);
                    bencher.iter(|| native_9d8df1c9d9f862ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9D8DFDC9D9F87763.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9d8dfdc9d9f87763(regime);
                    bencher.iter(|| native_9d8dfdc9d9f87763(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B03F60C9E4F28271.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b03f60c9e4f28271(regime);
                    bencher.iter(|| native_b03f60c9e4f28271(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B06449C9E5117799.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b06449c9e5117799(regime);
                    bencher.iter(|| native_b06449c9e5117799(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E2D384CA0133776A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e2d384ca0133776a(regime);
                    bencher.iter(|| native_e2d384ca0133776a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0861E17EB790A5E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0861e17eb790a5e3(regime);
                    bencher.iter(|| native_0861e17eb790a5e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2B9AE5F46AE3253C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2b9ae5f46ae3253c(regime);
                    bencher.iter(|| native_2b9ae5f46ae3253c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_46BF4C965A1D2F8C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_46bf4c965a1d2f8c(regime);
                    bencher.iter(|| native_46bf4c965a1d2f8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EBA76BAF0F690227.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eba76baf0f690227(regime);
                    bencher.iter(|| native_eba76baf0f690227(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_53AE51D39E00FB02 , NATIVE_FDDA08D0C9F6B869 , NATIVE_E693E289BA94B7D3 , NATIVE_FA44B33D271C513B , NATIVE_D6F042EEC7DFA40F , NATIVE_FCEA9DA9D940EDA7 , NATIVE_922667D5D222B42A , NATIVE_2CA29F34419FC82A , NATIVE_5435EF48DEE689FF , NATIVE_2FCC8090CC6F73E2 , NATIVE_58A4F4C67A051135 , NATIVE_673C48B4F0F5E9B8 , NATIVE_65F982613A3F573E , NATIVE_BBCEFA713D0E3854 , NATIVE_8DC24464230AD6CA , NATIVE_EACCF6BDDEEADD78 , NATIVE_588D9A03F67E982D , NATIVE_3266EACA2EBAC42C , NATIVE_326DC4CA2EC0A248 , NATIVE_3971D0CA32428D32 , NATIVE_3990DECA325D558B , NATIVE_3990E1CA325D5AA4 , NATIVE_9D763EC9D9E453F5 , NATIVE_9D8DF1C9D9F862FF , NATIVE_9D8DFDC9D9F87763 , NATIVE_B03F60C9E4F28271 , NATIVE_B06449C9E5117799 , NATIVE_E2D384CA0133776A , NATIVE_0861E17EB790A5E3 , NATIVE_2B9AE5F46AE3253C , NATIVE_46BF4C965A1D2F8C , NATIVE_EBA76BAF0F690227] , } , } ,);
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
