//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_lookahead_000";
regexity::regex!(Native0, "&(?!#?\\w+;)", dialect = DotNet);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "(?:^|[^\\d\\w:])(?'day'\\d{1,2})(?:-?st\\s+|-?th\\s+|-?rd\\s+|-?nd\\s+|-|\\s+)(?'month'Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)[uarychilestmbro]*(?:\\s*,?\\s*|-)'?(?'year'\\d{2}|\\d{4})(?=$|[^\\d\\w])",
    dialect = DotNet
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "(?:^|[^\\d\\w])(?'year'\\d{4})\\s+(?'month'Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)[uarychilestmbro]*\\s+(?'day'\\d{1,2})(?:-?st|-?th|-?rd|-?nd)?(?=$|[^\\d\\w])",
    dialect = DotNet
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "(?:^|[^\\d\\w])(?'month'Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)[uarychilestmbro]*\\s+(?'day'\\d{1,2})(?:-?st|-?th|-?rd|-?nd)?(?:\\s*,?\\s*(?'year'\\d{4}))?(?=$|[^\\d\\w])",
    dialect = DotNet
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "(?:^|[^\\d\\w])(?'month'Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)[uarychilestmbro]*\\s+(?'day'\\d{1,2})(?:-?st|-?th|-?rd|-?nd)?\\s*,?\\s*(?'year'\\d{4})(?=$|[^\\d\\w])",
    dialect = DotNet
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "(?:^|[^\\d\\w])(?'month'Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)[uarychilestmbro]*\\s+(?'day'\\d{1,2})\\s+\\d{2}\\:\\d{2}\\:\\d{2}\\s+(?:MDT|UTC)\\s+(?'year'\\d{4})(?=$|[^\\d\\w])",
    dialect = DotNet
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "(?=[\\\\:])", dialect = DotNet);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "(?=OBJECT (?:(Table|Form|Report|Dataport|Codeunit|XMLport|MenuSuite|Page|Query)) (?:(\\d+)) (?:([^\\r\\n]+)))",
    dialect = DotNet
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "(?im)^(?!:\\/\\/)(?=.{1,255}$)((.{1,63}\\.){0,127}(?![0-9]*$)[a-z0-9-]+\\.?)(:(\\d){1,5}){0,1}$",
    dialect = DotNet
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "([\\s;]*(?![\\s;])(?<key>([^=\\s\\p{Cc}]|\\s+[^=\\s\\p{Cc}])+)\\s*=\\s*(?<value>(\\{([^\\}\0]|\\}\\})*\\})|((?![\\{\\s])([^;\\s\\p{Cc}]|\\s+[^;\\s\\p{Cc}])*))(\\s*)(;|[\0\\s]*$))*[\\s;]*[\0\\s]*",
    dialect = DotNet
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    ",(?=(?:[^\"]*\"[^\"]*\")*(?![^\"]*\"))",
    dialect = DotNet
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Native11, ".*(?=\\s(?:[Ee]\\d+|\\d+)$)", dialect = DotNet);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "[.!?]+(?=\\s|$)", dialect = DotNet);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "[sS](\\d{1,4})(?!\\d|[eE]\\d)(?=\\.|_|-|\\[|\\]|\\s|$)",
    dialect = DotNet
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "\\((?>\\((?<c>)|[^()]+|\\)(?<-c>))*(?(c)(?!))\\)",
    dialect = DotNet
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "\\(?\\b(?<edition>(((Recut.|Extended.|Ultimate.)?(Director.?s|Collector.?s|Theatrical|Ultimate|Extended|Despecialized|(Special|Rouge|Final|Assembly|Imperial|Diamond|Signature|Hunter|Rekall)(?=(.(Cut|Edition|Version)))|\\d{2,3}(th)?.Anniversary)(?:.(Cut|Edition|Version))?(.(Extended|Uncensored|Remastered|Unrated|Uncut|Open.?Matte|IMAX|Fan.?Edit))?|((Uncensored|Remastered|Unrated|Uncut|Open?.Matte|IMAX|Fan.?Edit|Restored|((2|3|4)in1))))))\\b\\)?",
    dialect = DotNet
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Native16,
    "\\/\\s*0(?!(?:[,\\.0-9]|[box]0*[1-9a-f]))",
    dialect = DotNet
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Native17,
    "\\:(?<filter>.+?)\\((?<key>.+?)\\)(?=:|\\z)",
    dialect = DotNet
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Native18,
    "\\[(?>\\[(?<c>)|[^\\[\\]]+|\\](?<-c>))*(?(c)(?!))\\]",
    dialect = DotNet
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Native19, "\\\\\\\\|\\\\(?!\")", dialect = DotNet);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Native20,
    "^(%|ceil\\s*\\(|floor\\s*\\(|exp\\s*\\(|max\\s*\\(|min\\s*\\(|abs\\s*\\(|log(?:2|10)?\\s*\\(|logn\\s*\\(|ln\\s*\\(|sqrt\\s*\\(|pow\\s*\\(|root\\s*\\(|factorial\\s*\\(|si?gn\\s*\\(|round\\s*\\(|rand\\s*\\(\\)|randi\\s*\\((?=[^\\)])|sin\\s*\\(|cos\\s*\\(|tan\\s*\\(|arcsin\\s*\\(|arccos\\s*\\(|arctan\\s*\\(|cot\\s*\\(|sec\\s*\\(|csc\\s*\\(|arccot\\s*\\(|arcsec\\s*\\(|arccsc\\s*\\(|sinh\\s*\\(|cosh\\s*\\(|tanh\\s*\\(|arsinh\\s*\\(|arcosh\\s*\\(|artanh\\s*\\(|coth\\s*\\(|sech\\s*\\(|csch\\s*\\(|arcoth\\s*\\(|arsech\\s*\\(|arcsch\\s*\\(|rad\\s*\\(|deg\\s*\\(|grad\\s*\\(|pi|==|~=|&&|\\|\\||((\\d+(?:\\.\\d*)?|\\.\\d+)[eE](-?\\d+))|e|[0-9]|0[xX][0-9a-fA-F]+|0[bB][01]+|0[oO][0-7]+|[\\+\\-\\*\\/\\^\\., \"]|[\\(\\)\\|\\!\\[\\]])+$",
    dialect = DotNet
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Native21,
    "^(?:\\[(?<subgroup>.+?)\\][-_. ])?(?<title>.+?)[-_. ]+?[\\[(](?:S|Season|Saison|Series|Stagione)[-_. ]?(?<season>\\d{1,2}(?![-_. ]?\\d+))(?:[-_. )\\]]|$)+(?<extras>EXTRAS|SUBPACK)?(?!\\\\)",
    dialect = DotNet
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Native22,
    "^(?:\\[(?<subgroup>.+?)\\][-_. ]?)(?<title>(?![(\\[]).+)(?:[\\[(][^])]).*?(?<hash>\\[\\w{8}\\])(?:$|\\.)",
    dialect = DotNet
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "^(?:\\[(?<subgroup>.+?)\\][-_. ]?)(?<title>(?![(\\[]).+?)((v)(?:\\d{1,2})(?:([-_. ])))(\\[.*)?(?:[\\[(][^])])?.*?(?<hash>\\[\\w{8}\\])(?:$|\\.)",
    dialect = DotNet
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Native24,
    "^(?:\\[(?<subgroup>.+?)\\][-_. ]?)(?<title>(?![(\\[]).+?)(\\[.*).*?(?<hash>\\[\\w{8}\\])(?:$|\\.)",
    dialect = DotNet
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Native25,
    "^(?:\\[(?<subgroup>.+?)\\][-_. ]?)(?<title>(?![(\\[]).+?)\\s*\\((?<year>(1(8|9)|20)\\d{2})\\).*?(?<hash>\\[\\w{8}\\])?(?:$|\\.)",
    dialect = DotNet
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Native26,
    "^(?:\\[(?<subgroup>.+?)\\][-_. ]?)(?<title>.+?)[-_. ]+?(?<absoluteepisode>\\d{4}(\\.\\d{1,2})?(?!\\d+))",
    dialect = DotNet
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Native27,
    "^(?:\\[(?<subgroup>.+?)\\][-_. ]?)(?<title>.+?)[-_. ]+?\\(?(?<absoluteepisode>\\d{4}(\\.\\d{1,2})?(?!\\d+))[-](?<absoluteepisode>\\d{4}(\\.\\d{1,2})?(?!\\d+))\\)?",
    dialect = DotNet
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Native28,
    "^(?:\\[(?<subgroup>.+?)\\][-_. ]?)(?<title>.+?)[-_. ]+?\\[(?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?(?!\\d+))\\]",
    dialect = DotNet
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Native29,
    "^(?:\\[(?<subgroup>.+?)\\][-_. ]?)?(?<title>.+?)[-_. ]+?(?:Episode[-_. ]+?)(?<absoluteepisode>\\d{1}(\\.\\d{1,2})?(?!\\d+))",
    dialect = DotNet
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Native30,
    "^(?<headerLevel>#+)(( |\\t)*)\\[(?<tocTitle>.+)\\]\\((?<tocLink>(?!http[s]?://).*?)(\\)| \"(?<displayText>.*)\"\\))(?:( |\\t)+#*)?( |\\t)*(\\n|$)",
    dialect = DotNet
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Native31,
    "^(?<title>.+?)(?:(?:_|-|\\s|\\.)+(?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?(?!\\d+)))+(?:[-_. ]+(?<special>special|ova|ovd))?[-_. ]+.*?(?<hash>[(\\[]\\w{8}[)\\]])$",
    dialect = DotNet
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 428usize,
        id: "70ca84b576bb4c25",
        pattern: "&(?!#?\\w+;)",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/docfx/blob/99467658e2303a46aa238e330e8172c341d586de/src/Docfx.MarkdigEngine.Extensions/ExtensionsHelper.cs",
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
            "regex parse error:\n    &(?!#?\\w+;)\n     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 1052usize,
        id: "5573f7885917a09b",
        pattern: "(?:^|[^\\d\\w:])(?'day'\\d{1,2})(?:-?st\\s+|-?th\\s+|-?rd\\s+|-?nd\\s+|-|\\s+)(?'month'Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)[uarychilestmbro]*(?:\\s*,?\\s*|-)'?(?'year'\\d{2}|\\d{4})(?=$|[^\\d\\w])",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/DateTimeRoutines/DateTimeRoutines.cs",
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
            "regex parse error:\n    (?:^|[^\\d\\w:])(?'day'\\d{1,2})(?:-?st\\s+|-?th\\s+|-?rd\\s+|-?nd\\s+|-|\\s+)(?'month'Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)[uarychilestmbro]*(?:\\s*,?\\s*|-)'?(?'year'\\d{2}|\\d{4})(?=$|[^\\d\\w])\n                    ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 1056usize,
        id: "3758fbd10ed3e159",
        pattern: "(?:^|[^\\d\\w])(?'year'\\d{4})\\s+(?'month'Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)[uarychilestmbro]*\\s+(?'day'\\d{1,2})(?:-?st|-?th|-?rd|-?nd)?(?=$|[^\\d\\w])",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/DateTimeRoutines/DateTimeRoutines.cs",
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
            "regex parse error:\n    (?:^|[^\\d\\w])(?'year'\\d{4})\\s+(?'month'Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)[uarychilestmbro]*\\s+(?'day'\\d{1,2})(?:-?st|-?th|-?rd|-?nd)?(?=$|[^\\d\\w])\n                   ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 1053usize,
        id: "237327bc4b037dbb",
        pattern: "(?:^|[^\\d\\w])(?'month'Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)[uarychilestmbro]*\\s+(?'day'\\d{1,2})(?:-?st|-?th|-?rd|-?nd)?(?:\\s*,?\\s*(?'year'\\d{4}))?(?=$|[^\\d\\w])",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/DateTimeRoutines/DateTimeRoutines.cs",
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
            "regex parse error:\n    (?:^|[^\\d\\w])(?'month'Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)[uarychilestmbro]*\\s+(?'day'\\d{1,2})(?:-?st|-?th|-?rd|-?nd)?(?:\\s*,?\\s*(?'year'\\d{4}))?(?=$|[^\\d\\w])\n                   ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 1054usize,
        id: "4cd18b08bd40b654",
        pattern: "(?:^|[^\\d\\w])(?'month'Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)[uarychilestmbro]*\\s+(?'day'\\d{1,2})(?:-?st|-?th|-?rd|-?nd)?\\s*,?\\s*(?'year'\\d{4})(?=$|[^\\d\\w])",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/DateTimeRoutines/DateTimeRoutines.cs",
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
            "regex parse error:\n    (?:^|[^\\d\\w])(?'month'Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)[uarychilestmbro]*\\s+(?'day'\\d{1,2})(?:-?st|-?th|-?rd|-?nd)?\\s*,?\\s*(?'year'\\d{4})(?=$|[^\\d\\w])\n                   ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 1055usize,
        id: "9578c4fa7fb35fa2",
        pattern: "(?:^|[^\\d\\w])(?'month'Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)[uarychilestmbro]*\\s+(?'day'\\d{1,2})\\s+\\d{2}\\:\\d{2}\\:\\d{2}\\s+(?:MDT|UTC)\\s+(?'year'\\d{4})(?=$|[^\\d\\w])",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/DateTimeRoutines/DateTimeRoutines.cs",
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
            "regex parse error:\n    (?:^|[^\\d\\w])(?'month'Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)[uarychilestmbro]*\\s+(?'day'\\d{1,2})\\s+\\d{2}\\:\\d{2}\\:\\d{2}\\s+(?:MDT|UTC)\\s+(?'year'\\d{4})(?=$|[^\\d\\w])\n                   ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 1383usize,
        id: "05b1dedabe478f84",
        pattern: "(?=[\\\\:])",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/class/referencesource/System.Web/Util/Wildcard.cs",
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
            "regex parse error:\n    (?=[\\\\:])\n    ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 1381usize,
        id: "49dd2f98cdb11504",
        pattern: "(?=OBJECT (?:(Table|Form|Report|Dataport|Codeunit|XMLport|MenuSuite|Page|Query)) (?:(\\d+)) (?:([^\\r\\n]+)))",
        engine: ".NET Regex",
        url: "https://github.com/fsprojects/FAKE/blob/e8e1cae79e3573167d7421c622b51adc8c536004/src/legacy/FakeLib/DynamicsNavFile.fs",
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
            "regex parse error:\n    (?=OBJECT (?:(Table|Form|Report|Dataport|Codeunit|XMLport|MenuSuite|Page|Query)) (?:(\\d+)) (?:([^\\r\\n]+)))\n    ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 1618usize,
        id: "4c6ee9e130f0518f",
        pattern: "(?im)^(?!:\\/\\/)(?=.{1,255}$)((.{1,63}\\.){0,127}(?![0-9]*$)[a-z0-9-]+\\.?)(:(\\d){1,5}){0,1}$",
        engine: ".NET Regex",
        url: "https://github.com/jellyfin/jellyfin/blob/904699ba21be3479f6133f3903f87f8adfe81c53/MediaBrowser.Common/Net/NetworkUtils.cs",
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
            "regex parse error:\n    (?im)^(?!:\\/\\/)(?=.{1,255}$)((.{1,63}\\.){0,127}(?![0-9]*$)[a-z0-9-]+\\.?)(:(\\d){1,5}){0,1}$\n          ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 2426usize,
        id: "eca5eb272d3a0864",
        pattern: "([\\s;]*(?![\\s;])(?<key>([^=\\s\\p{Cc}]|\\s+[^=\\s\\p{Cc}])+)\\s*=\\s*(?<value>(\\{([^\\}\0]|\\}\\})*\\})|((?![\\{\\s])([^;\\s\\p{Cc}]|\\s+[^;\\s\\p{Cc}])*))(\\s*)(;|[\0\\s]*$))*[\\s;]*[\0\\s]*",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/runtime/blob/cd254340926a9de135f596224d5d4daff12c2395/src/libraries/System.Data.OleDb/src/DbConnectionOptions.cs",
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
            "regex parse error:\n    ([\\s;]*(?![\\s;])(?<key>([^=\\s\\p{Cc}]|\\s+[^=\\s\\p{Cc}])+)\\s*=\\s*(?<value>(\\{([^\\}\0]|\\}\\})*\\})|((?![\\{\\s])([^;\\s\\p{Cc}]|\\s+[^;\\s\\p{Cc}])*))(\\s*)(;|[\0\\s]*$))*[\\s;]*[\0\\s]*\n           ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 3267usize,
        id: "5e149a99327a1921",
        pattern: ",(?=(?:[^\"]*\"[^\"]*\")*(?![^\"]*\"))",
        engine: ".NET Regex",
        url: "https://github.com/fsprojects/FAKE/blob/e8e1cae79e3573167d7421c622b51adc8c536004/src/legacy/FakeLib/FileHelper.fs",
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
            "regex parse error:\n    ,(?=(?:[^\"]*\"[^\"]*\")*(?![^\"]*\"))\n     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 3428usize,
        id: "9fcbf9c079ffbb49",
        pattern: ".*(?=\\s(?:[Ee]\\d+|\\d+)$)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/BakaBT.cs",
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
            "regex parse error:\n    .*(?=\\s(?:[Ee]\\d+|\\d+)$)\n      ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 5451usize,
        id: "ebcd726e73b98288",
        pattern: "[.!?]+(?=\\s|$)",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/ext/Microsoft.CmdPal.Ext.ClipboardHistory/Helpers/Analyzers/TextMetadataAnalyzer.cs",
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
            "regex parse error:\n    [.!?]+(?=\\s|$)\n          ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 6218usize,
        id: "93e912c35343939c",
        pattern: "[sS](\\d{1,4})(?!\\d|[eE]\\d)(?=\\.|_|-|\\[|\\]|\\s|$)",
        engine: ".NET Regex",
        url: "https://github.com/jellyfin/jellyfin/blob/904699ba21be3479f6133f3903f87f8adfe81c53/Emby.Naming/TV/SeasonPathParser.cs",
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
            "regex parse error:\n    [sS](\\d{1,4})(?!\\d|[eE]\\d)(?=\\.|_|-|\\[|\\]|\\s|$)\n                 ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 6384usize,
        id: "132168ce3407abb3",
        pattern: "\\((?>\\((?<c>)|[^()]+|\\)(?<-c>))*(?(c)(?!))\\)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/RuTracker.cs",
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
            "regex parse error:\n    \\((?>\\((?<c>)|[^()]+|\\)(?<-c>))*(?(c)(?!))\\)\n        ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 6503usize,
        id: "57206dc97806e1ab",
        pattern: "\\(?\\b(?<edition>(((Recut.|Extended.|Ultimate.)?(Director.?s|Collector.?s|Theatrical|Ultimate|Extended|Despecialized|(Special|Rouge|Final|Assembly|Imperial|Diamond|Signature|Hunter|Rekall)(?=(.(Cut|Edition|Version)))|\\d{2,3}(th)?.Anniversary)(?:.(Cut|Edition|Version))?(.(Extended|Uncensored|Remastered|Unrated|Uncut|Open.?Matte|IMAX|Fan.?Edit))?|((Uncensored|Remastered|Unrated|Uncut|Open?.Matte|IMAX|Fan.?Edit|Restored|((2|3|4)in1))))))\\b\\)?",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    \\(?\\b(?<edition>(((Recut.|Extended.|Ultimate.)?(Director.?s|Collector.?s|Theatrical|Ultimate|Extended|Despecialized|(Special|Rouge|Final|Assembly|Imperial|Diamond|Signature|Hunter|Rekall)(?=(.(Cut|Edition|Version)))|\\d{2,3}(th)?.Anniversary)(?:.(Cut|Edition|Version))?(.(Extended|Uncensored|Remastered|Unrated|Uncut|Open.?Matte|IMAX|Fan.?Edit))?|((Uncensored|Remastered|Unrated|Uncut|Open?.Matte|IMAX|Fan.?Edit|Restored|((2|3|4)in1))))))\\b\\)?\n                                                                                                                                                                                               ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 6877usize,
        id: "0b3c09f258df4d5e",
        pattern: "\\/\\s*0(?!(?:[,\\.0-9]|[box]0*[1-9a-f]))",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/ext/Microsoft.CmdPal.Ext.Calc/Helper/CalculateEngine.cs",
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
            "regex parse error:\n    \\/\\s*0(?!(?:[,\\.0-9]|[box]0*[1-9a-f]))\n          ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 6916usize,
        id: "8324552c8732dcdc",
        pattern: "\\:(?<filter>.+?)\\((?<key>.+?)\\)(?=:|\\z)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/CardigannIndexer.cs",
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
            "regex parse error:\n    \\:(?<filter>.+?)\\((?<key>.+?)\\)(?=:|\\z)\n                                   ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 7331usize,
        id: "628f8e00615df674",
        pattern: "\\[(?>\\[(?<c>)|[^\\[\\]]+|\\](?<-c>))*(?(c)(?!))\\]",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/RuTracker.cs",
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
            "regex parse error:\n    \\[(?>\\[(?<c>)|[^\\[\\]]+|\\](?<-c>))*(?(c)(?!))\\]\n        ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 7535usize,
        id: "72875080cddecb98",
        pattern: "\\\\\\\\|\\\\(?!\")",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/sdk/blob/dc0c776d17d3d00a98381d32c2ed3b7f8c749823/src/Cli/dotnet/SlnFileFactory.cs",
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
            "regex parse error:\n    \\\\\\\\|\\\\(?!\")\n           ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 8749usize,
        id: "36f2daea93ef6ca5",
        pattern: "^(%|ceil\\s*\\(|floor\\s*\\(|exp\\s*\\(|max\\s*\\(|min\\s*\\(|abs\\s*\\(|log(?:2|10)?\\s*\\(|logn\\s*\\(|ln\\s*\\(|sqrt\\s*\\(|pow\\s*\\(|root\\s*\\(|factorial\\s*\\(|si?gn\\s*\\(|round\\s*\\(|rand\\s*\\(\\)|randi\\s*\\((?=[^\\)])|sin\\s*\\(|cos\\s*\\(|tan\\s*\\(|arcsin\\s*\\(|arccos\\s*\\(|arctan\\s*\\(|cot\\s*\\(|sec\\s*\\(|csc\\s*\\(|arccot\\s*\\(|arcsec\\s*\\(|arccsc\\s*\\(|sinh\\s*\\(|cosh\\s*\\(|tanh\\s*\\(|arsinh\\s*\\(|arcosh\\s*\\(|artanh\\s*\\(|coth\\s*\\(|sech\\s*\\(|csch\\s*\\(|arcoth\\s*\\(|arsech\\s*\\(|arcsch\\s*\\(|rad\\s*\\(|deg\\s*\\(|grad\\s*\\(|pi|==|~=|&&|\\|\\||((\\d+(?:\\.\\d*)?|\\.\\d+)[eE](-?\\d+))|e|[0-9]|0[xX][0-9a-fA-F]+|0[bB][01]+|0[oO][0-7]+|[\\+\\-\\*\\/\\^\\., \"]|[\\(\\)\\|\\!\\[\\]])+$",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/ext/Microsoft.CmdPal.Ext.Calc/Helper/CalculateHelper.cs",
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
            "regex parse error:\n    ^(%|ceil\\s*\\(|floor\\s*\\(|exp\\s*\\(|max\\s*\\(|min\\s*\\(|abs\\s*\\(|log(?:2|10)?\\s*\\(|logn\\s*\\(|ln\\s*\\(|sqrt\\s*\\(|pow\\s*\\(|root\\s*\\(|factorial\\s*\\(|si?gn\\s*\\(|round\\s*\\(|rand\\s*\\(\\)|randi\\s*\\((?=[^\\)])|sin\\s*\\(|cos\\s*\\(|tan\\s*\\(|arcsin\\s*\\(|arccos\\s*\\(|arctan\\s*\\(|cot\\s*\\(|sec\\s*\\(|csc\\s*\\(|arccot\\s*\\(|arcsec\\s*\\(|arccsc\\s*\\(|sinh\\s*\\(|cosh\\s*\\(|tanh\\s*\\(|arsinh\\s*\\(|arcosh\\s*\\(|artanh\\s*\\(|coth\\s*\\(|sech\\s*\\(|csch\\s*\\(|arcoth\\s*\\(|arsech\\s*\\(|arcsch\\s*\\(|rad\\s*\\(|deg\\s*\\(|grad\\s*\\(|pi|==|~=|&&|\\|\\||((\\d+(?:\\.\\d*)?|\\.\\d+)[eE](-?\\d+))|e|[0-9]|0[xX][0-9a-fA-F]+|0[bB][01]+|0[oO][0-7]+|[\\+\\-\\*\\/\\^\\., \"]|[\\(\\)\\|\\!\\[\\]])+$\n                                                                                                                                                                                             ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 9193usize,
        id: "2456a53ebc1e5d02",
        pattern: "^(?:\\[(?<subgroup>.+?)\\][-_. ])?(?<title>.+?)[-_. ]+?[\\[(](?:S|Season|Saison|Series|Stagione)[-_. ]?(?<season>\\d{1,2}(?![-_. ]?\\d+))(?:[-_. )\\]]|$)+(?<extras>EXTRAS|SUBPACK)?(?!\\\\)",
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
            "regex parse error:\n    ^(?:\\[(?<subgroup>.+?)\\][-_. ])?(?<title>.+?)[-_. ]+?[\\[(](?:S|Season|Saison|Series|Stagione)[-_. ]?(?<season>\\d{1,2}(?![-_. ]?\\d+))(?:[-_. )\\]]|$)+(?<extras>EXTRAS|SUBPACK)?(?!\\\\)\n                                                                                                                         ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 22usize,
        index: 9194usize,
        id: "cdc22fc0940591bd",
        pattern: "^(?:\\[(?<subgroup>.+?)\\][-_. ]?)(?<title>(?![(\\[]).+)(?:[\\[(][^])]).*?(?<hash>\\[\\w{8}\\])(?:$|\\.)",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    ^(?:\\[(?<subgroup>.+?)\\][-_. ]?)(?<title>(?![(\\[]).+)(?:[\\[(][^])]).*?(?<hash>\\[\\w{8}\\])(?:$|\\.)\n                                             ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 23usize,
        index: 9195usize,
        id: "97a954a9097a459e",
        pattern: "^(?:\\[(?<subgroup>.+?)\\][-_. ]?)(?<title>(?![(\\[]).+?)((v)(?:\\d{1,2})(?:([-_. ])))(\\[.*)?(?:[\\[(][^])])?.*?(?<hash>\\[\\w{8}\\])(?:$|\\.)",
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
            "regex parse error:\n    ^(?:\\[(?<subgroup>.+?)\\][-_. ]?)(?<title>(?![(\\[]).+?)((v)(?:\\d{1,2})(?:([-_. ])))(\\[.*)?(?:[\\[(][^])])?.*?(?<hash>\\[\\w{8}\\])(?:$|\\.)\n                                             ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 24usize,
        index: 9196usize,
        id: "ed4bd9aaac55864d",
        pattern: "^(?:\\[(?<subgroup>.+?)\\][-_. ]?)(?<title>(?![(\\[]).+?)(\\[.*).*?(?<hash>\\[\\w{8}\\])(?:$|\\.)",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    ^(?:\\[(?<subgroup>.+?)\\][-_. ]?)(?<title>(?![(\\[]).+?)(\\[.*).*?(?<hash>\\[\\w{8}\\])(?:$|\\.)\n                                             ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 25usize,
        index: 9198usize,
        id: "fe390c6afa187687",
        pattern: "^(?:\\[(?<subgroup>.+?)\\][-_. ]?)(?<title>(?![(\\[]).+?)\\s*\\((?<year>(1(8|9)|20)\\d{2})\\).*?(?<hash>\\[\\w{8}\\])?(?:$|\\.)",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    ^(?:\\[(?<subgroup>.+?)\\][-_. ]?)(?<title>(?![(\\[]).+?)\\s*\\((?<year>(1(8|9)|20)\\d{2})\\).*?(?<hash>\\[\\w{8}\\])?(?:$|\\.)\n                                             ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 26usize,
        index: 9200usize,
        id: "319aee6ecd66e61c",
        pattern: "^(?:\\[(?<subgroup>.+?)\\][-_. ]?)(?<title>.+?)[-_. ]+?(?<absoluteepisode>\\d{4}(\\.\\d{1,2})?(?!\\d+))",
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
            "regex parse error:\n    ^(?:\\[(?<subgroup>.+?)\\][-_. ]?)(?<title>.+?)[-_. ]+?(?<absoluteepisode>\\d{4}(\\.\\d{1,2})?(?!\\d+))\n                                                                                             ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 27usize,
        index: 9201usize,
        id: "73fb47fccafe92b7",
        pattern: "^(?:\\[(?<subgroup>.+?)\\][-_. ]?)(?<title>.+?)[-_. ]+?\\(?(?<absoluteepisode>\\d{4}(\\.\\d{1,2})?(?!\\d+))[-](?<absoluteepisode>\\d{4}(\\.\\d{1,2})?(?!\\d+))\\)?",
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
            "regex parse error:\n    ^(?:\\[(?<subgroup>.+?)\\][-_. ]?)(?<title>.+?)[-_. ]+?\\(?(?<absoluteepisode>\\d{4}(\\.\\d{1,2})?(?!\\d+))[-](?<absoluteepisode>\\d{4}(\\.\\d{1,2})?(?!\\d+))\\)?\n                                                                                                ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 28usize,
        index: 9202usize,
        id: "19d0d69c37d9aff7",
        pattern: "^(?:\\[(?<subgroup>.+?)\\][-_. ]?)(?<title>.+?)[-_. ]+?\\[(?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?(?!\\d+))\\]",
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
            "regex parse error:\n    ^(?:\\[(?<subgroup>.+?)\\][-_. ]?)(?<title>.+?)[-_. ]+?\\[(?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?(?!\\d+))\\]\n                                                                                                 ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 29usize,
        index: 9210usize,
        id: "a4898b9705bad4a5",
        pattern: "^(?:\\[(?<subgroup>.+?)\\][-_. ]?)?(?<title>.+?)[-_. ]+?(?:Episode[-_. ]+?)(?<absoluteepisode>\\d{1}(\\.\\d{1,2})?(?!\\d+))",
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
            "regex parse error:\n    ^(?:\\[(?<subgroup>.+?)\\][-_. ]?)?(?<title>.+?)[-_. ]+?(?:Episode[-_. ]+?)(?<absoluteepisode>\\d{1}(\\.\\d{1,2})?(?!\\d+))\n                                                                                                                 ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 30usize,
        index: 9346usize,
        id: "1f186d538055641b",
        pattern: "^(?<headerLevel>#+)(( |\\t)*)\\[(?<tocTitle>.+)\\]\\((?<tocLink>(?!http[s]?://).*?)(\\)| \"(?<displayText>.*)\"\\))(?:( |\\t)+#*)?( |\\t)*(\\n|$)",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/docfx/blob/99467658e2303a46aa238e330e8172c341d586de/src/Docfx.Build/TableOfContents/MarkdownTocReader.cs",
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
            "regex parse error:\n    ^(?<headerLevel>#+)(( |\\t)*)\\[(?<tocTitle>.+)\\]\\((?<tocLink>(?!http[s]?://).*?)(\\)| \"(?<displayText>.*)\"\\))(?:( |\\t)+#*)?( |\\t)*(\\n|$)\n                                                                ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 31usize,
        index: 9402usize,
        id: "2256c6abaac8e603",
        pattern: "^(?<title>.+?)(?:(?:_|-|\\s|\\.)+(?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?(?!\\d+)))+(?:[-_. ]+(?<special>special|ova|ovd))?[-_. ]+.*?(?<hash>[(\\[]\\w{8}[)\\]])$",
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
            "regex parse error:\n    ^(?<title>.+?)(?:(?:_|-|\\s|\\.)+(?<absoluteepisode>\\d{2,3}(\\.\\d{1,2})?(?!\\d+)))+(?:[-_. ]+(?<special>special|ova|ovd))?[-_. ]+.*?(?<hash>[(\\[]\\w{8}[)\\]])$\n                                                                         ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_70ca84b576bb4c25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_70CA84B576BB4C25, GROUP_NAME, "count_dotnet_w_70ca84b576bb4c25")]
    #[bench::empty(args = (0usize), setup = setup_native_70ca84b576bb4c25)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_70ca84b576bb4c25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_70ca84b576bb4c25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_70ca84b576bb4c25)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_70ca84b576bb4c25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_70ca84b576bb4c25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_70ca84b576bb4c25)]
    #[bench::zero_run(args = (7usize), setup = setup_native_70ca84b576bb4c25)]
    #[bench::space_run(args = (8usize), setup = setup_native_70ca84b576bb4c25)]
    #[bench::newline_run(args = (9usize), setup = setup_native_70ca84b576bb4c25)]
    #[bench::alternating(args = (10usize), setup = setup_native_70ca84b576bb4c25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_70ca84b576bb4c25)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_70ca84b576bb4c25)]
    fn native_70ca84b576bb4c25(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_70ca84b576bb4c25"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5573f7885917a09b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5573F7885917A09B,
        GROUP_NAME,
        "count_dotnet_d_w_day_d_5573f7885917a09b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5573f7885917a09b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5573f7885917a09b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5573f7885917a09b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5573f7885917a09b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5573f7885917a09b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5573f7885917a09b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5573f7885917a09b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5573f7885917a09b)]
    #[bench::space_run(args = (8usize), setup = setup_native_5573f7885917a09b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5573f7885917a09b)]
    #[bench::alternating(args = (10usize), setup = setup_native_5573f7885917a09b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5573f7885917a09b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5573f7885917a09b)]
    fn native_5573f7885917a09b(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5573f7885917a09b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3758fbd10ed3e159(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3758FBD10ED3E159,
        GROUP_NAME,
        "count_dotnet_d_w_year_d_3758fbd10ed3e159"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3758fbd10ed3e159)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3758fbd10ed3e159)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3758fbd10ed3e159)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3758fbd10ed3e159)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3758fbd10ed3e159)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3758fbd10ed3e159)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3758fbd10ed3e159)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3758fbd10ed3e159)]
    #[bench::space_run(args = (8usize), setup = setup_native_3758fbd10ed3e159)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3758fbd10ed3e159)]
    #[bench::alternating(args = (10usize), setup = setup_native_3758fbd10ed3e159)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3758fbd10ed3e159)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3758fbd10ed3e159)]
    fn native_3758fbd10ed3e159(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3758fbd10ed3e159"
        );
        std::hint::black_box(result)
    }
    fn setup_native_237327bc4b037dbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_237327BC4B037DBB,
        GROUP_NAME,
        "count_dotnet_d_w_month_jan_237327bc4b037dbb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_237327bc4b037dbb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_237327bc4b037dbb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_237327bc4b037dbb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_237327bc4b037dbb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_237327bc4b037dbb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_237327bc4b037dbb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_237327bc4b037dbb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_237327bc4b037dbb)]
    #[bench::space_run(args = (8usize), setup = setup_native_237327bc4b037dbb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_237327bc4b037dbb)]
    #[bench::alternating(args = (10usize), setup = setup_native_237327bc4b037dbb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_237327bc4b037dbb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_237327bc4b037dbb)]
    fn native_237327bc4b037dbb(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_237327bc4b037dbb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4cd18b08bd40b654(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4CD18B08BD40B654,
        GROUP_NAME,
        "count_dotnet_d_w_month_jan_4cd18b08bd40b654"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4cd18b08bd40b654)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4cd18b08bd40b654)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4cd18b08bd40b654)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4cd18b08bd40b654)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4cd18b08bd40b654)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4cd18b08bd40b654)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4cd18b08bd40b654)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4cd18b08bd40b654)]
    #[bench::space_run(args = (8usize), setup = setup_native_4cd18b08bd40b654)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4cd18b08bd40b654)]
    #[bench::alternating(args = (10usize), setup = setup_native_4cd18b08bd40b654)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4cd18b08bd40b654)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4cd18b08bd40b654)]
    fn native_4cd18b08bd40b654(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4cd18b08bd40b654"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9578c4fa7fb35fa2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9578C4FA7FB35FA2,
        GROUP_NAME,
        "count_dotnet_d_w_month_jan_9578c4fa7fb35fa2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9578c4fa7fb35fa2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9578c4fa7fb35fa2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9578c4fa7fb35fa2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9578c4fa7fb35fa2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9578c4fa7fb35fa2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9578c4fa7fb35fa2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9578c4fa7fb35fa2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9578c4fa7fb35fa2)]
    #[bench::space_run(args = (8usize), setup = setup_native_9578c4fa7fb35fa2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9578c4fa7fb35fa2)]
    #[bench::alternating(args = (10usize), setup = setup_native_9578c4fa7fb35fa2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9578c4fa7fb35fa2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9578c4fa7fb35fa2)]
    fn native_9578c4fa7fb35fa2(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9578c4fa7fb35fa2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_05b1dedabe478f84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_05B1DEDABE478F84,
        GROUP_NAME,
        "count_dotnet_pattern_05b1dedabe478f84"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_05b1dedabe478f84)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_05b1dedabe478f84)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_05b1dedabe478f84)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_05b1dedabe478f84)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_05b1dedabe478f84)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_05b1dedabe478f84)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_05b1dedabe478f84)]
    #[bench::zero_run(args = (7usize), setup = setup_native_05b1dedabe478f84)]
    #[bench::space_run(args = (8usize), setup = setup_native_05b1dedabe478f84)]
    #[bench::newline_run(args = (9usize), setup = setup_native_05b1dedabe478f84)]
    #[bench::alternating(args = (10usize), setup = setup_native_05b1dedabe478f84)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_05b1dedabe478f84)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_05b1dedabe478f84)]
    fn native_05b1dedabe478f84(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_05b1dedabe478f84"
        );
        std::hint::black_box(result)
    }
    fn setup_native_49dd2f98cdb11504(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_49DD2F98CDB11504,
        GROUP_NAME,
        "count_dotnet_object_table_form_report_49dd2f98cdb11504"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_49dd2f98cdb11504)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_49dd2f98cdb11504)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_49dd2f98cdb11504)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_49dd2f98cdb11504)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_49dd2f98cdb11504)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_49dd2f98cdb11504)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_49dd2f98cdb11504)]
    #[bench::zero_run(args = (7usize), setup = setup_native_49dd2f98cdb11504)]
    #[bench::space_run(args = (8usize), setup = setup_native_49dd2f98cdb11504)]
    #[bench::newline_run(args = (9usize), setup = setup_native_49dd2f98cdb11504)]
    #[bench::alternating(args = (10usize), setup = setup_native_49dd2f98cdb11504)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_49dd2f98cdb11504)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_49dd2f98cdb11504)]
    fn native_49dd2f98cdb11504(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_49dd2f98cdb11504"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4c6ee9e130f0518f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4C6EE9E130F0518F,
        GROUP_NAME,
        "count_dotnet_im_1_255_1_4c6ee9e130f0518f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4c6ee9e130f0518f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4c6ee9e130f0518f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4c6ee9e130f0518f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4c6ee9e130f0518f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4c6ee9e130f0518f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4c6ee9e130f0518f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4c6ee9e130f0518f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4c6ee9e130f0518f)]
    #[bench::space_run(args = (8usize), setup = setup_native_4c6ee9e130f0518f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4c6ee9e130f0518f)]
    #[bench::alternating(args = (10usize), setup = setup_native_4c6ee9e130f0518f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4c6ee9e130f0518f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4c6ee9e130f0518f)]
    fn native_4c6ee9e130f0518f(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4c6ee9e130f0518f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eca5eb272d3a0864(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ECA5EB272D3A0864,
        GROUP_NAME,
        "count_dotnet_s_s_key_s_eca5eb272d3a0864"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eca5eb272d3a0864)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eca5eb272d3a0864)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eca5eb272d3a0864)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eca5eb272d3a0864)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eca5eb272d3a0864)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eca5eb272d3a0864)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eca5eb272d3a0864)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eca5eb272d3a0864)]
    #[bench::space_run(args = (8usize), setup = setup_native_eca5eb272d3a0864)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eca5eb272d3a0864)]
    #[bench::alternating(args = (10usize), setup = setup_native_eca5eb272d3a0864)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eca5eb272d3a0864)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eca5eb272d3a0864)]
    fn native_eca5eb272d3a0864(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eca5eb272d3a0864"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5e149a99327a1921(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5E149A99327A1921,
        GROUP_NAME,
        "count_dotnet_pattern_5e149a99327a1921"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5e149a99327a1921)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5e149a99327a1921)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5e149a99327a1921)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5e149a99327a1921)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5e149a99327a1921)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5e149a99327a1921)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5e149a99327a1921)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5e149a99327a1921)]
    #[bench::space_run(args = (8usize), setup = setup_native_5e149a99327a1921)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5e149a99327a1921)]
    #[bench::alternating(args = (10usize), setup = setup_native_5e149a99327a1921)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5e149a99327a1921)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5e149a99327a1921)]
    fn native_5e149a99327a1921(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5e149a99327a1921"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9fcbf9c079ffbb49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9FCBF9C079FFBB49,
        GROUP_NAME,
        "count_dotnet_s_ee_d_d_9fcbf9c079ffbb49"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9fcbf9c079ffbb49)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9fcbf9c079ffbb49)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9fcbf9c079ffbb49)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9fcbf9c079ffbb49)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9fcbf9c079ffbb49)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9fcbf9c079ffbb49)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9fcbf9c079ffbb49)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9fcbf9c079ffbb49)]
    #[bench::space_run(args = (8usize), setup = setup_native_9fcbf9c079ffbb49)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9fcbf9c079ffbb49)]
    #[bench::alternating(args = (10usize), setup = setup_native_9fcbf9c079ffbb49)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9fcbf9c079ffbb49)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9fcbf9c079ffbb49)]
    fn native_9fcbf9c079ffbb49(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9fcbf9c079ffbb49"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ebcd726e73b98288(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_EBCD726E73B98288, GROUP_NAME, "count_dotnet_s_ebcd726e73b98288")]
    #[bench::empty(args = (0usize), setup = setup_native_ebcd726e73b98288)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ebcd726e73b98288)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ebcd726e73b98288)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ebcd726e73b98288)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ebcd726e73b98288)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ebcd726e73b98288)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ebcd726e73b98288)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ebcd726e73b98288)]
    #[bench::space_run(args = (8usize), setup = setup_native_ebcd726e73b98288)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ebcd726e73b98288)]
    #[bench::alternating(args = (10usize), setup = setup_native_ebcd726e73b98288)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ebcd726e73b98288)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ebcd726e73b98288)]
    fn native_ebcd726e73b98288(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ebcd726e73b98288"
        );
        std::hint::black_box(result)
    }
    fn setup_native_93e912c35343939c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_93E912C35343939C,
        GROUP_NAME,
        "count_dotnet_ss_d_1_4_93e912c35343939c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_93e912c35343939c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_93e912c35343939c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_93e912c35343939c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_93e912c35343939c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_93e912c35343939c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_93e912c35343939c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_93e912c35343939c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_93e912c35343939c)]
    #[bench::space_run(args = (8usize), setup = setup_native_93e912c35343939c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_93e912c35343939c)]
    #[bench::alternating(args = (10usize), setup = setup_native_93e912c35343939c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_93e912c35343939c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_93e912c35343939c)]
    fn native_93e912c35343939c(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_93e912c35343939c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_132168ce3407abb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_132168CE3407ABB3,
        GROUP_NAME,
        "count_dotnet_c_c_c_132168ce3407abb3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_132168ce3407abb3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_132168ce3407abb3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_132168ce3407abb3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_132168ce3407abb3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_132168ce3407abb3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_132168ce3407abb3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_132168ce3407abb3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_132168ce3407abb3)]
    #[bench::space_run(args = (8usize), setup = setup_native_132168ce3407abb3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_132168ce3407abb3)]
    #[bench::alternating(args = (10usize), setup = setup_native_132168ce3407abb3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_132168ce3407abb3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_132168ce3407abb3)]
    fn native_132168ce3407abb3(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_132168ce3407abb3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_57206dc97806e1ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_57206DC97806E1AB,
        GROUP_NAME,
        "count_dotnet_b_edition_recut_extended_57206dc97806e1ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_57206dc97806e1ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_57206dc97806e1ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_57206dc97806e1ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_57206dc97806e1ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_57206dc97806e1ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_57206dc97806e1ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_57206dc97806e1ab)]
    #[bench::zero_run(args = (7usize), setup = setup_native_57206dc97806e1ab)]
    #[bench::space_run(args = (8usize), setup = setup_native_57206dc97806e1ab)]
    #[bench::newline_run(args = (9usize), setup = setup_native_57206dc97806e1ab)]
    #[bench::alternating(args = (10usize), setup = setup_native_57206dc97806e1ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_57206dc97806e1ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_57206dc97806e1ab)]
    fn native_57206dc97806e1ab(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_57206dc97806e1ab"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0b3c09f258df4d5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0B3C09F258DF4D5E,
        GROUP_NAME,
        "count_dotnet_s_0_0_9_0b3c09f258df4d5e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0b3c09f258df4d5e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0b3c09f258df4d5e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0b3c09f258df4d5e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0b3c09f258df4d5e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0b3c09f258df4d5e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0b3c09f258df4d5e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0b3c09f258df4d5e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0b3c09f258df4d5e)]
    #[bench::space_run(args = (8usize), setup = setup_native_0b3c09f258df4d5e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0b3c09f258df4d5e)]
    #[bench::alternating(args = (10usize), setup = setup_native_0b3c09f258df4d5e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0b3c09f258df4d5e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0b3c09f258df4d5e)]
    fn native_0b3c09f258df4d5e(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0b3c09f258df4d5e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8324552c8732dcdc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8324552C8732DCDC,
        GROUP_NAME,
        "count_dotnet_filter_key_z_8324552c8732dcdc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8324552c8732dcdc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8324552c8732dcdc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8324552c8732dcdc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8324552c8732dcdc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8324552c8732dcdc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8324552c8732dcdc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8324552c8732dcdc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8324552c8732dcdc)]
    #[bench::space_run(args = (8usize), setup = setup_native_8324552c8732dcdc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8324552c8732dcdc)]
    #[bench::alternating(args = (10usize), setup = setup_native_8324552c8732dcdc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8324552c8732dcdc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8324552c8732dcdc)]
    fn native_8324552c8732dcdc(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8324552c8732dcdc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_628f8e00615df674(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_628F8E00615DF674,
        GROUP_NAME,
        "count_dotnet_c_c_c_628f8e00615df674"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_628f8e00615df674)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_628f8e00615df674)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_628f8e00615df674)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_628f8e00615df674)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_628f8e00615df674)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_628f8e00615df674)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_628f8e00615df674)]
    #[bench::zero_run(args = (7usize), setup = setup_native_628f8e00615df674)]
    #[bench::space_run(args = (8usize), setup = setup_native_628f8e00615df674)]
    #[bench::newline_run(args = (9usize), setup = setup_native_628f8e00615df674)]
    #[bench::alternating(args = (10usize), setup = setup_native_628f8e00615df674)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_628f8e00615df674)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_628f8e00615df674)]
    fn native_628f8e00615df674(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_628f8e00615df674"
        );
        std::hint::black_box(result)
    }
    fn setup_native_72875080cddecb98(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_72875080CDDECB98,
        GROUP_NAME,
        "count_dotnet_pattern_72875080cddecb98"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_72875080cddecb98)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_72875080cddecb98)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_72875080cddecb98)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_72875080cddecb98)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_72875080cddecb98)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_72875080cddecb98)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_72875080cddecb98)]
    #[bench::zero_run(args = (7usize), setup = setup_native_72875080cddecb98)]
    #[bench::space_run(args = (8usize), setup = setup_native_72875080cddecb98)]
    #[bench::newline_run(args = (9usize), setup = setup_native_72875080cddecb98)]
    #[bench::alternating(args = (10usize), setup = setup_native_72875080cddecb98)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_72875080cddecb98)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_72875080cddecb98)]
    fn native_72875080cddecb98(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_72875080cddecb98"
        );
        std::hint::black_box(result)
    }
    fn setup_native_36f2daea93ef6ca5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_36F2DAEA93EF6CA5,
        GROUP_NAME,
        "count_dotnet_ceil_s_floor_s_36f2daea93ef6ca5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_36f2daea93ef6ca5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_36f2daea93ef6ca5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_36f2daea93ef6ca5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_36f2daea93ef6ca5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_36f2daea93ef6ca5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_36f2daea93ef6ca5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_36f2daea93ef6ca5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_36f2daea93ef6ca5)]
    #[bench::space_run(args = (8usize), setup = setup_native_36f2daea93ef6ca5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_36f2daea93ef6ca5)]
    #[bench::alternating(args = (10usize), setup = setup_native_36f2daea93ef6ca5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_36f2daea93ef6ca5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_36f2daea93ef6ca5)]
    fn native_36f2daea93ef6ca5(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_36f2daea93ef6ca5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2456a53ebc1e5d02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2456A53EBC1E5D02,
        GROUP_NAME,
        "count_dotnet_subgroup_title_s_season_2456a53ebc1e5d02"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2456a53ebc1e5d02)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2456a53ebc1e5d02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2456a53ebc1e5d02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2456a53ebc1e5d02)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2456a53ebc1e5d02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2456a53ebc1e5d02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2456a53ebc1e5d02)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2456a53ebc1e5d02)]
    #[bench::space_run(args = (8usize), setup = setup_native_2456a53ebc1e5d02)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2456a53ebc1e5d02)]
    #[bench::alternating(args = (10usize), setup = setup_native_2456a53ebc1e5d02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2456a53ebc1e5d02)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2456a53ebc1e5d02)]
    fn native_2456a53ebc1e5d02(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2456a53ebc1e5d02"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cdc22fc0940591bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CDC22FC0940591BD,
        GROUP_NAME,
        "count_dotnet_subgroup_title_hash_w_cdc22fc0940591bd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cdc22fc0940591bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cdc22fc0940591bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cdc22fc0940591bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cdc22fc0940591bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cdc22fc0940591bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cdc22fc0940591bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cdc22fc0940591bd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cdc22fc0940591bd)]
    #[bench::space_run(args = (8usize), setup = setup_native_cdc22fc0940591bd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cdc22fc0940591bd)]
    #[bench::alternating(args = (10usize), setup = setup_native_cdc22fc0940591bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cdc22fc0940591bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cdc22fc0940591bd)]
    fn native_cdc22fc0940591bd(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cdc22fc0940591bd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_97a954a9097a459e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_97A954A9097A459E,
        GROUP_NAME,
        "count_dotnet_subgroup_title_v_d_97a954a9097a459e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_97a954a9097a459e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_97a954a9097a459e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_97a954a9097a459e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_97a954a9097a459e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_97a954a9097a459e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_97a954a9097a459e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_97a954a9097a459e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_97a954a9097a459e)]
    #[bench::space_run(args = (8usize), setup = setup_native_97a954a9097a459e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_97a954a9097a459e)]
    #[bench::alternating(args = (10usize), setup = setup_native_97a954a9097a459e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_97a954a9097a459e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_97a954a9097a459e)]
    fn native_97a954a9097a459e(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_97a954a9097a459e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ed4bd9aaac55864d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ED4BD9AAAC55864D,
        GROUP_NAME,
        "count_dotnet_subgroup_title_hash_w_ed4bd9aaac55864d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ed4bd9aaac55864d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ed4bd9aaac55864d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ed4bd9aaac55864d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ed4bd9aaac55864d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ed4bd9aaac55864d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ed4bd9aaac55864d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ed4bd9aaac55864d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ed4bd9aaac55864d)]
    #[bench::space_run(args = (8usize), setup = setup_native_ed4bd9aaac55864d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ed4bd9aaac55864d)]
    #[bench::alternating(args = (10usize), setup = setup_native_ed4bd9aaac55864d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ed4bd9aaac55864d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ed4bd9aaac55864d)]
    fn native_ed4bd9aaac55864d(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ed4bd9aaac55864d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fe390c6afa187687(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FE390C6AFA187687,
        GROUP_NAME,
        "count_dotnet_subgroup_title_s_year_fe390c6afa187687"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fe390c6afa187687)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fe390c6afa187687)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fe390c6afa187687)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fe390c6afa187687)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fe390c6afa187687)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fe390c6afa187687)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fe390c6afa187687)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fe390c6afa187687)]
    #[bench::space_run(args = (8usize), setup = setup_native_fe390c6afa187687)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fe390c6afa187687)]
    #[bench::alternating(args = (10usize), setup = setup_native_fe390c6afa187687)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fe390c6afa187687)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fe390c6afa187687)]
    fn native_fe390c6afa187687(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fe390c6afa187687"
        );
        std::hint::black_box(result)
    }
    fn setup_native_319aee6ecd66e61c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_319AEE6ECD66E61C,
        GROUP_NAME,
        "count_dotnet_subgroup_title_absoluteepiso_319aee6ecd66e61c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_319aee6ecd66e61c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_319aee6ecd66e61c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_319aee6ecd66e61c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_319aee6ecd66e61c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_319aee6ecd66e61c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_319aee6ecd66e61c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_319aee6ecd66e61c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_319aee6ecd66e61c)]
    #[bench::space_run(args = (8usize), setup = setup_native_319aee6ecd66e61c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_319aee6ecd66e61c)]
    #[bench::alternating(args = (10usize), setup = setup_native_319aee6ecd66e61c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_319aee6ecd66e61c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_319aee6ecd66e61c)]
    fn native_319aee6ecd66e61c(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_319aee6ecd66e61c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_73fb47fccafe92b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_73FB47FCCAFE92B7,
        GROUP_NAME,
        "count_dotnet_subgroup_title_absoluteepiso_73fb47fccafe92b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_73fb47fccafe92b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_73fb47fccafe92b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_73fb47fccafe92b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_73fb47fccafe92b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_73fb47fccafe92b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_73fb47fccafe92b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_73fb47fccafe92b7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_73fb47fccafe92b7)]
    #[bench::space_run(args = (8usize), setup = setup_native_73fb47fccafe92b7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_73fb47fccafe92b7)]
    #[bench::alternating(args = (10usize), setup = setup_native_73fb47fccafe92b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_73fb47fccafe92b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_73fb47fccafe92b7)]
    fn native_73fb47fccafe92b7(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_73fb47fccafe92b7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_19d0d69c37d9aff7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_19D0D69C37D9AFF7,
        GROUP_NAME,
        "count_dotnet_subgroup_title_absoluteepiso_19d0d69c37d9aff7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_19d0d69c37d9aff7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_19d0d69c37d9aff7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_19d0d69c37d9aff7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_19d0d69c37d9aff7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_19d0d69c37d9aff7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_19d0d69c37d9aff7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_19d0d69c37d9aff7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_19d0d69c37d9aff7)]
    #[bench::space_run(args = (8usize), setup = setup_native_19d0d69c37d9aff7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_19d0d69c37d9aff7)]
    #[bench::alternating(args = (10usize), setup = setup_native_19d0d69c37d9aff7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_19d0d69c37d9aff7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_19d0d69c37d9aff7)]
    fn native_19d0d69c37d9aff7(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_19d0d69c37d9aff7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a4898b9705bad4a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A4898B9705BAD4A5,
        GROUP_NAME,
        "count_dotnet_subgroup_title_episode_absol_a4898b9705bad4a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a4898b9705bad4a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a4898b9705bad4a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a4898b9705bad4a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a4898b9705bad4a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a4898b9705bad4a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a4898b9705bad4a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a4898b9705bad4a5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a4898b9705bad4a5)]
    #[bench::space_run(args = (8usize), setup = setup_native_a4898b9705bad4a5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a4898b9705bad4a5)]
    #[bench::alternating(args = (10usize), setup = setup_native_a4898b9705bad4a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a4898b9705bad4a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a4898b9705bad4a5)]
    fn native_a4898b9705bad4a5(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a4898b9705bad4a5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1f186d538055641b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1F186D538055641B,
        GROUP_NAME,
        "count_dotnet_headerlevel_t_toctitle_tocli_1f186d538055641b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1f186d538055641b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1f186d538055641b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1f186d538055641b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1f186d538055641b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1f186d538055641b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1f186d538055641b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1f186d538055641b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1f186d538055641b)]
    #[bench::space_run(args = (8usize), setup = setup_native_1f186d538055641b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1f186d538055641b)]
    #[bench::alternating(args = (10usize), setup = setup_native_1f186d538055641b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1f186d538055641b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1f186d538055641b)]
    fn native_1f186d538055641b(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1f186d538055641b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2256c6abaac8e603(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2256C6ABAAC8E603,
        GROUP_NAME,
        "count_dotnet_title_s_absoluteepisode_d_2256c6abaac8e603"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2256c6abaac8e603)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2256c6abaac8e603)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2256c6abaac8e603)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2256c6abaac8e603)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2256c6abaac8e603)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2256c6abaac8e603)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2256c6abaac8e603)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2256c6abaac8e603)]
    #[bench::space_run(args = (8usize), setup = setup_native_2256c6abaac8e603)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2256c6abaac8e603)]
    #[bench::alternating(args = (10usize), setup = setup_native_2256c6abaac8e603)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2256c6abaac8e603)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2256c6abaac8e603)]
    fn native_2256c6abaac8e603(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2256c6abaac8e603"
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
                criterion::BenchmarkId::new(NATIVE_70CA84B576BB4C25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_70ca84b576bb4c25(regime);
                    bencher.iter(|| native_70ca84b576bb4c25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5573F7885917A09B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5573f7885917a09b(regime);
                    bencher.iter(|| native_5573f7885917a09b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3758FBD10ED3E159.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3758fbd10ed3e159(regime);
                    bencher.iter(|| native_3758fbd10ed3e159(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_237327BC4B037DBB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_237327bc4b037dbb(regime);
                    bencher.iter(|| native_237327bc4b037dbb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4CD18B08BD40B654.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4cd18b08bd40b654(regime);
                    bencher.iter(|| native_4cd18b08bd40b654(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9578C4FA7FB35FA2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9578c4fa7fb35fa2(regime);
                    bencher.iter(|| native_9578c4fa7fb35fa2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_05B1DEDABE478F84.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_05b1dedabe478f84(regime);
                    bencher.iter(|| native_05b1dedabe478f84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_49DD2F98CDB11504.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_49dd2f98cdb11504(regime);
                    bencher.iter(|| native_49dd2f98cdb11504(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4C6EE9E130F0518F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4c6ee9e130f0518f(regime);
                    bencher.iter(|| native_4c6ee9e130f0518f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ECA5EB272D3A0864.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eca5eb272d3a0864(regime);
                    bencher.iter(|| native_eca5eb272d3a0864(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5E149A99327A1921.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5e149a99327a1921(regime);
                    bencher.iter(|| native_5e149a99327a1921(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9FCBF9C079FFBB49.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9fcbf9c079ffbb49(regime);
                    bencher.iter(|| native_9fcbf9c079ffbb49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EBCD726E73B98288.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ebcd726e73b98288(regime);
                    bencher.iter(|| native_ebcd726e73b98288(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_93E912C35343939C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_93e912c35343939c(regime);
                    bencher.iter(|| native_93e912c35343939c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_132168CE3407ABB3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_132168ce3407abb3(regime);
                    bencher.iter(|| native_132168ce3407abb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_57206DC97806E1AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_57206dc97806e1ab(regime);
                    bencher.iter(|| native_57206dc97806e1ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0B3C09F258DF4D5E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0b3c09f258df4d5e(regime);
                    bencher.iter(|| native_0b3c09f258df4d5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8324552C8732DCDC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8324552c8732dcdc(regime);
                    bencher.iter(|| native_8324552c8732dcdc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_628F8E00615DF674.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_628f8e00615df674(regime);
                    bencher.iter(|| native_628f8e00615df674(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_72875080CDDECB98.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_72875080cddecb98(regime);
                    bencher.iter(|| native_72875080cddecb98(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_36F2DAEA93EF6CA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_36f2daea93ef6ca5(regime);
                    bencher.iter(|| native_36f2daea93ef6ca5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2456A53EBC1E5D02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2456a53ebc1e5d02(regime);
                    bencher.iter(|| native_2456a53ebc1e5d02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CDC22FC0940591BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cdc22fc0940591bd(regime);
                    bencher.iter(|| native_cdc22fc0940591bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_97A954A9097A459E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_97a954a9097a459e(regime);
                    bencher.iter(|| native_97a954a9097a459e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ED4BD9AAAC55864D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ed4bd9aaac55864d(regime);
                    bencher.iter(|| native_ed4bd9aaac55864d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FE390C6AFA187687.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fe390c6afa187687(regime);
                    bencher.iter(|| native_fe390c6afa187687(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_319AEE6ECD66E61C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_319aee6ecd66e61c(regime);
                    bencher.iter(|| native_319aee6ecd66e61c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_73FB47FCCAFE92B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_73fb47fccafe92b7(regime);
                    bencher.iter(|| native_73fb47fccafe92b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_19D0D69C37D9AFF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_19d0d69c37d9aff7(regime);
                    bencher.iter(|| native_19d0d69c37d9aff7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A4898B9705BAD4A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a4898b9705bad4a5(regime);
                    bencher.iter(|| native_a4898b9705bad4a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1F186D538055641B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1f186d538055641b(regime);
                    bencher.iter(|| native_1f186d538055641b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2256C6ABAAC8E603.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2256c6abaac8e603(regime);
                    bencher.iter(|| native_2256c6abaac8e603(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_70CA84B576BB4C25 , NATIVE_5573F7885917A09B , NATIVE_3758FBD10ED3E159 , NATIVE_237327BC4B037DBB , NATIVE_4CD18B08BD40B654 , NATIVE_9578C4FA7FB35FA2 , NATIVE_05B1DEDABE478F84 , NATIVE_49DD2F98CDB11504 , NATIVE_4C6EE9E130F0518F , NATIVE_ECA5EB272D3A0864 , NATIVE_5E149A99327A1921 , NATIVE_9FCBF9C079FFBB49 , NATIVE_EBCD726E73B98288 , NATIVE_93E912C35343939C , NATIVE_132168CE3407ABB3 , NATIVE_57206DC97806E1AB , NATIVE_0B3C09F258DF4D5E , NATIVE_8324552C8732DCDC , NATIVE_628F8E00615DF674 , NATIVE_72875080CDDECB98 , NATIVE_36F2DAEA93EF6CA5 , NATIVE_2456A53EBC1E5D02 , NATIVE_CDC22FC0940591BD , NATIVE_97A954A9097A459E , NATIVE_ED4BD9AAAC55864D , NATIVE_FE390C6AFA187687 , NATIVE_319AEE6ECD66E61C , NATIVE_73FB47FCCAFE92B7 , NATIVE_19D0D69C37D9AFF7 , NATIVE_A4898B9705BAD4A5 , NATIVE_1F186D538055641B , NATIVE_2256C6ABAAC8E603] , } , } ,);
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
