//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_lookbehind_004";
regexity::regex!(
    Native0,
    "^(?<title>.+?)(?:\\W+(?:(?:(?<!\\()Part\\W?|(?<!\\d+\\W+)e)(?<episode>\\d{1,2}(?!\\d+|\\))))+)",
    dialect = DotNet
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "^(?<title>.+?)(?:\\W+(?:(?<episode>(?<!\\d+)\\d{1,2}(?!\\d+))of\\d+)+)",
    dialect = DotNet
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "^(?<title>.+?)(?:\\W+S(?<season>(?<!\\d+)(?:\\d{1,2})(?!\\d+))\\W+(?:(?:(?:Part|Vol)\\W?|(?<!\\d+\\W+)e|p)(?<seasonpart>\\d{1,2}(?!\\d+)))+)",
    dialect = DotNet
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "^(?<title>.+?)(?:_|-|\\s|\\.)+S(?<season>\\d{2}(?!\\d+))(\\W-\\W)E(?<episode>(?<!\\d+)\\d{2}(?!\\d+))(?!\\\\)",
    dialect = DotNet
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "^(?<title>.+?)(?:S?(?<season>(?<!\\d+)(?:\\d{1,2}|\\d{4})(?!\\d+))(?:(?:[-_ ]?[ex])(?<episode>\\d{2,3}(?!\\d+))(?<splitepisode>[a-d])(?:[ _.])))",
    dialect = DotNet
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "^(?<title>.+?)(Complete Series)?[-_. ]+(?:S|(?:Season|Saison|Series|Stagione)[_. ])(?<season>(?<!\\d+)(?:\\d{1,2})(?!\\d+))(?:[-_. ]{1}|[-_. ]{3})(?:S|(?:Season|Saison|Series|Stagione)[_. ])?(?<season>(?<!\\d+)(?:\\d{1,2})(?!\\d+))",
    dialect = DotNet
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "^(?<title>.+?)?(?:(?:[-_. ](?<![()\\[!]))*(?<!\\d{1,2}-)(?<season>(?<!\\d+|\\(|\\[|e|x)\\d{2})(?<episode>(?<!e|x)(?:[1-9][0-9]|[0][1-9])(?!p|i|\\d+|\\)|\\]|\\W\\d+|\\W(?:e|ep|x)\\d+)))+([-_. ]+|$)(?!\\\\)",
    dialect = DotNet
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "^(?<title>.+?)?(?:(?:[-_\\W](?<![()\\[!]))*(?<year>(\\[\\w *\\])))+(\\W+|_|$)(?!\\\\)",
    dialect = DotNet
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "^(?<title>.+?)?(?:(?:[-_\\W](?<![)\\[!]))*(?<year>(1(8|9)|20)\\d{2}(?!p|i|\\d+|\\]|\\W\\d+)))+(\\W+|_|$)(?!\\\\)",
    dialect = DotNet
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "^(?<title>.+?)?(?:(?:[_.-](?<![()\\[!]))+(?<season>(?<!\\d+)[1-9])(?<episode>[1-9][0-9]|[0][1-9])(?![a-z]|\\d+))+(?:[_.]|$)",
    dialect = DotNet
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "^(?<title>.+?)?(?:[-_\\W](?<![()\\[!]))+\\[(?:s)?(?<season>(?<!\\d+)\\d{1,2})(?:(?:[ex])(?<episode>\\d{2}))(?:(?:[-ex]){1,2}(?<episode>\\d{2}))*\\].+?(?:\\.|$)",
    dialect = DotNet
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "^(?<title>.+?)?\\W*(?<!\\d+)(?<airyear>\\d{4})(?<airmonth>[0-1][0-9])(?<airday>[0-3][0-9])(?!\\d+)",
    dialect = DotNet
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "^(?<title>.+?)?\\W*(?<airyear>\\d{4})\\W+(?<airmonth>[0-1][0-9])\\W+(?<airday>[0-3][0-9])(?!\\W+[0-3][0-9]).+?(?:s?(?<season>(?<!\\d+)(?:\\d{1,2})(?!\\d+)))(?:[ex](?<episode>(?<!\\d+)(?:\\d{1,3})(?!\\d+)))",
    dialect = DotNet
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "^(?<title>.+?)?\\W*(?<airdate>\\d{4}\\W+[0-1][0-9]\\W+[0-3][0-9])(?!\\W+[0-3][0-9])[-_. ](?:s?(?<season>(?<!\\d+)(?:\\d{1,2})(?!\\d+)))(?:[ex](?<episode>(?<!\\d+)(?:\\d{1,3})(?!\\d+)))",
    dialect = DotNet
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "^(?<title>.+?)[-_. ](?:Episode)(?:[-_. ]+(?<absoluteepisode>(?<!\\d+)\\d{2,3}(\\.\\d{1,2})?(?!\\d+)))+.*?(?<hash>[(\\[]\\w{8}[)\\]])?$",
    dialect = DotNet
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "^(?<title>.+?)[-_. ](?:Se\\.(?<season>(?<!\\d+)(?:\\d{1,2}|\\d{4})(?!\\d+))(?:(?:[-_ ]?afl\\.)(?<episode>\\d{1,3}(?!\\d+))(?:(?:[-]|[-_ ]en[-_ ])(?<episode>\\d{1,3}(?!\\d+)))*))",
    dialect = DotNet
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Native16,
    "^(?<title>.+?)[-_. ]+(?<absoluteepisode>(?<!\\d+)\\d{2}(?!\\d+))[-_. ](\\(\\d{4}\\))[-_. ]\\[(?<subgroup>.+?)\\]",
    dialect = DotNet
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Native17,
    "^(?<title>.+?)[-_. ]+(?<absoluteepisode>(?<!\\d+)\\d{4}(?!\\d+))[-_. ]\\[(?<subgroup>.+?)\\]",
    dialect = DotNet
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Native18,
    "^(?<title>.+?)[-_. ]+S(?<season>(?<!\\d+)\\d{3}(?!\\d+))E(?<episode>(?<!\\d+)\\d{2}(?!\\d+))(?:-[ex](?<episode>(?<!\\d+)\\d{2}(?!\\d+)))?([_. ]|$)(?!\\\\)",
    dialect = DotNet
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Native19,
    "^(?<title>.+?)[-_. ]S(?<season>(?<!\\d+)(?:\\d{1,2}|\\d{4})(?!\\d+))(?:[-_. ]?[ex]?(?<episode>(?<!\\d+)\\d{1,2}(?!\\d+)))+",
    dialect = DotNet
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Native20,
    "^(?<title>[\\u4E00-\\u9FCC]+)[_. ](?<title>.+?)(?:(?:[-_\\W](?<![()\\[!]))+S?(?<season>(?<!\\d+)(?:\\d{1,2})(?!\\d+))(?:[ex]|\\W[ex]){1,2}(?<episode>\\d{2,3}(?!\\d+))(?:(?:\\-|[ex]|\\W[ex]|_){1,2}(?<episode>\\d{2,3}(?!\\d+)))*)(?:[-_. ]|$)",
    dialect = DotNet
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Native21,
    "^(?<title>[^-]+?)(?:(?<![-_. ]|\\b[0]\\d+) - )(?:[-_. ]?(?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?(?!\\d+)))+(?:[-_. ]+(?<special>special|ova|ovd))?.*?(?<hash>[(\\[]\\w{8}[)\\]])(?:$|\\.mkv)",
    dialect = DotNet
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Native22,
    "^[0-9a-z]([a-z0-9]|(?<=[a-z0-9])-(?=[a-z0-9])){1,61}[0-9a-z]$",
    dialect = DotNet
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "^[ex]?(?<episode>(?<!\\d+)\\d{1,3}(?!\\d+))(?:[ex-](?<episode>(?<!\\d+)\\d{1,3}(?!\\d+)))?(?:[_. ](?!\\d+)(?<remaining>.+)|$)",
    dialect = DotNet
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Native24,
    "^\\$root$|^\\$logs$|^\\$web$|^\\$blobchangefeed$|^[a-z0-9]([a-z0-9]|(?<=[a-z0-9])-(?=[a-z0-9])){2,62}$",
    dialect = DotNet
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Native25,
    "^\\[(?<subgroup>.+?)\\][-_. ]?(?<title>.+?)(?:(?<!\\b[0]\\d+))(?:[. ]-[. ](?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?(?!\\d+|[-])))+(?:[-_. ]+(?<special>special|ova|ovd))?.*?(?<hash>[(\\[]\\w{8}[)\\]])?(?:$|\\.mkv)",
    dialect = DotNet
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Native26,
    "^\\[(?<subgroup>.+?)\\][-_. ]?(?<title>.+?)(?:(?<!\\b[0]\\d+))(?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?(?!\\d+|[-]))[. ]-[. ](?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?(?!\\d+|[-]))(?:[-_. ]+(?<special>special|ova|ovd))?.*?(?<hash>[(\\[]\\w{8}[)\\]])?(?:$|\\.mkv)",
    dialect = DotNet
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Native27,
    "^\\[(?<subgroup>.+?)\\][-_. ]?(?<title>.+?)[-_. ]+(?:S(?<season>(?<!\\d+)(?:\\d{1,2}|\\d{4})(?![ex]?\\d+))).+?(?:$|\\.mkv)",
    dialect = DotNet
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Native28,
    "^\\[(?<subgroup>.+?)\\][-_. ]?(?<title>.+?[^-]+?)(?:(?<![-_. ]|\\b[0]\\d+) - )[-_. ]?(?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?(?!\\d+))\\s?~\\s?(?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?(?!\\d+))(?:[-_. ]+(?<special>special|ova|ovd))?.*?(?<hash>[(\\[]\\w{8}[)\\]])?(?:$|\\.mkv)",
    dialect = DotNet
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Native29,
    "^\\[(?<subgroup>.+?)\\][-_. ]?(?<title>[^-]+?)(?:(?<![-_. ]|\\b[0]\\d+) - )(?:[-_. ]?(?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?(?!\\d+)))+(?:[-_. ]+(?<special>special|ova|ovd))?.*?(?<hash>[(\\[]\\w{8}[)\\]])?(?:$|\\.mkv)",
    dialect = DotNet
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Native30,
    "^\\[(?<subgroup>.+?)\\][-_. ]?(?<title>[^-]+?)(?:(?<![-_. ]|\\b[0]\\d+)[_ ]+)(?:[-_. ]?(?<absoluteepisode>\\d{3}(\\.\\d{1,2})?(?!\\d+|-[a-z]+)))+(?:[-_. ]+(?<special>special|ova|ovd))?.*?(?<hash>[(\\[]\\w{8}[)\\]])?(?:$|\\.mkv)",
    dialect = DotNet
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
static ENTRIES: [support::Entry; 31usize] = [
    support::Entry {
        local: 0usize,
        index: 9410usize,
        id: "0767bdcd6d37149c",
        pattern: "^(?<title>.+?)(?:\\W+(?:(?:(?<!\\()Part\\W?|(?<!\\d+\\W+)e)(?<episode>\\d{1,2}(?!\\d+|\\))))+)",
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
            "regex parse error:\n    ^(?<title>.+?)(?:\\W+(?:(?:(?<!\\()Part\\W?|(?<!\\d+\\W+)e)(?<episode>\\d{1,2}(?!\\d+|\\))))+)\n                              ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 9411usize,
        id: "92ec73b3c07c8ec8",
        pattern: "^(?<title>.+?)(?:\\W+(?:(?<episode>(?<!\\d+)\\d{1,2}(?!\\d+))of\\d+)+)",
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
            "regex parse error:\n    ^(?<title>.+?)(?:\\W+(?:(?<episode>(?<!\\d+)\\d{1,2}(?!\\d+))of\\d+)+)\n                                      ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 9413usize,
        id: "260c5cb5b3639c31",
        pattern: "^(?<title>.+?)(?:\\W+S(?<season>(?<!\\d+)(?:\\d{1,2})(?!\\d+))\\W+(?:(?:(?:Part|Vol)\\W?|(?<!\\d+\\W+)e|p)(?<seasonpart>\\d{1,2}(?!\\d+)))+)",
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
            "regex parse error:\n    ^(?<title>.+?)(?:\\W+S(?<season>(?<!\\d+)(?:\\d{1,2})(?!\\d+))\\W+(?:(?:(?:Part|Vol)\\W?|(?<!\\d+\\W+)e|p)(?<seasonpart>\\d{1,2}(?!\\d+)))+)\n                                   ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 9415usize,
        id: "fe44813197200018",
        pattern: "^(?<title>.+?)(?:_|-|\\s|\\.)+S(?<season>\\d{2}(?!\\d+))(\\W-\\W)E(?<episode>(?<!\\d+)\\d{2}(?!\\d+))(?!\\\\)",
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
            "regex parse error:\n    ^(?<title>.+?)(?:_|-|\\s|\\.)+S(?<season>\\d{2}(?!\\d+))(\\W-\\W)E(?<episode>(?<!\\d+)\\d{2}(?!\\d+))(?!\\\\)\n                                                ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 9404usize,
        id: "9947e83f42c7f76f",
        pattern: "^(?<title>.+?)(?:S?(?<season>(?<!\\d+)(?:\\d{1,2}|\\d{4})(?!\\d+))(?:(?:[-_ ]?[ex])(?<episode>\\d{2,3}(?!\\d+))(?<splitepisode>[a-d])(?:[ _.])))",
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
            "regex parse error:\n    ^(?<title>.+?)(?:S?(?<season>(?<!\\d+)(?:\\d{1,2}|\\d{4})(?!\\d+))(?:(?:[-_ ]?[ex])(?<episode>\\d{2,3}(?!\\d+))(?<splitepisode>[a-d])(?:[ _.])))\n                                 ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 9416usize,
        id: "e1d8608f7dc82ca5",
        pattern: "^(?<title>.+?)(Complete Series)?[-_. ]+(?:S|(?:Season|Saison|Series|Stagione)[_. ])(?<season>(?<!\\d+)(?:\\d{1,2})(?!\\d+))(?:[-_. ]{1}|[-_. ]{3})(?:S|(?:Season|Saison|Series|Stagione)[_. ])?(?<season>(?<!\\d+)(?:\\d{1,2})(?!\\d+))",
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
            "regex parse error:\n    ^(?<title>.+?)(Complete Series)?[-_. ]+(?:S|(?:Season|Saison|Series|Stagione)[_. ])(?<season>(?<!\\d+)(?:\\d{1,2})(?!\\d+))(?:[-_. ]{1}|[-_. ]{3})(?:S|(?:Season|Saison|Series|Stagione)[_. ])?(?<season>(?<!\\d+)(?:\\d{1,2})(?!\\d+))\n                                                                                                 ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 9417usize,
        id: "d3780ba4a98ade26",
        pattern: "^(?<title>.+?)?(?:(?:[-_. ](?<![()\\[!]))*(?<!\\d{1,2}-)(?<season>(?<!\\d+|\\(|\\[|e|x)\\d{2})(?<episode>(?<!e|x)(?:[1-9][0-9]|[0][1-9])(?!p|i|\\d+|\\)|\\]|\\W\\d+|\\W(?:e|ep|x)\\d+)))+([-_. ]+|$)(?!\\\\)",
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
            "regex parse error:\n    ^(?<title>.+?)?(?:(?:[-_. ](?<![()\\[!]))*(?<!\\d{1,2}-)(?<season>(?<!\\d+|\\(|\\[|e|x)\\d{2})(?<episode>(?<!e|x)(?:[1-9][0-9]|[0][1-9])(?!p|i|\\d+|\\)|\\]|\\W\\d+|\\W(?:e|ep|x)\\d+)))+([-_. ]+|$)(?!\\\\)\n                               ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 9418usize,
        id: "9a245357811898b8",
        pattern: "^(?<title>.+?)?(?:(?:[-_\\W](?<![()\\[!]))*(?<year>(\\[\\w *\\])))+(\\W+|_|$)(?!\\\\)",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    ^(?<title>.+?)?(?:(?:[-_\\W](?<![()\\[!]))*(?<year>(\\[\\w *\\])))+(\\W+|_|$)(?!\\\\)\n                               ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 9419usize,
        id: "cff98727fd643134",
        pattern: "^(?<title>.+?)?(?:(?:[-_\\W](?<![)\\[!]))*(?<year>(1(8|9)|20)\\d{2}(?!p|i|\\d+|\\]|\\W\\d+)))+(\\W+|_|$)(?!\\\\)",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    ^(?<title>.+?)?(?:(?:[-_\\W](?<![)\\[!]))*(?<year>(1(8|9)|20)\\d{2}(?!p|i|\\d+|\\]|\\W\\d+)))+(\\W+|_|$)(?!\\\\)\n                               ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 9420usize,
        id: "c9d4e1cbc6e2d1f2",
        pattern: "^(?<title>.+?)?(?:(?:[_.-](?<![()\\[!]))+(?<season>(?<!\\d+)[1-9])(?<episode>[1-9][0-9]|[0][1-9])(?![a-z]|\\d+))+(?:[_.]|$)",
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
            "regex parse error:\n    ^(?<title>.+?)?(?:(?:[_.-](?<![()\\[!]))+(?<season>(?<!\\d+)[1-9])(?<episode>[1-9][0-9]|[0][1-9])(?![a-z]|\\d+))+(?:[_.]|$)\n                              ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 9421usize,
        id: "bd310f05812510ee",
        pattern: "^(?<title>.+?)?(?:[-_\\W](?<![()\\[!]))+\\[(?:s)?(?<season>(?<!\\d+)\\d{1,2})(?:(?:[ex])(?<episode>\\d{2}))(?:(?:[-ex]){1,2}(?<episode>\\d{2}))*\\].+?(?:\\.|$)",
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
            "regex parse error:\n    ^(?<title>.+?)?(?:[-_\\W](?<![()\\[!]))+\\[(?:s)?(?<season>(?<!\\d+)\\d{1,2})(?:(?:[ex])(?<episode>\\d{2}))(?:(?:[-ex]){1,2}(?<episode>\\d{2}))*\\].+?(?:\\.|$)\n                            ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 9423usize,
        id: "b65914021aa882b8",
        pattern: "^(?<title>.+?)?\\W*(?<!\\d+)(?<airyear>\\d{4})(?<airmonth>[0-1][0-9])(?<airday>[0-3][0-9])(?!\\d+)",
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
            "regex parse error:\n    ^(?<title>.+?)?\\W*(?<!\\d+)(?<airyear>\\d{4})(?<airmonth>[0-1][0-9])(?<airday>[0-3][0-9])(?!\\d+)\n                      ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 9427usize,
        id: "830e0daa3e641fbf",
        pattern: "^(?<title>.+?)?\\W*(?<airyear>\\d{4})\\W+(?<airmonth>[0-1][0-9])\\W+(?<airday>[0-3][0-9])(?!\\W+[0-3][0-9]).+?(?:s?(?<season>(?<!\\d+)(?:\\d{1,2})(?!\\d+)))(?:[ex](?<episode>(?<!\\d+)(?:\\d{1,3})(?!\\d+)))",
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
            "regex parse error:\n    ^(?<title>.+?)?\\W*(?<airyear>\\d{4})\\W+(?<airmonth>[0-1][0-9])\\W+(?<airday>[0-3][0-9])(?!\\W+[0-3][0-9]).+?(?:s?(?<season>(?<!\\d+)(?:\\d{1,2})(?!\\d+)))(?:[ex](?<episode>(?<!\\d+)(?:\\d{1,3})(?!\\d+)))\n                                                                                         ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 9424usize,
        id: "39c60fb7ddeb6940",
        pattern: "^(?<title>.+?)?\\W*(?<airdate>\\d{4}\\W+[0-1][0-9]\\W+[0-3][0-9])(?!\\W+[0-3][0-9])[-_. ](?:s?(?<season>(?<!\\d+)(?:\\d{1,2})(?!\\d+)))(?:[ex](?<episode>(?<!\\d+)(?:\\d{1,3})(?!\\d+)))",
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
            "regex parse error:\n    ^(?<title>.+?)?\\W*(?<airdate>\\d{4}\\W+[0-1][0-9]\\W+[0-3][0-9])(?!\\W+[0-3][0-9])[-_. ](?:s?(?<season>(?<!\\d+)(?:\\d{1,2})(?!\\d+)))(?:[ex](?<episode>(?<!\\d+)(?:\\d{1,3})(?!\\d+)))\n                                                                 ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 9430usize,
        id: "afb2433c24cb309c",
        pattern: "^(?<title>.+?)[-_. ](?:Episode)(?:[-_. ]+(?<absoluteepisode>(?<!\\d+)\\d{2,3}(\\.\\d{1,2})?(?!\\d+)))+.*?(?<hash>[(\\[]\\w{8}[)\\]])?$",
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
            "regex parse error:\n    ^(?<title>.+?)[-_. ](?:Episode)(?:[-_. ]+(?<absoluteepisode>(?<!\\d+)\\d{2,3}(\\.\\d{1,2})?(?!\\d+)))+.*?(?<hash>[(\\[]\\w{8}[)\\]])?$\n                                                                ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 9431usize,
        id: "a91900b0199df685",
        pattern: "^(?<title>.+?)[-_. ](?:Se\\.(?<season>(?<!\\d+)(?:\\d{1,2}|\\d{4})(?!\\d+))(?:(?:[-_ ]?afl\\.)(?<episode>\\d{1,3}(?!\\d+))(?:(?:[-]|[-_ ]en[-_ ])(?<episode>\\d{1,3}(?!\\d+)))*))",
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
            "regex parse error:\n    ^(?<title>.+?)[-_. ](?:Se\\.(?<season>(?<!\\d+)(?:\\d{1,2}|\\d{4})(?!\\d+))(?:(?:[-_ ]?afl\\.)(?<episode>\\d{1,3}(?!\\d+))(?:(?:[-]|[-_ ]en[-_ ])(?<episode>\\d{1,3}(?!\\d+)))*))\n                                         ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 9433usize,
        id: "5f9d3b04387737c7",
        pattern: "^(?<title>.+?)[-_. ]+(?<absoluteepisode>(?<!\\d+)\\d{2}(?!\\d+))[-_. ](\\(\\d{4}\\))[-_. ]\\[(?<subgroup>.+?)\\]",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    ^(?<title>.+?)[-_. ]+(?<absoluteepisode>(?<!\\d+)\\d{2}(?!\\d+))[-_. ](\\(\\d{4}\\))[-_. ]\\[(?<subgroup>.+?)\\]\n                                            ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 9434usize,
        id: "049079145cb8d2cf",
        pattern: "^(?<title>.+?)[-_. ]+(?<absoluteepisode>(?<!\\d+)\\d{4}(?!\\d+))[-_. ]\\[(?<subgroup>.+?)\\]",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    ^(?<title>.+?)[-_. ]+(?<absoluteepisode>(?<!\\d+)\\d{4}(?!\\d+))[-_. ]\\[(?<subgroup>.+?)\\]\n                                            ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 9440usize,
        id: "f5eef05deb4371e8",
        pattern: "^(?<title>.+?)[-_. ]+S(?<season>(?<!\\d+)\\d{3}(?!\\d+))E(?<episode>(?<!\\d+)\\d{2}(?!\\d+))(?:-[ex](?<episode>(?<!\\d+)\\d{2}(?!\\d+)))?([_. ]|$)(?!\\\\)",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    ^(?<title>.+?)[-_. ]+S(?<season>(?<!\\d+)\\d{3}(?!\\d+))E(?<episode>(?<!\\d+)\\d{2}(?!\\d+))(?:-[ex](?<episode>(?<!\\d+)\\d{2}(?!\\d+)))?([_. ]|$)(?!\\\\)\n                                    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 9442usize,
        id: "5a6f1bf619cc35e2",
        pattern: "^(?<title>.+?)[-_. ]S(?<season>(?<!\\d+)(?:\\d{1,2}|\\d{4})(?!\\d+))(?:[-_. ]?[ex]?(?<episode>(?<!\\d+)\\d{1,2}(?!\\d+)))+",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    ^(?<title>.+?)[-_. ]S(?<season>(?<!\\d+)(?:\\d{1,2}|\\d{4})(?!\\d+))(?:[-_. ]?[ex]?(?<episode>(?<!\\d+)\\d{1,2}(?!\\d+)))+\n                                   ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 9447usize,
        id: "6078bcf9c067efa4",
        pattern: "^(?<title>[\\u4E00-\\u9FCC]+)[_. ](?<title>.+?)(?:(?:[-_\\W](?<![()\\[!]))+S?(?<season>(?<!\\d+)(?:\\d{1,2})(?!\\d+))(?:[ex]|\\W[ex]){1,2}(?<episode>\\d{2,3}(?!\\d+))(?:(?:\\-|[ex]|\\W[ex]|_){1,2}(?<episode>\\d{2,3}(?!\\d+)))*)(?:[-_. ]|$)",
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
            "regex parse error:\n    ^(?<title>[\\u4E00-\\u9FCC]+)[_. ](?<title>.+?)(?:(?:[-_\\W](?<![()\\[!]))+S?(?<season>(?<!\\d+)(?:\\d{1,2})(?!\\d+))(?:[ex]|\\W[ex]){1,2}(?<episode>\\d{2,3}(?!\\d+))(?:(?:\\-|[ex]|\\W[ex]|_){1,2}(?<episode>\\d{2,3}(?!\\d+)))*)(?:[-_. ]|$)\n        ^^^^^                          ^^^^^\nerror: duplicate capture group name",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 9448usize,
        id: "139985457357dff3",
        pattern: "^(?<title>[^-]+?)(?:(?<![-_. ]|\\b[0]\\d+) - )(?:[-_. ]?(?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?(?!\\d+)))+(?:[-_. ]+(?<special>special|ova|ovd))?.*?(?<hash>[(\\[]\\w{8}[)\\]])(?:$|\\.mkv)",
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
            "regex parse error:\n    ^(?<title>[^-]+?)(?:(?<![-_. ]|\\b[0]\\d+) - )(?:[-_. ]?(?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?(?!\\d+)))+(?:[-_. ]+(?<special>special|ova|ovd))?.*?(?<hash>[(\\[]\\w{8}[)\\]])(?:$|\\.mkv)\n                        ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 22usize,
        index: 11127usize,
        id: "3dbc330a4e4ccd59",
        pattern: "^[0-9a-z]([a-z0-9]|(?<=[a-z0-9])-(?=[a-z0-9])){1,61}[0-9a-z]$",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Storage/Storage/Common/NameUtil.cs",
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
            "regex parse error:\n    ^[0-9a-z]([a-z0-9]|(?<=[a-z0-9])-(?=[a-z0-9])){1,61}[0-9a-z]$\n                       ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 23usize,
        index: 11670usize,
        id: "c1b8df51341a7dc6",
        pattern: "^[ex]?(?<episode>(?<!\\d+)\\d{1,3}(?!\\d+))(?:[ex-](?<episode>(?<!\\d+)\\d{1,3}(?!\\d+)))?(?:[_. ](?!\\d+)(?<remaining>.+)|$)",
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
            "regex parse error:\n    ^[ex]?(?<episode>(?<!\\d+)\\d{1,3}(?!\\d+))(?:[ex-](?<episode>(?<!\\d+)\\d{1,3}(?!\\d+)))?(?:[_. ](?!\\d+)(?<remaining>.+)|$)\n                     ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 24usize,
        index: 11715usize,
        id: "1f88b1e524f52477",
        pattern: "^\\$root$|^\\$logs$|^\\$web$|^\\$blobchangefeed$|^[a-z0-9]([a-z0-9]|(?<=[a-z0-9])-(?=[a-z0-9])){2,62}$",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Storage/Storage/Common/NameUtil.cs",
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
            "regex parse error:\n    ^\\$root$|^\\$logs$|^\\$web$|^\\$blobchangefeed$|^[a-z0-9]([a-z0-9]|(?<=[a-z0-9])-(?=[a-z0-9])){2,62}$\n                                                                    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 25usize,
        index: 11883usize,
        id: "a7b0c55a7fbd39c7",
        pattern: "^\\[(?<subgroup>.+?)\\][-_. ]?(?<title>.+?)(?:(?<!\\b[0]\\d+))(?:[. ]-[. ](?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?(?!\\d+|[-])))+(?:[-_. ]+(?<special>special|ova|ovd))?.*?(?<hash>[(\\[]\\w{8}[)\\]])?(?:$|\\.mkv)",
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
            "regex parse error:\n    ^\\[(?<subgroup>.+?)\\][-_. ]?(?<title>.+?)(?:(?<!\\b[0]\\d+))(?:[. ]-[. ](?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?(?!\\d+|[-])))+(?:[-_. ]+(?<special>special|ova|ovd))?.*?(?<hash>[(\\[]\\w{8}[)\\]])?(?:$|\\.mkv)\n                                                ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 26usize,
        index: 11884usize,
        id: "5751202e631086dd",
        pattern: "^\\[(?<subgroup>.+?)\\][-_. ]?(?<title>.+?)(?:(?<!\\b[0]\\d+))(?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?(?!\\d+|[-]))[. ]-[. ](?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?(?!\\d+|[-]))(?:[-_. ]+(?<special>special|ova|ovd))?.*?(?<hash>[(\\[]\\w{8}[)\\]])?(?:$|\\.mkv)",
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
            "regex parse error:\n    ^\\[(?<subgroup>.+?)\\][-_. ]?(?<title>.+?)(?:(?<!\\b[0]\\d+))(?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?(?!\\d+|[-]))[. ]-[. ](?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?(?!\\d+|[-]))(?:[-_. ]+(?<special>special|ova|ovd))?.*?(?<hash>[(\\[]\\w{8}[)\\]])?(?:$|\\.mkv)\n                                                ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 27usize,
        index: 11886usize,
        id: "b26b2059d8607a27",
        pattern: "^\\[(?<subgroup>.+?)\\][-_. ]?(?<title>.+?)[-_. ]+(?:S(?<season>(?<!\\d+)(?:\\d{1,2}|\\d{4})(?![ex]?\\d+))).+?(?:$|\\.mkv)",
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
            "regex parse error:\n    ^\\[(?<subgroup>.+?)\\][-_. ]?(?<title>.+?)[-_. ]+(?:S(?<season>(?<!\\d+)(?:\\d{1,2}|\\d{4})(?![ex]?\\d+))).+?(?:$|\\.mkv)\n                                                                  ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 28usize,
        index: 11888usize,
        id: "acc257f092d61345",
        pattern: "^\\[(?<subgroup>.+?)\\][-_. ]?(?<title>.+?[^-]+?)(?:(?<![-_. ]|\\b[0]\\d+) - )[-_. ]?(?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?(?!\\d+))\\s?~\\s?(?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?(?!\\d+))(?:[-_. ]+(?<special>special|ova|ovd))?.*?(?<hash>[(\\[]\\w{8}[)\\]])?(?:$|\\.mkv)",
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
            "regex parse error:\n    ^\\[(?<subgroup>.+?)\\][-_. ]?(?<title>.+?[^-]+?)(?:(?<![-_. ]|\\b[0]\\d+) - )[-_. ]?(?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?(?!\\d+))\\s?~\\s?(?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?(?!\\d+))(?:[-_. ]+(?<special>special|ova|ovd))?.*?(?<hash>[(\\[]\\w{8}[)\\]])?(?:$|\\.mkv)\n                                                      ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 29usize,
        index: 11889usize,
        id: "42a0656e26bc5300",
        pattern: "^\\[(?<subgroup>.+?)\\][-_. ]?(?<title>[^-]+?)(?:(?<![-_. ]|\\b[0]\\d+) - )(?:[-_. ]?(?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?(?!\\d+)))+(?:[-_. ]+(?<special>special|ova|ovd))?.*?(?<hash>[(\\[]\\w{8}[)\\]])?(?:$|\\.mkv)",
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
            "regex parse error:\n    ^\\[(?<subgroup>.+?)\\][-_. ]?(?<title>[^-]+?)(?:(?<![-_. ]|\\b[0]\\d+) - )(?:[-_. ]?(?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?(?!\\d+)))+(?:[-_. ]+(?<special>special|ova|ovd))?.*?(?<hash>[(\\[]\\w{8}[)\\]])?(?:$|\\.mkv)\n                                                   ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 30usize,
        index: 11890usize,
        id: "611c6969ba96a907",
        pattern: "^\\[(?<subgroup>.+?)\\][-_. ]?(?<title>[^-]+?)(?:(?<![-_. ]|\\b[0]\\d+)[_ ]+)(?:[-_. ]?(?<absoluteepisode>\\d{3}(\\.\\d{1,2})?(?!\\d+|-[a-z]+)))+(?:[-_. ]+(?<special>special|ova|ovd))?.*?(?<hash>[(\\[]\\w{8}[)\\]])?(?:$|\\.mkv)",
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
            "regex parse error:\n    ^\\[(?<subgroup>.+?)\\][-_. ]?(?<title>[^-]+?)(?:(?<![-_. ]|\\b[0]\\d+)[_ ]+)(?:[-_. ]?(?<absoluteepisode>\\d{3}(\\.\\d{1,2})?(?!\\d+|-[a-z]+)))+(?:[-_. ]+(?<special>special|ova|ovd))?.*?(?<hash>[(\\[]\\w{8}[)\\]])?(?:$|\\.mkv)\n                                                   ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_0767bdcd6d37149c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0767BDCD6D37149C,
        GROUP_NAME,
        "count_dotnet_title_w_part_w_0767bdcd6d37149c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0767bdcd6d37149c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0767bdcd6d37149c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0767bdcd6d37149c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0767bdcd6d37149c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0767bdcd6d37149c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0767bdcd6d37149c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0767bdcd6d37149c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0767bdcd6d37149c)]
    #[bench::space_run(args = (8usize), setup = setup_native_0767bdcd6d37149c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0767bdcd6d37149c)]
    #[bench::alternating(args = (10usize), setup = setup_native_0767bdcd6d37149c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0767bdcd6d37149c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0767bdcd6d37149c)]
    fn native_0767bdcd6d37149c(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0767bdcd6d37149c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_92ec73b3c07c8ec8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_92EC73B3C07C8EC8,
        GROUP_NAME,
        "count_dotnet_title_w_episode_d_92ec73b3c07c8ec8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_92ec73b3c07c8ec8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_92ec73b3c07c8ec8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_92ec73b3c07c8ec8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_92ec73b3c07c8ec8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_92ec73b3c07c8ec8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_92ec73b3c07c8ec8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_92ec73b3c07c8ec8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_92ec73b3c07c8ec8)]
    #[bench::space_run(args = (8usize), setup = setup_native_92ec73b3c07c8ec8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_92ec73b3c07c8ec8)]
    #[bench::alternating(args = (10usize), setup = setup_native_92ec73b3c07c8ec8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_92ec73b3c07c8ec8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_92ec73b3c07c8ec8)]
    fn native_92ec73b3c07c8ec8(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_92ec73b3c07c8ec8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_260c5cb5b3639c31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_260C5CB5B3639C31,
        GROUP_NAME,
        "count_dotnet_title_w_s_season_260c5cb5b3639c31"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_260c5cb5b3639c31)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_260c5cb5b3639c31)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_260c5cb5b3639c31)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_260c5cb5b3639c31)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_260c5cb5b3639c31)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_260c5cb5b3639c31)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_260c5cb5b3639c31)]
    #[bench::zero_run(args = (7usize), setup = setup_native_260c5cb5b3639c31)]
    #[bench::space_run(args = (8usize), setup = setup_native_260c5cb5b3639c31)]
    #[bench::newline_run(args = (9usize), setup = setup_native_260c5cb5b3639c31)]
    #[bench::alternating(args = (10usize), setup = setup_native_260c5cb5b3639c31)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_260c5cb5b3639c31)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_260c5cb5b3639c31)]
    fn native_260c5cb5b3639c31(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_260c5cb5b3639c31"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fe44813197200018(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FE44813197200018,
        GROUP_NAME,
        "count_dotnet_title_s_s_season_fe44813197200018"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fe44813197200018)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fe44813197200018)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fe44813197200018)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fe44813197200018)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fe44813197200018)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fe44813197200018)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fe44813197200018)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fe44813197200018)]
    #[bench::space_run(args = (8usize), setup = setup_native_fe44813197200018)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fe44813197200018)]
    #[bench::alternating(args = (10usize), setup = setup_native_fe44813197200018)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fe44813197200018)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fe44813197200018)]
    fn native_fe44813197200018(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fe44813197200018"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9947e83f42c7f76f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9947E83F42C7F76F,
        GROUP_NAME,
        "count_dotnet_title_s_season_d_9947e83f42c7f76f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9947e83f42c7f76f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9947e83f42c7f76f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9947e83f42c7f76f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9947e83f42c7f76f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9947e83f42c7f76f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9947e83f42c7f76f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9947e83f42c7f76f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9947e83f42c7f76f)]
    #[bench::space_run(args = (8usize), setup = setup_native_9947e83f42c7f76f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9947e83f42c7f76f)]
    #[bench::alternating(args = (10usize), setup = setup_native_9947e83f42c7f76f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9947e83f42c7f76f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9947e83f42c7f76f)]
    fn native_9947e83f42c7f76f(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9947e83f42c7f76f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e1d8608f7dc82ca5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E1D8608F7DC82CA5,
        GROUP_NAME,
        "count_dotnet_title_complete_series_s_e1d8608f7dc82ca5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e1d8608f7dc82ca5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e1d8608f7dc82ca5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e1d8608f7dc82ca5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e1d8608f7dc82ca5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e1d8608f7dc82ca5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e1d8608f7dc82ca5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e1d8608f7dc82ca5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e1d8608f7dc82ca5)]
    #[bench::space_run(args = (8usize), setup = setup_native_e1d8608f7dc82ca5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e1d8608f7dc82ca5)]
    #[bench::alternating(args = (10usize), setup = setup_native_e1d8608f7dc82ca5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e1d8608f7dc82ca5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e1d8608f7dc82ca5)]
    fn native_e1d8608f7dc82ca5(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e1d8608f7dc82ca5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d3780ba4a98ade26(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D3780BA4A98ADE26,
        GROUP_NAME,
        "count_dotnet_title_d_1_2_d3780ba4a98ade26"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d3780ba4a98ade26)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d3780ba4a98ade26)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d3780ba4a98ade26)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d3780ba4a98ade26)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d3780ba4a98ade26)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d3780ba4a98ade26)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d3780ba4a98ade26)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d3780ba4a98ade26)]
    #[bench::space_run(args = (8usize), setup = setup_native_d3780ba4a98ade26)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d3780ba4a98ade26)]
    #[bench::alternating(args = (10usize), setup = setup_native_d3780ba4a98ade26)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d3780ba4a98ade26)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d3780ba4a98ade26)]
    fn native_d3780ba4a98ade26(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d3780ba4a98ade26"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9a245357811898b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9A245357811898B8,
        GROUP_NAME,
        "count_dotnet_title_w_year_w_9a245357811898b8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9a245357811898b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9a245357811898b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9a245357811898b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9a245357811898b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9a245357811898b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9a245357811898b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9a245357811898b8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9a245357811898b8)]
    #[bench::space_run(args = (8usize), setup = setup_native_9a245357811898b8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9a245357811898b8)]
    #[bench::alternating(args = (10usize), setup = setup_native_9a245357811898b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9a245357811898b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9a245357811898b8)]
    fn native_9a245357811898b8(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9a245357811898b8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cff98727fd643134(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CFF98727FD643134,
        GROUP_NAME,
        "count_dotnet_title_w_year_1_cff98727fd643134"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cff98727fd643134)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cff98727fd643134)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cff98727fd643134)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cff98727fd643134)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cff98727fd643134)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cff98727fd643134)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cff98727fd643134)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cff98727fd643134)]
    #[bench::space_run(args = (8usize), setup = setup_native_cff98727fd643134)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cff98727fd643134)]
    #[bench::alternating(args = (10usize), setup = setup_native_cff98727fd643134)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cff98727fd643134)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cff98727fd643134)]
    fn native_cff98727fd643134(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cff98727fd643134"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c9d4e1cbc6e2d1f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C9D4E1CBC6E2D1F2,
        GROUP_NAME,
        "count_dotnet_title_season_d_1_c9d4e1cbc6e2d1f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c9d4e1cbc6e2d1f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c9d4e1cbc6e2d1f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c9d4e1cbc6e2d1f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c9d4e1cbc6e2d1f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c9d4e1cbc6e2d1f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c9d4e1cbc6e2d1f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c9d4e1cbc6e2d1f2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c9d4e1cbc6e2d1f2)]
    #[bench::space_run(args = (8usize), setup = setup_native_c9d4e1cbc6e2d1f2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c9d4e1cbc6e2d1f2)]
    #[bench::alternating(args = (10usize), setup = setup_native_c9d4e1cbc6e2d1f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c9d4e1cbc6e2d1f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c9d4e1cbc6e2d1f2)]
    fn native_c9d4e1cbc6e2d1f2(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c9d4e1cbc6e2d1f2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bd310f05812510ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BD310F05812510EE,
        GROUP_NAME,
        "count_dotnet_title_w_s_season_bd310f05812510ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bd310f05812510ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bd310f05812510ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bd310f05812510ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bd310f05812510ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bd310f05812510ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bd310f05812510ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bd310f05812510ee)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bd310f05812510ee)]
    #[bench::space_run(args = (8usize), setup = setup_native_bd310f05812510ee)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bd310f05812510ee)]
    #[bench::alternating(args = (10usize), setup = setup_native_bd310f05812510ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bd310f05812510ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bd310f05812510ee)]
    fn native_bd310f05812510ee(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bd310f05812510ee"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b65914021aa882b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B65914021AA882B8,
        GROUP_NAME,
        "count_dotnet_title_w_d_airyear_b65914021aa882b8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b65914021aa882b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b65914021aa882b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b65914021aa882b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b65914021aa882b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b65914021aa882b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b65914021aa882b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b65914021aa882b8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b65914021aa882b8)]
    #[bench::space_run(args = (8usize), setup = setup_native_b65914021aa882b8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b65914021aa882b8)]
    #[bench::alternating(args = (10usize), setup = setup_native_b65914021aa882b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b65914021aa882b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b65914021aa882b8)]
    fn native_b65914021aa882b8(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b65914021aa882b8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_830e0daa3e641fbf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_830E0DAA3E641FBF,
        GROUP_NAME,
        "count_dotnet_title_w_airyear_d_830e0daa3e641fbf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_830e0daa3e641fbf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_830e0daa3e641fbf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_830e0daa3e641fbf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_830e0daa3e641fbf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_830e0daa3e641fbf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_830e0daa3e641fbf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_830e0daa3e641fbf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_830e0daa3e641fbf)]
    #[bench::space_run(args = (8usize), setup = setup_native_830e0daa3e641fbf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_830e0daa3e641fbf)]
    #[bench::alternating(args = (10usize), setup = setup_native_830e0daa3e641fbf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_830e0daa3e641fbf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_830e0daa3e641fbf)]
    fn native_830e0daa3e641fbf(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_830e0daa3e641fbf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_39c60fb7ddeb6940(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_39C60FB7DDEB6940,
        GROUP_NAME,
        "count_dotnet_title_w_airdate_d_39c60fb7ddeb6940"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_39c60fb7ddeb6940)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_39c60fb7ddeb6940)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_39c60fb7ddeb6940)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_39c60fb7ddeb6940)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_39c60fb7ddeb6940)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_39c60fb7ddeb6940)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_39c60fb7ddeb6940)]
    #[bench::zero_run(args = (7usize), setup = setup_native_39c60fb7ddeb6940)]
    #[bench::space_run(args = (8usize), setup = setup_native_39c60fb7ddeb6940)]
    #[bench::newline_run(args = (9usize), setup = setup_native_39c60fb7ddeb6940)]
    #[bench::alternating(args = (10usize), setup = setup_native_39c60fb7ddeb6940)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_39c60fb7ddeb6940)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_39c60fb7ddeb6940)]
    fn native_39c60fb7ddeb6940(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_39c60fb7ddeb6940"
        );
        std::hint::black_box(result)
    }
    fn setup_native_afb2433c24cb309c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AFB2433C24CB309C,
        GROUP_NAME,
        "count_dotnet_title_episode_absoluteepisod_afb2433c24cb309c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_afb2433c24cb309c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_afb2433c24cb309c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_afb2433c24cb309c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_afb2433c24cb309c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_afb2433c24cb309c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_afb2433c24cb309c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_afb2433c24cb309c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_afb2433c24cb309c)]
    #[bench::space_run(args = (8usize), setup = setup_native_afb2433c24cb309c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_afb2433c24cb309c)]
    #[bench::alternating(args = (10usize), setup = setup_native_afb2433c24cb309c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_afb2433c24cb309c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_afb2433c24cb309c)]
    fn native_afb2433c24cb309c(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_afb2433c24cb309c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a91900b0199df685(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A91900B0199DF685,
        GROUP_NAME,
        "count_dotnet_title_se_season_d_a91900b0199df685"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a91900b0199df685)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a91900b0199df685)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a91900b0199df685)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a91900b0199df685)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a91900b0199df685)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a91900b0199df685)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a91900b0199df685)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a91900b0199df685)]
    #[bench::space_run(args = (8usize), setup = setup_native_a91900b0199df685)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a91900b0199df685)]
    #[bench::alternating(args = (10usize), setup = setup_native_a91900b0199df685)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a91900b0199df685)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a91900b0199df685)]
    fn native_a91900b0199df685(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a91900b0199df685"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5f9d3b04387737c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5F9D3B04387737C7,
        GROUP_NAME,
        "count_dotnet_title_absoluteepisode_d_d_5f9d3b04387737c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5f9d3b04387737c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5f9d3b04387737c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5f9d3b04387737c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5f9d3b04387737c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5f9d3b04387737c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5f9d3b04387737c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5f9d3b04387737c7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5f9d3b04387737c7)]
    #[bench::space_run(args = (8usize), setup = setup_native_5f9d3b04387737c7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5f9d3b04387737c7)]
    #[bench::alternating(args = (10usize), setup = setup_native_5f9d3b04387737c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5f9d3b04387737c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5f9d3b04387737c7)]
    fn native_5f9d3b04387737c7(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5f9d3b04387737c7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_049079145cb8d2cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_049079145CB8D2CF,
        GROUP_NAME,
        "count_dotnet_title_absoluteepisode_d_d_049079145cb8d2cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_049079145cb8d2cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_049079145cb8d2cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_049079145cb8d2cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_049079145cb8d2cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_049079145cb8d2cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_049079145cb8d2cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_049079145cb8d2cf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_049079145cb8d2cf)]
    #[bench::space_run(args = (8usize), setup = setup_native_049079145cb8d2cf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_049079145cb8d2cf)]
    #[bench::alternating(args = (10usize), setup = setup_native_049079145cb8d2cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_049079145cb8d2cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_049079145cb8d2cf)]
    fn native_049079145cb8d2cf(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_049079145cb8d2cf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f5eef05deb4371e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F5EEF05DEB4371E8,
        GROUP_NAME,
        "count_dotnet_title_s_season_d_f5eef05deb4371e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f5eef05deb4371e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f5eef05deb4371e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f5eef05deb4371e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f5eef05deb4371e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f5eef05deb4371e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f5eef05deb4371e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f5eef05deb4371e8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f5eef05deb4371e8)]
    #[bench::space_run(args = (8usize), setup = setup_native_f5eef05deb4371e8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f5eef05deb4371e8)]
    #[bench::alternating(args = (10usize), setup = setup_native_f5eef05deb4371e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f5eef05deb4371e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f5eef05deb4371e8)]
    fn native_f5eef05deb4371e8(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f5eef05deb4371e8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5a6f1bf619cc35e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5A6F1BF619CC35E2,
        GROUP_NAME,
        "count_dotnet_title_s_season_d_5a6f1bf619cc35e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5a6f1bf619cc35e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5a6f1bf619cc35e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5a6f1bf619cc35e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5a6f1bf619cc35e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5a6f1bf619cc35e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5a6f1bf619cc35e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5a6f1bf619cc35e2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5a6f1bf619cc35e2)]
    #[bench::space_run(args = (8usize), setup = setup_native_5a6f1bf619cc35e2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5a6f1bf619cc35e2)]
    #[bench::alternating(args = (10usize), setup = setup_native_5a6f1bf619cc35e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5a6f1bf619cc35e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5a6f1bf619cc35e2)]
    fn native_5a6f1bf619cc35e2(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5a6f1bf619cc35e2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6078bcf9c067efa4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6078BCF9C067EFA4,
        GROUP_NAME,
        "count_dotnet_title_u4e00_u9fcc_title_6078bcf9c067efa4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6078bcf9c067efa4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6078bcf9c067efa4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6078bcf9c067efa4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6078bcf9c067efa4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6078bcf9c067efa4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6078bcf9c067efa4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6078bcf9c067efa4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6078bcf9c067efa4)]
    #[bench::space_run(args = (8usize), setup = setup_native_6078bcf9c067efa4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6078bcf9c067efa4)]
    #[bench::alternating(args = (10usize), setup = setup_native_6078bcf9c067efa4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6078bcf9c067efa4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6078bcf9c067efa4)]
    fn native_6078bcf9c067efa4(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6078bcf9c067efa4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_139985457357dff3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_139985457357DFF3,
        GROUP_NAME,
        "count_dotnet_title_b_0_d_139985457357dff3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_139985457357dff3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_139985457357dff3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_139985457357dff3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_139985457357dff3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_139985457357dff3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_139985457357dff3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_139985457357dff3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_139985457357dff3)]
    #[bench::space_run(args = (8usize), setup = setup_native_139985457357dff3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_139985457357dff3)]
    #[bench::alternating(args = (10usize), setup = setup_native_139985457357dff3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_139985457357dff3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_139985457357dff3)]
    fn native_139985457357dff3(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_139985457357dff3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3dbc330a4e4ccd59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3DBC330A4E4CCD59,
        GROUP_NAME,
        "count_dotnet_0_9a_z_a_3dbc330a4e4ccd59"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3dbc330a4e4ccd59)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3dbc330a4e4ccd59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3dbc330a4e4ccd59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3dbc330a4e4ccd59)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3dbc330a4e4ccd59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3dbc330a4e4ccd59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3dbc330a4e4ccd59)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3dbc330a4e4ccd59)]
    #[bench::space_run(args = (8usize), setup = setup_native_3dbc330a4e4ccd59)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3dbc330a4e4ccd59)]
    #[bench::alternating(args = (10usize), setup = setup_native_3dbc330a4e4ccd59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3dbc330a4e4ccd59)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3dbc330a4e4ccd59)]
    fn native_3dbc330a4e4ccd59(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3dbc330a4e4ccd59"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c1b8df51341a7dc6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C1B8DF51341A7DC6,
        GROUP_NAME,
        "count_dotnet_ex_episode_d_d_c1b8df51341a7dc6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c1b8df51341a7dc6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c1b8df51341a7dc6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c1b8df51341a7dc6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c1b8df51341a7dc6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c1b8df51341a7dc6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c1b8df51341a7dc6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c1b8df51341a7dc6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c1b8df51341a7dc6)]
    #[bench::space_run(args = (8usize), setup = setup_native_c1b8df51341a7dc6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c1b8df51341a7dc6)]
    #[bench::alternating(args = (10usize), setup = setup_native_c1b8df51341a7dc6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c1b8df51341a7dc6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c1b8df51341a7dc6)]
    fn native_c1b8df51341a7dc6(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c1b8df51341a7dc6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1f88b1e524f52477(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1F88B1E524F52477,
        GROUP_NAME,
        "count_dotnet_root_logs_web_blobchangefeed_1f88b1e524f52477"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1f88b1e524f52477)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1f88b1e524f52477)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1f88b1e524f52477)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1f88b1e524f52477)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1f88b1e524f52477)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1f88b1e524f52477)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1f88b1e524f52477)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1f88b1e524f52477)]
    #[bench::space_run(args = (8usize), setup = setup_native_1f88b1e524f52477)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1f88b1e524f52477)]
    #[bench::alternating(args = (10usize), setup = setup_native_1f88b1e524f52477)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1f88b1e524f52477)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1f88b1e524f52477)]
    fn native_1f88b1e524f52477(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1f88b1e524f52477"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a7b0c55a7fbd39c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A7B0C55A7FBD39C7,
        GROUP_NAME,
        "count_dotnet_subgroup_title_b_0_a7b0c55a7fbd39c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a7b0c55a7fbd39c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a7b0c55a7fbd39c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a7b0c55a7fbd39c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a7b0c55a7fbd39c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a7b0c55a7fbd39c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a7b0c55a7fbd39c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a7b0c55a7fbd39c7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a7b0c55a7fbd39c7)]
    #[bench::space_run(args = (8usize), setup = setup_native_a7b0c55a7fbd39c7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a7b0c55a7fbd39c7)]
    #[bench::alternating(args = (10usize), setup = setup_native_a7b0c55a7fbd39c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a7b0c55a7fbd39c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a7b0c55a7fbd39c7)]
    fn native_a7b0c55a7fbd39c7(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a7b0c55a7fbd39c7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5751202e631086dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5751202E631086DD,
        GROUP_NAME,
        "count_dotnet_subgroup_title_b_0_5751202e631086dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5751202e631086dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5751202e631086dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5751202e631086dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5751202e631086dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5751202e631086dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5751202e631086dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5751202e631086dd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5751202e631086dd)]
    #[bench::space_run(args = (8usize), setup = setup_native_5751202e631086dd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5751202e631086dd)]
    #[bench::alternating(args = (10usize), setup = setup_native_5751202e631086dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5751202e631086dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5751202e631086dd)]
    fn native_5751202e631086dd(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5751202e631086dd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b26b2059d8607a27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B26B2059D8607A27,
        GROUP_NAME,
        "count_dotnet_subgroup_title_s_season_b26b2059d8607a27"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b26b2059d8607a27)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b26b2059d8607a27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b26b2059d8607a27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b26b2059d8607a27)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b26b2059d8607a27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b26b2059d8607a27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b26b2059d8607a27)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b26b2059d8607a27)]
    #[bench::space_run(args = (8usize), setup = setup_native_b26b2059d8607a27)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b26b2059d8607a27)]
    #[bench::alternating(args = (10usize), setup = setup_native_b26b2059d8607a27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b26b2059d8607a27)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b26b2059d8607a27)]
    fn native_b26b2059d8607a27(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b26b2059d8607a27"
        );
        std::hint::black_box(result)
    }
    fn setup_native_acc257f092d61345(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ACC257F092D61345,
        GROUP_NAME,
        "count_dotnet_subgroup_title_b_0_acc257f092d61345"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_acc257f092d61345)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_acc257f092d61345)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_acc257f092d61345)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_acc257f092d61345)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_acc257f092d61345)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_acc257f092d61345)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_acc257f092d61345)]
    #[bench::zero_run(args = (7usize), setup = setup_native_acc257f092d61345)]
    #[bench::space_run(args = (8usize), setup = setup_native_acc257f092d61345)]
    #[bench::newline_run(args = (9usize), setup = setup_native_acc257f092d61345)]
    #[bench::alternating(args = (10usize), setup = setup_native_acc257f092d61345)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_acc257f092d61345)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_acc257f092d61345)]
    fn native_acc257f092d61345(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_acc257f092d61345"
        );
        std::hint::black_box(result)
    }
    fn setup_native_42a0656e26bc5300(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_42A0656E26BC5300,
        GROUP_NAME,
        "count_dotnet_subgroup_title_b_0_42a0656e26bc5300"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_42a0656e26bc5300)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_42a0656e26bc5300)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_42a0656e26bc5300)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_42a0656e26bc5300)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_42a0656e26bc5300)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_42a0656e26bc5300)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_42a0656e26bc5300)]
    #[bench::zero_run(args = (7usize), setup = setup_native_42a0656e26bc5300)]
    #[bench::space_run(args = (8usize), setup = setup_native_42a0656e26bc5300)]
    #[bench::newline_run(args = (9usize), setup = setup_native_42a0656e26bc5300)]
    #[bench::alternating(args = (10usize), setup = setup_native_42a0656e26bc5300)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_42a0656e26bc5300)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_42a0656e26bc5300)]
    fn native_42a0656e26bc5300(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_42a0656e26bc5300"
        );
        std::hint::black_box(result)
    }
    fn setup_native_611c6969ba96a907(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_611C6969BA96A907,
        GROUP_NAME,
        "count_dotnet_subgroup_title_b_0_611c6969ba96a907"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_611c6969ba96a907)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_611c6969ba96a907)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_611c6969ba96a907)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_611c6969ba96a907)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_611c6969ba96a907)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_611c6969ba96a907)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_611c6969ba96a907)]
    #[bench::zero_run(args = (7usize), setup = setup_native_611c6969ba96a907)]
    #[bench::space_run(args = (8usize), setup = setup_native_611c6969ba96a907)]
    #[bench::newline_run(args = (9usize), setup = setup_native_611c6969ba96a907)]
    #[bench::alternating(args = (10usize), setup = setup_native_611c6969ba96a907)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_611c6969ba96a907)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_611c6969ba96a907)]
    fn native_611c6969ba96a907(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_611c6969ba96a907"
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
                criterion::BenchmarkId::new(NATIVE_0767BDCD6D37149C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0767bdcd6d37149c(regime);
                    bencher.iter(|| native_0767bdcd6d37149c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_92EC73B3C07C8EC8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_92ec73b3c07c8ec8(regime);
                    bencher.iter(|| native_92ec73b3c07c8ec8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_260C5CB5B3639C31.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_260c5cb5b3639c31(regime);
                    bencher.iter(|| native_260c5cb5b3639c31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FE44813197200018.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fe44813197200018(regime);
                    bencher.iter(|| native_fe44813197200018(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9947E83F42C7F76F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9947e83f42c7f76f(regime);
                    bencher.iter(|| native_9947e83f42c7f76f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E1D8608F7DC82CA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e1d8608f7dc82ca5(regime);
                    bencher.iter(|| native_e1d8608f7dc82ca5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D3780BA4A98ADE26.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d3780ba4a98ade26(regime);
                    bencher.iter(|| native_d3780ba4a98ade26(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9A245357811898B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9a245357811898b8(regime);
                    bencher.iter(|| native_9a245357811898b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CFF98727FD643134.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cff98727fd643134(regime);
                    bencher.iter(|| native_cff98727fd643134(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C9D4E1CBC6E2D1F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c9d4e1cbc6e2d1f2(regime);
                    bencher.iter(|| native_c9d4e1cbc6e2d1f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BD310F05812510EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bd310f05812510ee(regime);
                    bencher.iter(|| native_bd310f05812510ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B65914021AA882B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b65914021aa882b8(regime);
                    bencher.iter(|| native_b65914021aa882b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_830E0DAA3E641FBF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_830e0daa3e641fbf(regime);
                    bencher.iter(|| native_830e0daa3e641fbf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_39C60FB7DDEB6940.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_39c60fb7ddeb6940(regime);
                    bencher.iter(|| native_39c60fb7ddeb6940(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AFB2433C24CB309C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_afb2433c24cb309c(regime);
                    bencher.iter(|| native_afb2433c24cb309c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A91900B0199DF685.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a91900b0199df685(regime);
                    bencher.iter(|| native_a91900b0199df685(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5F9D3B04387737C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5f9d3b04387737c7(regime);
                    bencher.iter(|| native_5f9d3b04387737c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_049079145CB8D2CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_049079145cb8d2cf(regime);
                    bencher.iter(|| native_049079145cb8d2cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F5EEF05DEB4371E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f5eef05deb4371e8(regime);
                    bencher.iter(|| native_f5eef05deb4371e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5A6F1BF619CC35E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5a6f1bf619cc35e2(regime);
                    bencher.iter(|| native_5a6f1bf619cc35e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6078BCF9C067EFA4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6078bcf9c067efa4(regime);
                    bencher.iter(|| native_6078bcf9c067efa4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_139985457357DFF3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_139985457357dff3(regime);
                    bencher.iter(|| native_139985457357dff3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3DBC330A4E4CCD59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3dbc330a4e4ccd59(regime);
                    bencher.iter(|| native_3dbc330a4e4ccd59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C1B8DF51341A7DC6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c1b8df51341a7dc6(regime);
                    bencher.iter(|| native_c1b8df51341a7dc6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1F88B1E524F52477.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1f88b1e524f52477(regime);
                    bencher.iter(|| native_1f88b1e524f52477(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A7B0C55A7FBD39C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a7b0c55a7fbd39c7(regime);
                    bencher.iter(|| native_a7b0c55a7fbd39c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5751202E631086DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5751202e631086dd(regime);
                    bencher.iter(|| native_5751202e631086dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B26B2059D8607A27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b26b2059d8607a27(regime);
                    bencher.iter(|| native_b26b2059d8607a27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ACC257F092D61345.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_acc257f092d61345(regime);
                    bencher.iter(|| native_acc257f092d61345(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_42A0656E26BC5300.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_42a0656e26bc5300(regime);
                    bencher.iter(|| native_42a0656e26bc5300(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_611C6969BA96A907.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_611c6969ba96a907(regime);
                    bencher.iter(|| native_611c6969ba96a907(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_0767BDCD6D37149C , NATIVE_92EC73B3C07C8EC8 , NATIVE_260C5CB5B3639C31 , NATIVE_FE44813197200018 , NATIVE_9947E83F42C7F76F , NATIVE_E1D8608F7DC82CA5 , NATIVE_D3780BA4A98ADE26 , NATIVE_9A245357811898B8 , NATIVE_CFF98727FD643134 , NATIVE_C9D4E1CBC6E2D1F2 , NATIVE_BD310F05812510EE , NATIVE_B65914021AA882B8 , NATIVE_830E0DAA3E641FBF , NATIVE_39C60FB7DDEB6940 , NATIVE_AFB2433C24CB309C , NATIVE_A91900B0199DF685 , NATIVE_5F9D3B04387737C7 , NATIVE_049079145CB8D2CF , NATIVE_F5EEF05DEB4371E8 , NATIVE_5A6F1BF619CC35E2 , NATIVE_6078BCF9C067EFA4 , NATIVE_139985457357DFF3 , NATIVE_3DBC330A4E4CCD59 , NATIVE_C1B8DF51341A7DC6 , NATIVE_1F88B1E524F52477 , NATIVE_A7B0C55A7FBD39C7 , NATIVE_5751202E631086DD , NATIVE_B26B2059D8607A27 , NATIVE_ACC257F092D61345 , NATIVE_42A0656E26BC5300 , NATIVE_611C6969BA96A907] , } , } ,);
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
