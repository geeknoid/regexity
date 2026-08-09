//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_lookbehind_003";
regexity::regex!(
    Native0,
    "^(?:\\[(?<subgroup>.+?)\\][-_. ]?)(?<title>.+?)[-_. ]+?(?:Episode)(?:[-_. ]+(?<absoluteepisode>(?<!\\d+)\\d{2,3}(\\.\\d{1,2})?(?!\\d+)))+.*?(?<hash>[(\\[]\\w{8}[)\\]])?$",
    dialect = DotNet
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "^(?:\\[(?<subgroup>.+?)\\][-_. ]?)?(?<title>.+?)(?:(?:[-_\\W](?<![()\\[!]))+(?<absoluteepisode>(?<!\\d+)\\d{2,3}(\\.\\d{1,2})?(?!\\d+|[ip])))+.*?(?<hash>[(\\[]\\w{8}[)\\]])?$",
    dialect = DotNet
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "^(?:\\[(?<subgroup>.+?)\\][-_. ]?)?(?<title>.+?)(?:[-_. ]+(?<absoluteepisode>(?<!\\d+)\\d{2,4}(\\.\\d{1,2})?(?!\\d+|[ip])))+.*?(?<hash>[(\\[]\\w{8}[)\\]])?$",
    dialect = DotNet
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "^(?:\\[(?<subgroup>.+?)\\][-_. ]?)?(?<title>.+?)(?:[-_. ]\\[)(?:(?:-?)(?<absoluteepisode>(?<!\\d+)\\d{2,3}(\\.\\d{1,2})?(?!\\d+|[ip])))+(?:\\][-_. ]).*?(?<hash>[(\\[]\\w{8}[)\\]])?$",
    dialect = DotNet
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "^(?:\\[(?<subgroup>.+?)\\][-_. ]?)?(?<title>.+?)(?:_|\\s|\\.)+(?:e|ep)(?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?)-(?<absoluteepisode>(?<!\\d+)\\d{1,2}(\\.\\d{1,2})?(?!\\d+|-)).*?(?<hash>[(\\[]\\w{8}[)\\]])?$",
    dialect = DotNet
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "^(?:\\[(?<subgroup>.+?)\\][-_. ]?)?(?<title>.+?)[-_. ]+(?:Episode|Episodio)(?:[-_. ]+(?<absoluteepisode>(?<!\\d+)\\d{2,4}(\\.\\d{1,2})?(?!\\d+|[ip])))+.*?(?<hash>[(\\[]\\w{8}[)\\]])?$",
    dialect = DotNet
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "^(?:\\[(?<subgroup>.+?)\\][-_. ]?)?(?<title>.+?)[_. ]+(?<absoluteepisode>(?<!\\d+)\\d{1,2}(\\.\\d{1,2})?(?!\\d+))-(?<absoluteepisode>(?<!\\d+)\\d{1,2}(\\.\\d{1,2})?(?!\\d+|-)).*?(?<hash>[(\\[]\\w{8}[)\\]])?$",
    dialect = DotNet
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "^(?:Season(?:_|-|\\s|\\.)(?<season>(?<!\\d+)\\d{1,2}(?!\\d+)))(?:_|-|\\s|\\.)(?<episode>(?<!\\d+)\\d{1,2}(?!\\d+))",
    dialect = DotNet
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "^(?:S?(?<season>(?<!\\d+)(?:\\d{1,2}|\\d{4})(?!\\d+))(?:(?:[-_ ]?[ex])(?<episode>\\d{2,3}(?!\\d+))))",
    dialect = DotNet
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "^(?:S?(?<season>(?<!\\d+)(?:\\d{1,2}|\\d{4})(?!\\d+))(?:(?:[-_ ]?[ex])(?<episode>\\d{1}(?!\\d+))))",
    dialect = DotNet
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "^(?:S?(?<season>(?<!\\d+)(?:\\d{1,2}|\\d{4})(?!\\d+))(?:(?:[-_]|[ex]){1,2}(?<episode>\\d{2,3}(?!\\d+))){2,})",
    dialect = DotNet
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "^(?:S?(?<season>(?<!\\d+)\\d{1,2}(?!\\d+))(?:(?:\\-|[ex]|\\W[ex]|_){1,2}(?<episode>\\d{4}(?!\\d+|i|p)))+)(\\W+|_|$)(?!\\\\)",
    dialect = DotNet
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "^(?:S|Season|Saison|Series|Stagione)[-_. ]*(?<season>(?<!\\d+)\\d{1,4}(?!\\d+))(?:[_. ]+(?!\\d+)|$)",
    dialect = DotNet
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "^(?<title>(?![(\\[]).+?)?(?:(?:[-_\\W](?<![)!]))*(?<year>(1(8|9)|20)\\d{2}(?!p|i|\\d+|\\W\\d+)))+(\\W+|_|$)(?!\\\\)",
    dialect = DotNet
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "^(?<title>(?![(\\[]).+?)?(?:(?:[-_\\W](?<![)\\[!]))*(?<year>(1(8|9)|20)\\d{2}(?!p|i|(1(8|9)|20)\\d{2}|\\]|\\W(1(8|9)|20)\\d{2})))+(\\W+|_|$)(?!\\\\)",
    dialect = DotNet
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "^(?<title>.*?)(?:(?:[-_\\W](?<![()\\[!]))+S?(?<season>(?<!\\d+)\\d{1,2}(?!\\d+))(?:(?:\\-|[ex]){1,2}(?<episode>\\d{1}))+)+(\\W+|_|$)(?!\\\\)",
    dialect = DotNet
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Native16,
    "^(?<title>.*?)[ ._]\\(S(?<season>(?<!\\d+)\\d{1,2}(?!\\d+))(?:\\W|_)?E?[ ._]?(?<episode>(?<!\\d+)\\d{1,2}(?!\\d+))(?:-(?<episode>(?<!\\d+)\\d{1,2}(?!\\d+)))?\\)(?:[ ._]\\/[ ._])(?<title>.*?)[ ._]\\(",
    dialect = DotNet
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Native17,
    "^(?<title>.+?)(?:(?:[-_. ]+?Temporada.+?|\\[.+?\\])\\[Cap)(?:[-_. ]+(?<season>(?<!\\d+)\\d{1,2})(?<episode>(?<!e|x)(?:[1-9][0-9]|[0][1-9])))+(?:\\])",
    dialect = DotNet
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Native18,
    "^(?<title>.+?)(?:(?:[-_\\W](?<![()\\[!]))+(?<season>(?<!\\d+)(?:\\d{1,2}|\\d{4})(?!\\d+))(?:x{1,2}(?<episode>\\d{1,3}(?!\\d+)))+){2,}",
    dialect = DotNet
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Native19,
    "^(?<title>.+?)(?:(?:[-_\\W](?<![()\\[!]))+(?<season>(?<!\\d+)(?:\\d{4})(?!\\d+))(?:x|\\Wx){1,2}(?<episode>\\d{2,4}(?!\\d+))(?:(?:\\-|x|\\Wx|_){1,2}(?<episode>\\d{2,3}(?!\\d+)))*)\\W?(?!\\\\)",
    dialect = DotNet
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Native20,
    "^(?<title>.+?)(?:(?:[-_\\W](?<![()\\[!]))+S(?<season>(?<!\\d+)(?:\\d{1,2}|\\d{4})(?!\\d+))(?:(?:e|[-_. ]e){1,2}(?<episode>\\d{1,3}(?!\\d+)))+){2,}",
    dialect = DotNet
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Native21,
    "^(?<title>.+?)(?:(?:[-_\\W](?<![()\\[!]))+S(?<season>(?<!\\d+)(?:\\d{4})(?!\\d+))(?:e|\\We|_){1,2}(?<episode>\\d{2,4}(?!\\d+))(?:(?:\\-|e|\\We|_){1,2}(?<episode>\\d{2,3}(?!\\d+)))*)\\W?(?!\\\\)",
    dialect = DotNet
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Native22,
    "^(?<title>.+?)(?:(?:[-_\\W](?<![()\\[!]))+S?(?<season>(?<!\\d+)(?:\\d{1,2})(?!\\d+))(?:[ex]|\\W[ex]){1,2}(?<episode>\\d{2,3}(?!\\d+))(?:(?:\\-|[ex]|\\W[ex]|_){1,2}(?<episode>\\d{2,3}(?!\\d+)))*)(?:[-_. ]|$)",
    dialect = DotNet
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "^(?<title>.+?)(?:(?:[-_\\W](?<![()\\[!]))+S?(?<season>(?<!\\d+)(?:\\d{1,2})(?!\\d+))(?:[ex]|\\W[ex]|_){1,2}(?<episode>\\d{2,3}(?!\\d+))(?:(?:\\-|[ex]|\\W[ex]|_){1,2}(?<episode>\\d{2,3}(?!\\d+)))+).+?(?:\\[.+?\\])(?!\\\\)",
    dialect = DotNet
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Native24,
    "^(?<title>.+?)(?:(?:[-_\\W](?<![()\\[!]))+S?(?<season>(?<!\\d+)(?:\\d{1,2})(?!\\d+))(?:[ex]|\\W[ex]|_){1,2}(?<episode>\\d{2,3}(?!\\d+|(?:[ex]|\\W[ex]|_|-){1,2}\\d+))(?<special>\\.5[ .]\\[SP\\]))",
    dialect = DotNet
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Native25,
    "^(?<title>.+?)(?:(?:[-_\\W](?<![()\\[!]))+S?(?<season>(?<!\\d+)(?:\\d{1,2})(?!\\d+))(?:[ex]|\\W[ex]|_){1,2}(?<episode>\\d{2,3}(?!\\d+|(?:[ex]|\\W[ex]|_|-){1,2}\\d+))).+?(?:\\[.+?\\])(?!\\\\)",
    dialect = DotNet
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Native26,
    "^(?<title>.+?)(?:(?:[-_\\W](?<![()\\[!]))+S?(?<season>(?<!\\d+)(?:\\d{3})(?!\\d+))(?:[ex]|\\W[ex]){1,2}(?<episode>\\d{2,3}(?!\\d+))(?:(?:\\-|[ex]|\\W[ex]|_){1,2}(?<episode>\\d{2,3}(?!\\d+)))*)(?:[-_. ]|$)",
    dialect = DotNet
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Native27,
    "^(?<title>.+?)(?:(?:[-_\\W](?<![()\\[!]|\\d{1,2}-))+S?(?<season>(?<!\\d+)\\d{1,2}(?!\\d+))(?:(?:\\-|[ex]|\\W[ex]|_){1,2}(?<episode>\\d{4}(?!\\d+|i|p)))+)\\W?(?!\\\\)",
    dialect = DotNet
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Native28,
    "^(?<title>.+?)(?:[-_\\W](?<![()\\[!]))+(?:S?(?<season>(?<!\\d+)\\d{1,2}(?!\\d+))(?:(?:[ex]|\\W[ex]|-){1,2}(?<episode>(?<!\\d+)\\d{2}(?!\\d+)))+)[-_. (]+?(?:[-_. ]?(?<absoluteepisode>(?<!\\d+)\\d{3}(\\.\\d{1,2})?(?!\\d+|[pi])))+.+?\\[(?<subgroup>.+?)\\](?:$|\\.mkv)",
    dialect = DotNet
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Native29,
    "^(?<title>.+?)(?:[-_\\W](?<![()\\[!]))+S(?<season>(?<!\\d+)(?:\\d{1,2})(?!\\d+))E(?<episode>\\d{1,2}(?!\\d+))(?:-(?<episode>\\d{1,2}(?!\\d+)))+(?:[-_. ]|$)",
    dialect = DotNet
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Native30,
    "^(?<title>.+?)(?:[-_\\W](?<![()\\[!]))+S(?<season>(?<!\\d+)(?:\\d{1,2})(?!\\d+))E(?<episode>\\d{2,3}(?!\\d+))(?:-(?<episode>\\d{2,3}(?!\\d+)))+(?:[-_. ]|$)",
    dialect = DotNet
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Native31,
    "^(?<title>.+?)(?:[-_\\W](?<![()\\[!]))+S(?<season>(?<!\\d+)(?:\\d{2})(?!\\d+))(?:\\.)(?<episode>\\d{2,3}(?!\\d+))(?:[-_. ]|$)",
    dialect = DotNet
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 9199usize,
        id: "e51b13e35a5194ae",
        pattern: "^(?:\\[(?<subgroup>.+?)\\][-_. ]?)(?<title>.+?)[-_. ]+?(?:Episode)(?:[-_. ]+(?<absoluteepisode>(?<!\\d+)\\d{2,3}(\\.\\d{1,2})?(?!\\d+)))+.*?(?<hash>[(\\[]\\w{8}[)\\]])?$",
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
            "regex parse error:\n    ^(?:\\[(?<subgroup>.+?)\\][-_. ]?)(?<title>.+?)[-_. ]+?(?:Episode)(?:[-_. ]+(?<absoluteepisode>(?<!\\d+)\\d{2,3}(\\.\\d{1,2})?(?!\\d+)))+.*?(?<hash>[(\\[]\\w{8}[)\\]])?$\n                                                                                                 ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 9203usize,
        id: "34af9a0f466fc5ba",
        pattern: "^(?:\\[(?<subgroup>.+?)\\][-_. ]?)?(?<title>.+?)(?:(?:[-_\\W](?<![()\\[!]))+(?<absoluteepisode>(?<!\\d+)\\d{2,3}(\\.\\d{1,2})?(?!\\d+|[ip])))+.*?(?<hash>[(\\[]\\w{8}[)\\]])?$",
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
            "regex parse error:\n    ^(?:\\[(?<subgroup>.+?)\\][-_. ]?)?(?<title>.+?)(?:(?:[-_\\W](?<![()\\[!]))+(?<absoluteepisode>(?<!\\d+)\\d{2,3}(\\.\\d{1,2})?(?!\\d+|[ip])))+.*?(?<hash>[(\\[]\\w{8}[)\\]])?$\n                                                              ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 9206usize,
        id: "3fb35cf8cdf26a06",
        pattern: "^(?:\\[(?<subgroup>.+?)\\][-_. ]?)?(?<title>.+?)(?:[-_. ]+(?<absoluteepisode>(?<!\\d+)\\d{2,4}(\\.\\d{1,2})?(?!\\d+|[ip])))+.*?(?<hash>[(\\[]\\w{8}[)\\]])?$",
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
            "regex parse error:\n    ^(?:\\[(?<subgroup>.+?)\\][-_. ]?)?(?<title>.+?)(?:[-_. ]+(?<absoluteepisode>(?<!\\d+)\\d{2,4}(\\.\\d{1,2})?(?!\\d+|[ip])))+.*?(?<hash>[(\\[]\\w{8}[)\\]])?$\n                                                                               ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 9207usize,
        id: "ac4db92b6b7ff762",
        pattern: "^(?:\\[(?<subgroup>.+?)\\][-_. ]?)?(?<title>.+?)(?:[-_. ]\\[)(?:(?:-?)(?<absoluteepisode>(?<!\\d+)\\d{2,3}(\\.\\d{1,2})?(?!\\d+|[ip])))+(?:\\][-_. ]).*?(?<hash>[(\\[]\\w{8}[)\\]])?$",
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
            "regex parse error:\n    ^(?:\\[(?<subgroup>.+?)\\][-_. ]?)?(?<title>.+?)(?:[-_. ]\\[)(?:(?:-?)(?<absoluteepisode>(?<!\\d+)\\d{2,3}(\\.\\d{1,2})?(?!\\d+|[ip])))+(?:\\][-_. ]).*?(?<hash>[(\\[]\\w{8}[)\\]])?$\n                                                                                          ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 9208usize,
        id: "a1c6be1776d530df",
        pattern: "^(?:\\[(?<subgroup>.+?)\\][-_. ]?)?(?<title>.+?)(?:_|\\s|\\.)+(?:e|ep)(?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?)-(?<absoluteepisode>(?<!\\d+)\\d{1,2}(\\.\\d{1,2})?(?!\\d+|-)).*?(?<hash>[(\\[]\\w{8}[)\\]])?$",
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
            "regex parse error:\n    ^(?:\\[(?<subgroup>.+?)\\][-_. ]?)?(?<title>.+?)(?:_|\\s|\\.)+(?:e|ep)(?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?)-(?<absoluteepisode>(?<!\\d+)\\d{1,2}(\\.\\d{1,2})?(?!\\d+|-)).*?(?<hash>[(\\[]\\w{8}[)\\]])?$\n                                                                         ^^^^^^^^^^^^^^^                         ^^^^^^^^^^^^^^^\nerror: duplicate capture group name",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 9209usize,
        id: "e3c08f61f73db792",
        pattern: "^(?:\\[(?<subgroup>.+?)\\][-_. ]?)?(?<title>.+?)[-_. ]+(?:Episode|Episodio)(?:[-_. ]+(?<absoluteepisode>(?<!\\d+)\\d{2,4}(\\.\\d{1,2})?(?!\\d+|[ip])))+.*?(?<hash>[(\\[]\\w{8}[)\\]])?$",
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
            "regex parse error:\n    ^(?:\\[(?<subgroup>.+?)\\][-_. ]?)?(?<title>.+?)[-_. ]+(?:Episode|Episodio)(?:[-_. ]+(?<absoluteepisode>(?<!\\d+)\\d{2,4}(\\.\\d{1,2})?(?!\\d+|[ip])))+.*?(?<hash>[(\\[]\\w{8}[)\\]])?$\n                                                                                                          ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 9211usize,
        id: "b79a8f8d502e72f4",
        pattern: "^(?:\\[(?<subgroup>.+?)\\][-_. ]?)?(?<title>.+?)[_. ]+(?<absoluteepisode>(?<!\\d+)\\d{1,2}(\\.\\d{1,2})?(?!\\d+))-(?<absoluteepisode>(?<!\\d+)\\d{1,2}(\\.\\d{1,2})?(?!\\d+|-)).*?(?<hash>[(\\[]\\w{8}[)\\]])?$",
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
            "regex parse error:\n    ^(?:\\[(?<subgroup>.+?)\\][-_. ]?)?(?<title>.+?)[_. ]+(?<absoluteepisode>(?<!\\d+)\\d{1,2}(\\.\\d{1,2})?(?!\\d+))-(?<absoluteepisode>(?<!\\d+)\\d{1,2}(\\.\\d{1,2})?(?!\\d+|-)).*?(?<hash>[(\\[]\\w{8}[)\\]])?$\n                                                                           ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 9122usize,
        id: "e067a354546352e2",
        pattern: "^(?:Season(?:_|-|\\s|\\.)(?<season>(?<!\\d+)\\d{1,2}(?!\\d+)))(?:_|-|\\s|\\.)(?<episode>(?<!\\d+)\\d{1,2}(?!\\d+))",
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
            "regex parse error:\n    ^(?:Season(?:_|-|\\s|\\.)(?<season>(?<!\\d+)\\d{1,2}(?!\\d+)))(?:_|-|\\s|\\.)(?<episode>(?<!\\d+)\\d{1,2}(?!\\d+))\n                                     ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 9118usize,
        id: "8983825933dd9097",
        pattern: "^(?:S?(?<season>(?<!\\d+)(?:\\d{1,2}|\\d{4})(?!\\d+))(?:(?:[-_ ]?[ex])(?<episode>\\d{2,3}(?!\\d+))))",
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
            "regex parse error:\n    ^(?:S?(?<season>(?<!\\d+)(?:\\d{1,2}|\\d{4})(?!\\d+))(?:(?:[-_ ]?[ex])(?<episode>\\d{2,3}(?!\\d+))))\n                    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 9117usize,
        id: "59eee327597be57b",
        pattern: "^(?:S?(?<season>(?<!\\d+)(?:\\d{1,2}|\\d{4})(?!\\d+))(?:(?:[-_ ]?[ex])(?<episode>\\d{1}(?!\\d+))))",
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
            "regex parse error:\n    ^(?:S?(?<season>(?<!\\d+)(?:\\d{1,2}|\\d{4})(?!\\d+))(?:(?:[-_ ]?[ex])(?<episode>\\d{1}(?!\\d+))))\n                    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 9119usize,
        id: "81689cbb2b859a39",
        pattern: "^(?:S?(?<season>(?<!\\d+)(?:\\d{1,2}|\\d{4})(?!\\d+))(?:(?:[-_]|[ex]){1,2}(?<episode>\\d{2,3}(?!\\d+))){2,})",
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
            "regex parse error:\n    ^(?:S?(?<season>(?<!\\d+)(?:\\d{1,2}|\\d{4})(?!\\d+))(?:(?:[-_]|[ex]){1,2}(?<episode>\\d{2,3}(?!\\d+))){2,})\n                    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 9120usize,
        id: "5c95fd0bf4aff0af",
        pattern: "^(?:S?(?<season>(?<!\\d+)\\d{1,2}(?!\\d+))(?:(?:\\-|[ex]|\\W[ex]|_){1,2}(?<episode>\\d{4}(?!\\d+|i|p)))+)(\\W+|_|$)(?!\\\\)",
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
            "regex parse error:\n    ^(?:S?(?<season>(?<!\\d+)\\d{1,2}(?!\\d+))(?:(?:\\-|[ex]|\\W[ex]|_){1,2}(?<episode>\\d{4}(?!\\d+|i|p)))+)(\\W+|_|$)(?!\\\\)\n                    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 9125usize,
        id: "97c4cc1c95e6107d",
        pattern: "^(?:S|Season|Saison|Series|Stagione)[-_. ]*(?<season>(?<!\\d+)\\d{1,4}(?!\\d+))(?:[_. ]+(?!\\d+)|$)",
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
            "regex parse error:\n    ^(?:S|Season|Saison|Series|Stagione)[-_. ]*(?<season>(?<!\\d+)\\d{1,4}(?!\\d+))(?:[_. ]+(?!\\d+)|$)\n                                                         ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 9387usize,
        id: "3a8824f1e58ecc24",
        pattern: "^(?<title>(?![(\\[]).+?)?(?:(?:[-_\\W](?<![)!]))*(?<year>(1(8|9)|20)\\d{2}(?!p|i|\\d+|\\W\\d+)))+(\\W+|_|$)(?!\\\\)",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    ^(?<title>(?![(\\[]).+?)?(?:(?:[-_\\W](?<![)!]))*(?<year>(1(8|9)|20)\\d{2}(?!p|i|\\d+|\\W\\d+)))+(\\W+|_|$)(?!\\\\)\n              ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 9388usize,
        id: "2858c12697707646",
        pattern: "^(?<title>(?![(\\[]).+?)?(?:(?:[-_\\W](?<![)\\[!]))*(?<year>(1(8|9)|20)\\d{2}(?!p|i|(1(8|9)|20)\\d{2}|\\]|\\W(1(8|9)|20)\\d{2})))+(\\W+|_|$)(?!\\\\)",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    ^(?<title>(?![(\\[]).+?)?(?:(?:[-_\\W](?<![)\\[!]))*(?<year>(1(8|9)|20)\\d{2}(?!p|i|(1(8|9)|20)\\d{2}|\\]|\\W(1(8|9)|20)\\d{2})))+(\\W+|_|$)(?!\\\\)\n              ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 9389usize,
        id: "b796d68f9de646d4",
        pattern: "^(?<title>.*?)(?:(?:[-_\\W](?<![()\\[!]))+S?(?<season>(?<!\\d+)\\d{1,2}(?!\\d+))(?:(?:\\-|[ex]){1,2}(?<episode>\\d{1}))+)+(\\W+|_|$)(?!\\\\)",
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
            "regex parse error:\n    ^(?<title>.*?)(?:(?:[-_\\W](?<![()\\[!]))+S?(?<season>(?<!\\d+)\\d{1,2}(?!\\d+))(?:(?:\\-|[ex]){1,2}(?<episode>\\d{1}))+)+(\\W+|_|$)(?!\\\\)\n                              ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 9390usize,
        id: "7a96c615a8f01b9f",
        pattern: "^(?<title>.*?)[ ._]\\(S(?<season>(?<!\\d+)\\d{1,2}(?!\\d+))(?:\\W|_)?E?[ ._]?(?<episode>(?<!\\d+)\\d{1,2}(?!\\d+))(?:-(?<episode>(?<!\\d+)\\d{1,2}(?!\\d+)))?\\)(?:[ ._]\\/[ ._])(?<title>.*?)[ ._]\\(",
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
            "regex parse error:\n    ^(?<title>.*?)[ ._]\\(S(?<season>(?<!\\d+)\\d{1,2}(?!\\d+))(?:\\W|_)?E?[ ._]?(?<episode>(?<!\\d+)\\d{1,2}(?!\\d+))(?:-(?<episode>(?<!\\d+)\\d{1,2}(?!\\d+)))?\\)(?:[ ._]\\/[ ._])(?<title>.*?)[ ._]\\(\n                                    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 9391usize,
        id: "c8d01f6d7745bf07",
        pattern: "^(?<title>.+?)(?:(?:[-_. ]+?Temporada.+?|\\[.+?\\])\\[Cap)(?:[-_. ]+(?<season>(?<!\\d+)\\d{1,2})(?<episode>(?<!e|x)(?:[1-9][0-9]|[0][1-9])))+(?:\\])",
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
            "regex parse error:\n    ^(?<title>.+?)(?:(?:[-_. ]+?Temporada.+?|\\[.+?\\])\\[Cap)(?:[-_. ]+(?<season>(?<!\\d+)\\d{1,2})(?<episode>(?<!e|x)(?:[1-9][0-9]|[0][1-9])))+(?:\\])\n                                                                               ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 9392usize,
        id: "57c5f457a3149884",
        pattern: "^(?<title>.+?)(?:(?:[-_\\W](?<![()\\[!]))+(?<season>(?<!\\d+)(?:\\d{1,2}|\\d{4})(?!\\d+))(?:x{1,2}(?<episode>\\d{1,3}(?!\\d+)))+){2,}",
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
            "regex parse error:\n    ^(?<title>.+?)(?:(?:[-_\\W](?<![()\\[!]))+(?<season>(?<!\\d+)(?:\\d{1,2}|\\d{4})(?!\\d+))(?:x{1,2}(?<episode>\\d{1,3}(?!\\d+)))+){2,}\n                              ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 9393usize,
        id: "b02254468500c24a",
        pattern: "^(?<title>.+?)(?:(?:[-_\\W](?<![()\\[!]))+(?<season>(?<!\\d+)(?:\\d{4})(?!\\d+))(?:x|\\Wx){1,2}(?<episode>\\d{2,4}(?!\\d+))(?:(?:\\-|x|\\Wx|_){1,2}(?<episode>\\d{2,3}(?!\\d+)))*)\\W?(?!\\\\)",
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
            "regex parse error:\n    ^(?<title>.+?)(?:(?:[-_\\W](?<![()\\[!]))+(?<season>(?<!\\d+)(?:\\d{4})(?!\\d+))(?:x|\\Wx){1,2}(?<episode>\\d{2,4}(?!\\d+))(?:(?:\\-|x|\\Wx|_){1,2}(?<episode>\\d{2,3}(?!\\d+)))*)\\W?(?!\\\\)\n                              ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 9394usize,
        id: "906a5eabbe67c503",
        pattern: "^(?<title>.+?)(?:(?:[-_\\W](?<![()\\[!]))+S(?<season>(?<!\\d+)(?:\\d{1,2}|\\d{4})(?!\\d+))(?:(?:e|[-_. ]e){1,2}(?<episode>\\d{1,3}(?!\\d+)))+){2,}",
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
            "regex parse error:\n    ^(?<title>.+?)(?:(?:[-_\\W](?<![()\\[!]))+S(?<season>(?<!\\d+)(?:\\d{1,2}|\\d{4})(?!\\d+))(?:(?:e|[-_. ]e){1,2}(?<episode>\\d{1,3}(?!\\d+)))+){2,}\n                              ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 9395usize,
        id: "67c848293ab2b488",
        pattern: "^(?<title>.+?)(?:(?:[-_\\W](?<![()\\[!]))+S(?<season>(?<!\\d+)(?:\\d{4})(?!\\d+))(?:e|\\We|_){1,2}(?<episode>\\d{2,4}(?!\\d+))(?:(?:\\-|e|\\We|_){1,2}(?<episode>\\d{2,3}(?!\\d+)))*)\\W?(?!\\\\)",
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
            "regex parse error:\n    ^(?<title>.+?)(?:(?:[-_\\W](?<![()\\[!]))+S(?<season>(?<!\\d+)(?:\\d{4})(?!\\d+))(?:e|\\We|_){1,2}(?<episode>\\d{2,4}(?!\\d+))(?:(?:\\-|e|\\We|_){1,2}(?<episode>\\d{2,3}(?!\\d+)))*)\\W?(?!\\\\)\n                              ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 22usize,
        index: 9396usize,
        id: "c73081d6289c8427",
        pattern: "^(?<title>.+?)(?:(?:[-_\\W](?<![()\\[!]))+S?(?<season>(?<!\\d+)(?:\\d{1,2})(?!\\d+))(?:[ex]|\\W[ex]){1,2}(?<episode>\\d{2,3}(?!\\d+))(?:(?:\\-|[ex]|\\W[ex]|_){1,2}(?<episode>\\d{2,3}(?!\\d+)))*)(?:[-_. ]|$)",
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
            "regex parse error:\n    ^(?<title>.+?)(?:(?:[-_\\W](?<![()\\[!]))+S?(?<season>(?<!\\d+)(?:\\d{1,2})(?!\\d+))(?:[ex]|\\W[ex]){1,2}(?<episode>\\d{2,3}(?!\\d+))(?:(?:\\-|[ex]|\\W[ex]|_){1,2}(?<episode>\\d{2,3}(?!\\d+)))*)(?:[-_. ]|$)\n                              ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 23usize,
        index: 9397usize,
        id: "a4940b54ff281bb6",
        pattern: "^(?<title>.+?)(?:(?:[-_\\W](?<![()\\[!]))+S?(?<season>(?<!\\d+)(?:\\d{1,2})(?!\\d+))(?:[ex]|\\W[ex]|_){1,2}(?<episode>\\d{2,3}(?!\\d+))(?:(?:\\-|[ex]|\\W[ex]|_){1,2}(?<episode>\\d{2,3}(?!\\d+)))+).+?(?:\\[.+?\\])(?!\\\\)",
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
            "regex parse error:\n    ^(?<title>.+?)(?:(?:[-_\\W](?<![()\\[!]))+S?(?<season>(?<!\\d+)(?:\\d{1,2})(?!\\d+))(?:[ex]|\\W[ex]|_){1,2}(?<episode>\\d{2,3}(?!\\d+))(?:(?:\\-|[ex]|\\W[ex]|_){1,2}(?<episode>\\d{2,3}(?!\\d+)))+).+?(?:\\[.+?\\])(?!\\\\)\n                              ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 24usize,
        index: 9398usize,
        id: "0724b4d36c08925a",
        pattern: "^(?<title>.+?)(?:(?:[-_\\W](?<![()\\[!]))+S?(?<season>(?<!\\d+)(?:\\d{1,2})(?!\\d+))(?:[ex]|\\W[ex]|_){1,2}(?<episode>\\d{2,3}(?!\\d+|(?:[ex]|\\W[ex]|_|-){1,2}\\d+))(?<special>\\.5[ .]\\[SP\\]))",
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
            "regex parse error:\n    ^(?<title>.+?)(?:(?:[-_\\W](?<![()\\[!]))+S?(?<season>(?<!\\d+)(?:\\d{1,2})(?!\\d+))(?:[ex]|\\W[ex]|_){1,2}(?<episode>\\d{2,3}(?!\\d+|(?:[ex]|\\W[ex]|_|-){1,2}\\d+))(?<special>\\.5[ .]\\[SP\\]))\n                              ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 25usize,
        index: 9399usize,
        id: "21a882dcf437dc60",
        pattern: "^(?<title>.+?)(?:(?:[-_\\W](?<![()\\[!]))+S?(?<season>(?<!\\d+)(?:\\d{1,2})(?!\\d+))(?:[ex]|\\W[ex]|_){1,2}(?<episode>\\d{2,3}(?!\\d+|(?:[ex]|\\W[ex]|_|-){1,2}\\d+))).+?(?:\\[.+?\\])(?!\\\\)",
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
            "regex parse error:\n    ^(?<title>.+?)(?:(?:[-_\\W](?<![()\\[!]))+S?(?<season>(?<!\\d+)(?:\\d{1,2})(?!\\d+))(?:[ex]|\\W[ex]|_){1,2}(?<episode>\\d{2,3}(?!\\d+|(?:[ex]|\\W[ex]|_|-){1,2}\\d+))).+?(?:\\[.+?\\])(?!\\\\)\n                              ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 26usize,
        index: 9400usize,
        id: "4bcd2cf005209ae3",
        pattern: "^(?<title>.+?)(?:(?:[-_\\W](?<![()\\[!]))+S?(?<season>(?<!\\d+)(?:\\d{3})(?!\\d+))(?:[ex]|\\W[ex]){1,2}(?<episode>\\d{2,3}(?!\\d+))(?:(?:\\-|[ex]|\\W[ex]|_){1,2}(?<episode>\\d{2,3}(?!\\d+)))*)(?:[-_. ]|$)",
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
            "regex parse error:\n    ^(?<title>.+?)(?:(?:[-_\\W](?<![()\\[!]))+S?(?<season>(?<!\\d+)(?:\\d{3})(?!\\d+))(?:[ex]|\\W[ex]){1,2}(?<episode>\\d{2,3}(?!\\d+))(?:(?:\\-|[ex]|\\W[ex]|_){1,2}(?<episode>\\d{2,3}(?!\\d+)))*)(?:[-_. ]|$)\n                              ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 27usize,
        index: 9401usize,
        id: "59d1371e45fd106b",
        pattern: "^(?<title>.+?)(?:(?:[-_\\W](?<![()\\[!]|\\d{1,2}-))+S?(?<season>(?<!\\d+)\\d{1,2}(?!\\d+))(?:(?:\\-|[ex]|\\W[ex]|_){1,2}(?<episode>\\d{4}(?!\\d+|i|p)))+)\\W?(?!\\\\)",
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
            "regex parse error:\n    ^(?<title>.+?)(?:(?:[-_\\W](?<![()\\[!]|\\d{1,2}-))+S?(?<season>(?<!\\d+)\\d{1,2}(?!\\d+))(?:(?:\\-|[ex]|\\W[ex]|_){1,2}(?<episode>\\d{4}(?!\\d+|i|p)))+)\\W?(?!\\\\)\n                              ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 28usize,
        index: 9406usize,
        id: "ade054f583a8dadc",
        pattern: "^(?<title>.+?)(?:[-_\\W](?<![()\\[!]))+(?:S?(?<season>(?<!\\d+)\\d{1,2}(?!\\d+))(?:(?:[ex]|\\W[ex]|-){1,2}(?<episode>(?<!\\d+)\\d{2}(?!\\d+)))+)[-_. (]+?(?:[-_. ]?(?<absoluteepisode>(?<!\\d+)\\d{3}(\\.\\d{1,2})?(?!\\d+|[pi])))+.+?\\[(?<subgroup>.+?)\\](?:$|\\.mkv)",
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
            "regex parse error:\n    ^(?<title>.+?)(?:[-_\\W](?<![()\\[!]))+(?:S?(?<season>(?<!\\d+)\\d{1,2}(?!\\d+))(?:(?:[ex]|\\W[ex]|-){1,2}(?<episode>(?<!\\d+)\\d{2}(?!\\d+)))+)[-_. (]+?(?:[-_. ]?(?<absoluteepisode>(?<!\\d+)\\d{3}(\\.\\d{1,2})?(?!\\d+|[pi])))+.+?\\[(?<subgroup>.+?)\\](?:$|\\.mkv)\n                           ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 29usize,
        index: 9407usize,
        id: "a725d4ac878c3677",
        pattern: "^(?<title>.+?)(?:[-_\\W](?<![()\\[!]))+S(?<season>(?<!\\d+)(?:\\d{1,2})(?!\\d+))E(?<episode>\\d{1,2}(?!\\d+))(?:-(?<episode>\\d{1,2}(?!\\d+)))+(?:[-_. ]|$)",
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
            "regex parse error:\n    ^(?<title>.+?)(?:[-_\\W](?<![()\\[!]))+S(?<season>(?<!\\d+)(?:\\d{1,2})(?!\\d+))E(?<episode>\\d{1,2}(?!\\d+))(?:-(?<episode>\\d{1,2}(?!\\d+)))+(?:[-_. ]|$)\n                           ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 30usize,
        index: 9408usize,
        id: "a855bfcde9eab0e7",
        pattern: "^(?<title>.+?)(?:[-_\\W](?<![()\\[!]))+S(?<season>(?<!\\d+)(?:\\d{1,2})(?!\\d+))E(?<episode>\\d{2,3}(?!\\d+))(?:-(?<episode>\\d{2,3}(?!\\d+)))+(?:[-_. ]|$)",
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
            "regex parse error:\n    ^(?<title>.+?)(?:[-_\\W](?<![()\\[!]))+S(?<season>(?<!\\d+)(?:\\d{1,2})(?!\\d+))E(?<episode>\\d{2,3}(?!\\d+))(?:-(?<episode>\\d{2,3}(?!\\d+)))+(?:[-_. ]|$)\n                           ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 31usize,
        index: 9409usize,
        id: "03899585a45b709b",
        pattern: "^(?<title>.+?)(?:[-_\\W](?<![()\\[!]))+S(?<season>(?<!\\d+)(?:\\d{2})(?!\\d+))(?:\\.)(?<episode>\\d{2,3}(?!\\d+))(?:[-_. ]|$)",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    ^(?<title>.+?)(?:[-_\\W](?<![()\\[!]))+S(?<season>(?<!\\d+)(?:\\d{2})(?!\\d+))(?:\\.)(?<episode>\\d{2,3}(?!\\d+))(?:[-_. ]|$)\n                           ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_e51b13e35a5194ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E51B13E35A5194AE,
        GROUP_NAME,
        "count_dotnet_subgroup_title_episode_absol_e51b13e35a5194ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e51b13e35a5194ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e51b13e35a5194ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e51b13e35a5194ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e51b13e35a5194ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e51b13e35a5194ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e51b13e35a5194ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e51b13e35a5194ae)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e51b13e35a5194ae)]
    #[bench::space_run(args = (8usize), setup = setup_native_e51b13e35a5194ae)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e51b13e35a5194ae)]
    #[bench::alternating(args = (10usize), setup = setup_native_e51b13e35a5194ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e51b13e35a5194ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e51b13e35a5194ae)]
    fn native_e51b13e35a5194ae(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e51b13e35a5194ae"
        );
        std::hint::black_box(result)
    }
    fn setup_native_34af9a0f466fc5ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_34AF9A0F466FC5BA,
        GROUP_NAME,
        "count_dotnet_subgroup_title_w_absoluteepi_34af9a0f466fc5ba"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_34af9a0f466fc5ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_34af9a0f466fc5ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_34af9a0f466fc5ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_34af9a0f466fc5ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_34af9a0f466fc5ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_34af9a0f466fc5ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_34af9a0f466fc5ba)]
    #[bench::zero_run(args = (7usize), setup = setup_native_34af9a0f466fc5ba)]
    #[bench::space_run(args = (8usize), setup = setup_native_34af9a0f466fc5ba)]
    #[bench::newline_run(args = (9usize), setup = setup_native_34af9a0f466fc5ba)]
    #[bench::alternating(args = (10usize), setup = setup_native_34af9a0f466fc5ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_34af9a0f466fc5ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_34af9a0f466fc5ba)]
    fn native_34af9a0f466fc5ba(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_34af9a0f466fc5ba"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3fb35cf8cdf26a06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3FB35CF8CDF26A06,
        GROUP_NAME,
        "count_dotnet_subgroup_title_absoluteepiso_3fb35cf8cdf26a06"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3fb35cf8cdf26a06)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3fb35cf8cdf26a06)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3fb35cf8cdf26a06)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3fb35cf8cdf26a06)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3fb35cf8cdf26a06)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3fb35cf8cdf26a06)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3fb35cf8cdf26a06)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3fb35cf8cdf26a06)]
    #[bench::space_run(args = (8usize), setup = setup_native_3fb35cf8cdf26a06)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3fb35cf8cdf26a06)]
    #[bench::alternating(args = (10usize), setup = setup_native_3fb35cf8cdf26a06)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3fb35cf8cdf26a06)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3fb35cf8cdf26a06)]
    fn native_3fb35cf8cdf26a06(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3fb35cf8cdf26a06"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ac4db92b6b7ff762(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AC4DB92B6B7FF762,
        GROUP_NAME,
        "count_dotnet_subgroup_title_absoluteepiso_ac4db92b6b7ff762"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ac4db92b6b7ff762)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ac4db92b6b7ff762)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ac4db92b6b7ff762)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ac4db92b6b7ff762)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ac4db92b6b7ff762)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ac4db92b6b7ff762)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ac4db92b6b7ff762)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ac4db92b6b7ff762)]
    #[bench::space_run(args = (8usize), setup = setup_native_ac4db92b6b7ff762)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ac4db92b6b7ff762)]
    #[bench::alternating(args = (10usize), setup = setup_native_ac4db92b6b7ff762)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ac4db92b6b7ff762)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ac4db92b6b7ff762)]
    fn native_ac4db92b6b7ff762(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ac4db92b6b7ff762"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a1c6be1776d530df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A1C6BE1776D530DF,
        GROUP_NAME,
        "count_dotnet_subgroup_title_s_e_a1c6be1776d530df"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a1c6be1776d530df)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a1c6be1776d530df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a1c6be1776d530df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a1c6be1776d530df)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a1c6be1776d530df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a1c6be1776d530df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a1c6be1776d530df)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a1c6be1776d530df)]
    #[bench::space_run(args = (8usize), setup = setup_native_a1c6be1776d530df)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a1c6be1776d530df)]
    #[bench::alternating(args = (10usize), setup = setup_native_a1c6be1776d530df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a1c6be1776d530df)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a1c6be1776d530df)]
    fn native_a1c6be1776d530df(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a1c6be1776d530df"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e3c08f61f73db792(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E3C08F61F73DB792,
        GROUP_NAME,
        "count_dotnet_subgroup_title_episode_episo_e3c08f61f73db792"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e3c08f61f73db792)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e3c08f61f73db792)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e3c08f61f73db792)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e3c08f61f73db792)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e3c08f61f73db792)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e3c08f61f73db792)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e3c08f61f73db792)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e3c08f61f73db792)]
    #[bench::space_run(args = (8usize), setup = setup_native_e3c08f61f73db792)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e3c08f61f73db792)]
    #[bench::alternating(args = (10usize), setup = setup_native_e3c08f61f73db792)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e3c08f61f73db792)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e3c08f61f73db792)]
    fn native_e3c08f61f73db792(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e3c08f61f73db792"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b79a8f8d502e72f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B79A8F8D502E72F4,
        GROUP_NAME,
        "count_dotnet_subgroup_title_absoluteepiso_b79a8f8d502e72f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b79a8f8d502e72f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b79a8f8d502e72f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b79a8f8d502e72f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b79a8f8d502e72f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b79a8f8d502e72f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b79a8f8d502e72f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b79a8f8d502e72f4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b79a8f8d502e72f4)]
    #[bench::space_run(args = (8usize), setup = setup_native_b79a8f8d502e72f4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b79a8f8d502e72f4)]
    #[bench::alternating(args = (10usize), setup = setup_native_b79a8f8d502e72f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b79a8f8d502e72f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b79a8f8d502e72f4)]
    fn native_b79a8f8d502e72f4(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b79a8f8d502e72f4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e067a354546352e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E067A354546352E2,
        GROUP_NAME,
        "count_dotnet_season_s_season_d_e067a354546352e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e067a354546352e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e067a354546352e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e067a354546352e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e067a354546352e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e067a354546352e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e067a354546352e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e067a354546352e2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e067a354546352e2)]
    #[bench::space_run(args = (8usize), setup = setup_native_e067a354546352e2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e067a354546352e2)]
    #[bench::alternating(args = (10usize), setup = setup_native_e067a354546352e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e067a354546352e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e067a354546352e2)]
    fn native_e067a354546352e2(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e067a354546352e2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8983825933dd9097(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8983825933DD9097,
        GROUP_NAME,
        "count_dotnet_s_season_d_d_8983825933dd9097"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8983825933dd9097)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8983825933dd9097)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8983825933dd9097)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8983825933dd9097)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8983825933dd9097)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8983825933dd9097)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8983825933dd9097)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8983825933dd9097)]
    #[bench::space_run(args = (8usize), setup = setup_native_8983825933dd9097)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8983825933dd9097)]
    #[bench::alternating(args = (10usize), setup = setup_native_8983825933dd9097)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8983825933dd9097)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8983825933dd9097)]
    fn native_8983825933dd9097(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8983825933dd9097"
        );
        std::hint::black_box(result)
    }
    fn setup_native_59eee327597be57b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_59EEE327597BE57B,
        GROUP_NAME,
        "count_dotnet_s_season_d_d_59eee327597be57b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_59eee327597be57b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_59eee327597be57b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_59eee327597be57b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_59eee327597be57b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_59eee327597be57b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_59eee327597be57b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_59eee327597be57b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_59eee327597be57b)]
    #[bench::space_run(args = (8usize), setup = setup_native_59eee327597be57b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_59eee327597be57b)]
    #[bench::alternating(args = (10usize), setup = setup_native_59eee327597be57b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_59eee327597be57b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_59eee327597be57b)]
    fn native_59eee327597be57b(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_59eee327597be57b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_81689cbb2b859a39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_81689CBB2B859A39,
        GROUP_NAME,
        "count_dotnet_s_season_d_d_81689cbb2b859a39"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_81689cbb2b859a39)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_81689cbb2b859a39)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_81689cbb2b859a39)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_81689cbb2b859a39)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_81689cbb2b859a39)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_81689cbb2b859a39)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_81689cbb2b859a39)]
    #[bench::zero_run(args = (7usize), setup = setup_native_81689cbb2b859a39)]
    #[bench::space_run(args = (8usize), setup = setup_native_81689cbb2b859a39)]
    #[bench::newline_run(args = (9usize), setup = setup_native_81689cbb2b859a39)]
    #[bench::alternating(args = (10usize), setup = setup_native_81689cbb2b859a39)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_81689cbb2b859a39)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_81689cbb2b859a39)]
    fn native_81689cbb2b859a39(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_81689cbb2b859a39"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5c95fd0bf4aff0af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5C95FD0BF4AFF0AF,
        GROUP_NAME,
        "count_dotnet_s_season_d_d_5c95fd0bf4aff0af"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5c95fd0bf4aff0af)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5c95fd0bf4aff0af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5c95fd0bf4aff0af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5c95fd0bf4aff0af)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5c95fd0bf4aff0af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5c95fd0bf4aff0af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5c95fd0bf4aff0af)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5c95fd0bf4aff0af)]
    #[bench::space_run(args = (8usize), setup = setup_native_5c95fd0bf4aff0af)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5c95fd0bf4aff0af)]
    #[bench::alternating(args = (10usize), setup = setup_native_5c95fd0bf4aff0af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5c95fd0bf4aff0af)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5c95fd0bf4aff0af)]
    fn native_5c95fd0bf4aff0af(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5c95fd0bf4aff0af"
        );
        std::hint::black_box(result)
    }
    fn setup_native_97c4cc1c95e6107d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_97C4CC1C95E6107D,
        GROUP_NAME,
        "count_dotnet_s_season_saison_series_97c4cc1c95e6107d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_97c4cc1c95e6107d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_97c4cc1c95e6107d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_97c4cc1c95e6107d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_97c4cc1c95e6107d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_97c4cc1c95e6107d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_97c4cc1c95e6107d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_97c4cc1c95e6107d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_97c4cc1c95e6107d)]
    #[bench::space_run(args = (8usize), setup = setup_native_97c4cc1c95e6107d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_97c4cc1c95e6107d)]
    #[bench::alternating(args = (10usize), setup = setup_native_97c4cc1c95e6107d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_97c4cc1c95e6107d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_97c4cc1c95e6107d)]
    fn native_97c4cc1c95e6107d(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_97c4cc1c95e6107d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3a8824f1e58ecc24(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3A8824F1E58ECC24,
        GROUP_NAME,
        "count_dotnet_title_w_year_1_3a8824f1e58ecc24"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3a8824f1e58ecc24)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3a8824f1e58ecc24)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3a8824f1e58ecc24)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3a8824f1e58ecc24)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3a8824f1e58ecc24)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3a8824f1e58ecc24)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3a8824f1e58ecc24)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3a8824f1e58ecc24)]
    #[bench::space_run(args = (8usize), setup = setup_native_3a8824f1e58ecc24)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3a8824f1e58ecc24)]
    #[bench::alternating(args = (10usize), setup = setup_native_3a8824f1e58ecc24)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3a8824f1e58ecc24)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3a8824f1e58ecc24)]
    fn native_3a8824f1e58ecc24(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3a8824f1e58ecc24"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2858c12697707646(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2858C12697707646,
        GROUP_NAME,
        "count_dotnet_title_w_year_1_2858c12697707646"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2858c12697707646)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2858c12697707646)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2858c12697707646)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2858c12697707646)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2858c12697707646)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2858c12697707646)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2858c12697707646)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2858c12697707646)]
    #[bench::space_run(args = (8usize), setup = setup_native_2858c12697707646)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2858c12697707646)]
    #[bench::alternating(args = (10usize), setup = setup_native_2858c12697707646)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2858c12697707646)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2858c12697707646)]
    fn native_2858c12697707646(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2858c12697707646"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b796d68f9de646d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B796D68F9DE646D4,
        GROUP_NAME,
        "count_dotnet_title_w_s_season_b796d68f9de646d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b796d68f9de646d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b796d68f9de646d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b796d68f9de646d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b796d68f9de646d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b796d68f9de646d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b796d68f9de646d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b796d68f9de646d4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b796d68f9de646d4)]
    #[bench::space_run(args = (8usize), setup = setup_native_b796d68f9de646d4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b796d68f9de646d4)]
    #[bench::alternating(args = (10usize), setup = setup_native_b796d68f9de646d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b796d68f9de646d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b796d68f9de646d4)]
    fn native_b796d68f9de646d4(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b796d68f9de646d4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7a96c615a8f01b9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7A96C615A8F01B9F,
        GROUP_NAME,
        "count_dotnet_title_s_season_d_7a96c615a8f01b9f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7a96c615a8f01b9f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7a96c615a8f01b9f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7a96c615a8f01b9f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7a96c615a8f01b9f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7a96c615a8f01b9f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7a96c615a8f01b9f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7a96c615a8f01b9f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7a96c615a8f01b9f)]
    #[bench::space_run(args = (8usize), setup = setup_native_7a96c615a8f01b9f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7a96c615a8f01b9f)]
    #[bench::alternating(args = (10usize), setup = setup_native_7a96c615a8f01b9f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7a96c615a8f01b9f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7a96c615a8f01b9f)]
    fn native_7a96c615a8f01b9f(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7a96c615a8f01b9f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c8d01f6d7745bf07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C8D01F6D7745BF07,
        GROUP_NAME,
        "count_dotnet_title_temporada_cap_season_c8d01f6d7745bf07"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c8d01f6d7745bf07)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c8d01f6d7745bf07)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c8d01f6d7745bf07)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c8d01f6d7745bf07)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c8d01f6d7745bf07)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c8d01f6d7745bf07)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c8d01f6d7745bf07)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c8d01f6d7745bf07)]
    #[bench::space_run(args = (8usize), setup = setup_native_c8d01f6d7745bf07)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c8d01f6d7745bf07)]
    #[bench::alternating(args = (10usize), setup = setup_native_c8d01f6d7745bf07)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c8d01f6d7745bf07)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c8d01f6d7745bf07)]
    fn native_c8d01f6d7745bf07(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c8d01f6d7745bf07"
        );
        std::hint::black_box(result)
    }
    fn setup_native_57c5f457a3149884(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_57C5F457A3149884,
        GROUP_NAME,
        "count_dotnet_title_w_season_d_57c5f457a3149884"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_57c5f457a3149884)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_57c5f457a3149884)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_57c5f457a3149884)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_57c5f457a3149884)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_57c5f457a3149884)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_57c5f457a3149884)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_57c5f457a3149884)]
    #[bench::zero_run(args = (7usize), setup = setup_native_57c5f457a3149884)]
    #[bench::space_run(args = (8usize), setup = setup_native_57c5f457a3149884)]
    #[bench::newline_run(args = (9usize), setup = setup_native_57c5f457a3149884)]
    #[bench::alternating(args = (10usize), setup = setup_native_57c5f457a3149884)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_57c5f457a3149884)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_57c5f457a3149884)]
    fn native_57c5f457a3149884(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_57c5f457a3149884"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b02254468500c24a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B02254468500C24A,
        GROUP_NAME,
        "count_dotnet_title_w_season_d_b02254468500c24a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b02254468500c24a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b02254468500c24a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b02254468500c24a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b02254468500c24a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b02254468500c24a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b02254468500c24a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b02254468500c24a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b02254468500c24a)]
    #[bench::space_run(args = (8usize), setup = setup_native_b02254468500c24a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b02254468500c24a)]
    #[bench::alternating(args = (10usize), setup = setup_native_b02254468500c24a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b02254468500c24a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b02254468500c24a)]
    fn native_b02254468500c24a(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b02254468500c24a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_906a5eabbe67c503(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_906A5EABBE67C503,
        GROUP_NAME,
        "count_dotnet_title_w_s_season_906a5eabbe67c503"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_906a5eabbe67c503)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_906a5eabbe67c503)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_906a5eabbe67c503)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_906a5eabbe67c503)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_906a5eabbe67c503)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_906a5eabbe67c503)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_906a5eabbe67c503)]
    #[bench::zero_run(args = (7usize), setup = setup_native_906a5eabbe67c503)]
    #[bench::space_run(args = (8usize), setup = setup_native_906a5eabbe67c503)]
    #[bench::newline_run(args = (9usize), setup = setup_native_906a5eabbe67c503)]
    #[bench::alternating(args = (10usize), setup = setup_native_906a5eabbe67c503)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_906a5eabbe67c503)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_906a5eabbe67c503)]
    fn native_906a5eabbe67c503(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_906a5eabbe67c503"
        );
        std::hint::black_box(result)
    }
    fn setup_native_67c848293ab2b488(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_67C848293AB2B488,
        GROUP_NAME,
        "count_dotnet_title_w_s_season_67c848293ab2b488"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_67c848293ab2b488)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_67c848293ab2b488)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_67c848293ab2b488)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_67c848293ab2b488)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_67c848293ab2b488)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_67c848293ab2b488)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_67c848293ab2b488)]
    #[bench::zero_run(args = (7usize), setup = setup_native_67c848293ab2b488)]
    #[bench::space_run(args = (8usize), setup = setup_native_67c848293ab2b488)]
    #[bench::newline_run(args = (9usize), setup = setup_native_67c848293ab2b488)]
    #[bench::alternating(args = (10usize), setup = setup_native_67c848293ab2b488)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_67c848293ab2b488)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_67c848293ab2b488)]
    fn native_67c848293ab2b488(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_67c848293ab2b488"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c73081d6289c8427(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C73081D6289C8427,
        GROUP_NAME,
        "count_dotnet_title_w_s_season_c73081d6289c8427"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c73081d6289c8427)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c73081d6289c8427)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c73081d6289c8427)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c73081d6289c8427)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c73081d6289c8427)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c73081d6289c8427)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c73081d6289c8427)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c73081d6289c8427)]
    #[bench::space_run(args = (8usize), setup = setup_native_c73081d6289c8427)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c73081d6289c8427)]
    #[bench::alternating(args = (10usize), setup = setup_native_c73081d6289c8427)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c73081d6289c8427)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c73081d6289c8427)]
    fn native_c73081d6289c8427(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c73081d6289c8427"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a4940b54ff281bb6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A4940B54FF281BB6,
        GROUP_NAME,
        "count_dotnet_title_w_s_season_a4940b54ff281bb6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a4940b54ff281bb6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a4940b54ff281bb6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a4940b54ff281bb6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a4940b54ff281bb6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a4940b54ff281bb6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a4940b54ff281bb6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a4940b54ff281bb6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a4940b54ff281bb6)]
    #[bench::space_run(args = (8usize), setup = setup_native_a4940b54ff281bb6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a4940b54ff281bb6)]
    #[bench::alternating(args = (10usize), setup = setup_native_a4940b54ff281bb6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a4940b54ff281bb6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a4940b54ff281bb6)]
    fn native_a4940b54ff281bb6(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a4940b54ff281bb6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0724b4d36c08925a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0724B4D36C08925A,
        GROUP_NAME,
        "count_dotnet_title_w_s_season_0724b4d36c08925a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0724b4d36c08925a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0724b4d36c08925a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0724b4d36c08925a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0724b4d36c08925a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0724b4d36c08925a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0724b4d36c08925a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0724b4d36c08925a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0724b4d36c08925a)]
    #[bench::space_run(args = (8usize), setup = setup_native_0724b4d36c08925a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0724b4d36c08925a)]
    #[bench::alternating(args = (10usize), setup = setup_native_0724b4d36c08925a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0724b4d36c08925a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0724b4d36c08925a)]
    fn native_0724b4d36c08925a(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0724b4d36c08925a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_21a882dcf437dc60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_21A882DCF437DC60,
        GROUP_NAME,
        "count_dotnet_title_w_s_season_21a882dcf437dc60"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_21a882dcf437dc60)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_21a882dcf437dc60)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_21a882dcf437dc60)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_21a882dcf437dc60)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_21a882dcf437dc60)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_21a882dcf437dc60)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_21a882dcf437dc60)]
    #[bench::zero_run(args = (7usize), setup = setup_native_21a882dcf437dc60)]
    #[bench::space_run(args = (8usize), setup = setup_native_21a882dcf437dc60)]
    #[bench::newline_run(args = (9usize), setup = setup_native_21a882dcf437dc60)]
    #[bench::alternating(args = (10usize), setup = setup_native_21a882dcf437dc60)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_21a882dcf437dc60)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_21a882dcf437dc60)]
    fn native_21a882dcf437dc60(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_21a882dcf437dc60"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4bcd2cf005209ae3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4BCD2CF005209AE3,
        GROUP_NAME,
        "count_dotnet_title_w_s_season_4bcd2cf005209ae3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4bcd2cf005209ae3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4bcd2cf005209ae3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4bcd2cf005209ae3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4bcd2cf005209ae3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4bcd2cf005209ae3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4bcd2cf005209ae3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4bcd2cf005209ae3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4bcd2cf005209ae3)]
    #[bench::space_run(args = (8usize), setup = setup_native_4bcd2cf005209ae3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4bcd2cf005209ae3)]
    #[bench::alternating(args = (10usize), setup = setup_native_4bcd2cf005209ae3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4bcd2cf005209ae3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4bcd2cf005209ae3)]
    fn native_4bcd2cf005209ae3(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4bcd2cf005209ae3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_59d1371e45fd106b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_59D1371E45FD106B,
        GROUP_NAME,
        "count_dotnet_title_w_d_1_59d1371e45fd106b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_59d1371e45fd106b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_59d1371e45fd106b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_59d1371e45fd106b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_59d1371e45fd106b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_59d1371e45fd106b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_59d1371e45fd106b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_59d1371e45fd106b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_59d1371e45fd106b)]
    #[bench::space_run(args = (8usize), setup = setup_native_59d1371e45fd106b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_59d1371e45fd106b)]
    #[bench::alternating(args = (10usize), setup = setup_native_59d1371e45fd106b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_59d1371e45fd106b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_59d1371e45fd106b)]
    fn native_59d1371e45fd106b(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_59d1371e45fd106b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ade054f583a8dadc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ADE054F583A8DADC,
        GROUP_NAME,
        "count_dotnet_title_w_s_season_ade054f583a8dadc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ade054f583a8dadc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ade054f583a8dadc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ade054f583a8dadc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ade054f583a8dadc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ade054f583a8dadc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ade054f583a8dadc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ade054f583a8dadc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ade054f583a8dadc)]
    #[bench::space_run(args = (8usize), setup = setup_native_ade054f583a8dadc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ade054f583a8dadc)]
    #[bench::alternating(args = (10usize), setup = setup_native_ade054f583a8dadc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ade054f583a8dadc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ade054f583a8dadc)]
    fn native_ade054f583a8dadc(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ade054f583a8dadc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a725d4ac878c3677(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A725D4AC878C3677,
        GROUP_NAME,
        "count_dotnet_title_w_s_season_a725d4ac878c3677"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a725d4ac878c3677)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a725d4ac878c3677)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a725d4ac878c3677)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a725d4ac878c3677)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a725d4ac878c3677)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a725d4ac878c3677)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a725d4ac878c3677)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a725d4ac878c3677)]
    #[bench::space_run(args = (8usize), setup = setup_native_a725d4ac878c3677)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a725d4ac878c3677)]
    #[bench::alternating(args = (10usize), setup = setup_native_a725d4ac878c3677)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a725d4ac878c3677)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a725d4ac878c3677)]
    fn native_a725d4ac878c3677(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a725d4ac878c3677"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a855bfcde9eab0e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A855BFCDE9EAB0E7,
        GROUP_NAME,
        "count_dotnet_title_w_s_season_a855bfcde9eab0e7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a855bfcde9eab0e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a855bfcde9eab0e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a855bfcde9eab0e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a855bfcde9eab0e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a855bfcde9eab0e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a855bfcde9eab0e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a855bfcde9eab0e7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a855bfcde9eab0e7)]
    #[bench::space_run(args = (8usize), setup = setup_native_a855bfcde9eab0e7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a855bfcde9eab0e7)]
    #[bench::alternating(args = (10usize), setup = setup_native_a855bfcde9eab0e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a855bfcde9eab0e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a855bfcde9eab0e7)]
    fn native_a855bfcde9eab0e7(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a855bfcde9eab0e7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_03899585a45b709b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_03899585A45B709B,
        GROUP_NAME,
        "count_dotnet_title_w_s_season_03899585a45b709b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_03899585a45b709b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_03899585a45b709b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_03899585a45b709b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_03899585a45b709b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_03899585a45b709b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_03899585a45b709b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_03899585a45b709b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_03899585a45b709b)]
    #[bench::space_run(args = (8usize), setup = setup_native_03899585a45b709b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_03899585a45b709b)]
    #[bench::alternating(args = (10usize), setup = setup_native_03899585a45b709b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_03899585a45b709b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_03899585a45b709b)]
    fn native_03899585a45b709b(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_03899585a45b709b"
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
                criterion::BenchmarkId::new(NATIVE_E51B13E35A5194AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e51b13e35a5194ae(regime);
                    bencher.iter(|| native_e51b13e35a5194ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_34AF9A0F466FC5BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_34af9a0f466fc5ba(regime);
                    bencher.iter(|| native_34af9a0f466fc5ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3FB35CF8CDF26A06.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3fb35cf8cdf26a06(regime);
                    bencher.iter(|| native_3fb35cf8cdf26a06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AC4DB92B6B7FF762.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ac4db92b6b7ff762(regime);
                    bencher.iter(|| native_ac4db92b6b7ff762(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A1C6BE1776D530DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a1c6be1776d530df(regime);
                    bencher.iter(|| native_a1c6be1776d530df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E3C08F61F73DB792.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e3c08f61f73db792(regime);
                    bencher.iter(|| native_e3c08f61f73db792(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B79A8F8D502E72F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b79a8f8d502e72f4(regime);
                    bencher.iter(|| native_b79a8f8d502e72f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E067A354546352E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e067a354546352e2(regime);
                    bencher.iter(|| native_e067a354546352e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8983825933DD9097.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8983825933dd9097(regime);
                    bencher.iter(|| native_8983825933dd9097(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_59EEE327597BE57B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_59eee327597be57b(regime);
                    bencher.iter(|| native_59eee327597be57b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_81689CBB2B859A39.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_81689cbb2b859a39(regime);
                    bencher.iter(|| native_81689cbb2b859a39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5C95FD0BF4AFF0AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5c95fd0bf4aff0af(regime);
                    bencher.iter(|| native_5c95fd0bf4aff0af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_97C4CC1C95E6107D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_97c4cc1c95e6107d(regime);
                    bencher.iter(|| native_97c4cc1c95e6107d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3A8824F1E58ECC24.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3a8824f1e58ecc24(regime);
                    bencher.iter(|| native_3a8824f1e58ecc24(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2858C12697707646.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2858c12697707646(regime);
                    bencher.iter(|| native_2858c12697707646(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B796D68F9DE646D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b796d68f9de646d4(regime);
                    bencher.iter(|| native_b796d68f9de646d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7A96C615A8F01B9F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7a96c615a8f01b9f(regime);
                    bencher.iter(|| native_7a96c615a8f01b9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C8D01F6D7745BF07.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c8d01f6d7745bf07(regime);
                    bencher.iter(|| native_c8d01f6d7745bf07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_57C5F457A3149884.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_57c5f457a3149884(regime);
                    bencher.iter(|| native_57c5f457a3149884(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B02254468500C24A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b02254468500c24a(regime);
                    bencher.iter(|| native_b02254468500c24a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_906A5EABBE67C503.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_906a5eabbe67c503(regime);
                    bencher.iter(|| native_906a5eabbe67c503(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_67C848293AB2B488.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_67c848293ab2b488(regime);
                    bencher.iter(|| native_67c848293ab2b488(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C73081D6289C8427.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c73081d6289c8427(regime);
                    bencher.iter(|| native_c73081d6289c8427(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A4940B54FF281BB6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a4940b54ff281bb6(regime);
                    bencher.iter(|| native_a4940b54ff281bb6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0724B4D36C08925A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0724b4d36c08925a(regime);
                    bencher.iter(|| native_0724b4d36c08925a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_21A882DCF437DC60.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_21a882dcf437dc60(regime);
                    bencher.iter(|| native_21a882dcf437dc60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4BCD2CF005209AE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4bcd2cf005209ae3(regime);
                    bencher.iter(|| native_4bcd2cf005209ae3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_59D1371E45FD106B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_59d1371e45fd106b(regime);
                    bencher.iter(|| native_59d1371e45fd106b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ADE054F583A8DADC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ade054f583a8dadc(regime);
                    bencher.iter(|| native_ade054f583a8dadc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A725D4AC878C3677.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a725d4ac878c3677(regime);
                    bencher.iter(|| native_a725d4ac878c3677(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A855BFCDE9EAB0E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a855bfcde9eab0e7(regime);
                    bencher.iter(|| native_a855bfcde9eab0e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_03899585A45B709B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_03899585a45b709b(regime);
                    bencher.iter(|| native_03899585a45b709b(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_E51B13E35A5194AE , NATIVE_34AF9A0F466FC5BA , NATIVE_3FB35CF8CDF26A06 , NATIVE_AC4DB92B6B7FF762 , NATIVE_A1C6BE1776D530DF , NATIVE_E3C08F61F73DB792 , NATIVE_B79A8F8D502E72F4 , NATIVE_E067A354546352E2 , NATIVE_8983825933DD9097 , NATIVE_59EEE327597BE57B , NATIVE_81689CBB2B859A39 , NATIVE_5C95FD0BF4AFF0AF , NATIVE_97C4CC1C95E6107D , NATIVE_3A8824F1E58ECC24 , NATIVE_2858C12697707646 , NATIVE_B796D68F9DE646D4 , NATIVE_7A96C615A8F01B9F , NATIVE_C8D01F6D7745BF07 , NATIVE_57C5F457A3149884 , NATIVE_B02254468500C24A , NATIVE_906A5EABBE67C503 , NATIVE_67C848293AB2B488 , NATIVE_C73081D6289C8427 , NATIVE_A4940B54FF281BB6 , NATIVE_0724B4D36C08925A , NATIVE_21A882DCF437DC60 , NATIVE_4BCD2CF005209AE3 , NATIVE_59D1371E45FD106B , NATIVE_ADE054F583A8DADC , NATIVE_A725D4AC878C3677 , NATIVE_A855BFCDE9EAB0E7 , NATIVE_03899585A45B709B] , } , } ,);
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
