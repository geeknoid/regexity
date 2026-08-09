//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_nested_repeat_unicode_anchored_001";
regexity::regex!(
    Native0,
    "^((?<file>.*)\\((?<line>\\d*)(,(?<column>\\d*))?\\)\\s){0,}(?<level>\\w+)\\sCS(?<number>\\d*):\\s(?<message>.*)",
    dialect = DotNet
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "^((?<file>.*)\\((?<line>\\d*)(,(?<column>\\d*))?\\)\\s){0,}(?<level>\\w+)\\sCS(?<number>\\d*):\\s(?<message>.*)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^(\\s*(\\S+)\\s*)*", dialect = DotNet);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^(\\s*(\\S+)\\s*)*", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^\\s*([\\w\\.\\-_]+)\\s*[=:]\\s*(.*?)\\s*([#;].*)?$",
    dialect = DotNet
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^\\s*([\\w\\.\\-_]+)\\s*[=:]\\s*(.*?)\\s*([#;].*)?$",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^\\s*(((?<ORIGIN>(((\\d+>)?[a-zA-Z]?:[^:]*)|([^:]*))):)|())(?<SUBCATEGORY>(()|([^:]*? )))(?<CATEGORY>(error|warning))( \\s*(?<CODE>[^: ]*))?\\s*:(?<TEXT>.*)$",
    dialect = DotNet
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "^\\s*(((?<ORIGIN>(((\\d+>)?[a-zA-Z]?:[^:]*)|([^:]*))):)|())(?<SUBCATEGORY>(()|([^:]*? )))(?<CATEGORY>(error|warning))( \\s*(?<CODE>[^: ]*))?\\s*:(?<TEXT>.*)$",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^\\s*(?:[a-z0-9-]+)(?:\\s*,\\s*[a-z0-9-]+)*\\s*$",
    dialect = DotNet
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^\\s*(?:[a-z0-9-]+)(?:\\s*,\\s*[a-z0-9-]+)*\\s*$",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^\\s*((?<file>.*)\\s?\\((?<line>\\d*)(,(?<column>\\d*))?\\) : )?(?<level>\\w+) :? ?(?<number>[^:]*): (?<message>.*)$",
    dialect = DotNet
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^\\s*((?<file>.*)\\s?\\((?<line>\\d*)(,(?<column>\\d*))?\\) : )?(?<level>\\w+) :? ?(?<number>[^:]*): (?<message>.*)$",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^\\s*\\[(([^#;]|\\\\#|\\\\;)+)\\]\\s*([#;].*)?$",
    dialect = DotNet
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "^\\s*\\[(([^#;]|\\\\#|\\\\;)+)\\]\\s*([#;].*)?$",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^\\s*\\.(\\w+)(\\s+(\\S.*))?\\s*$",
    dialect = DotNet
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^\\s*\\.(\\w+)(\\s+(\\S.*))?\\s*$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^(?<scheme>[a-zA-Z][a-zA-Z0-9+._\\-]+:/{0,2})??[^/\\\\]*@",
    dialect = DotNet
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "^(?<scheme>[a-zA-Z][a-zA-Z0-9+._\\-]+:/{0,2})??[^/\\\\]*@",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^((?<scheme>[^:/?#]+):)?(//(?<authority>[^/?#]*))?(?<path>[^?#]*)(\\?(?<query>[^#]*))?(#(?<fragment>.*))?$",
    dialect = DotNet
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^((?<scheme>[^:/?#]+):)?(//(?<authority>[^/?#]*))?(?<path>[^?#]*)(\\?(?<query>[^#]*))?(#(?<fragment>.*))?$",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^(\\d+>)?(?<FILENAME>.*)\\((?<LOCATION>[\\,,0-9,-]*)\\)\\s*$",
    dialect = DotNet
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^(\\d+>)?(?<FILENAME>.*)\\((?<LOCATION>[\\,,0-9,-]*)\\)\\s*$",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^(\\s*(?<file>.*)?\\((?<line>\\d*)(,(?<column>\\d*))?\\)\\s+)?:\\s*(?<level>Error|Warning)?\\s*(?<number>.*):\\s(?<message>.*)",
    dialect = DotNet
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^(\\s*(?<file>.*)?\\((?<line>\\d*)(,(?<column>\\d*))?\\)\\s+)?:\\s*(?<level>Error|Warning)?\\s*(?<number>.*):\\s(?<message>.*)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^(?<scheme>.*://)?(?<host>[^:]*)(?<port>:[0-9]{1,5})?$",
    dialect = DotNet
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^(?<scheme>.*://)?(?<host>[^:]*)(?<port>:[0-9]{1,5})?$",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^(?<preLabel>(?:0|[1-9]\\d*|\\d*[a-zA-Z-][0-9a-zA-Z-]*)(?:\\.(?:0|[1-9]\\d*|\\d*[a-zA-Z-][0-9a-zA-Z-]*))*)?(?:\\+(?<buildLabel>[0-9a-zA-Z-]+(?:\\.[0-9a-zA-Z-]+)*))?$",
    dialect = DotNet
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^(?<preLabel>(?:0|[1-9]\\d*|\\d*[a-zA-Z-][0-9a-zA-Z-]*)(?:\\.(?:0|[1-9]\\d*|\\d*[a-zA-Z-][0-9a-zA-Z-]*))*)?(?:\\+(?<buildLabel>[0-9a-zA-Z-]+(?:\\.[0-9a-zA-Z-]+)*))?$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^(?:[a-zA-Z][a-zA-Z0-9+\\-.]*://)?([^/:]+)",
    dialect = DotNet
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^(?:[a-zA-Z][a-zA-Z0-9+\\-.]*://)?([^/:]+)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^(?:\\[(?<subgroup>.+?)\\][-_. ]?)?(?<title>.+?)(?:(?:_|-|\\s|\\.)+(?:e|ep)(?<absoluteepisode>(\\d{3}|\\d{4})(\\.\\d{1,2})?))+[-_. ].*?(?<hash>[(\\[]\\w{8}[)\\]])?$",
    dialect = DotNet
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "^(?:\\[(?<subgroup>.+?)\\][-_. ]?)?(?<title>.+?)(?:(?:_|-|\\s|\\.)+(?:e|ep)(?<absoluteepisode>(\\d{3}|\\d{4})(\\.\\d{1,2})?))+[-_. ].*?(?<hash>[(\\[]\\w{8}[)\\]])?$",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^(?:\\[(?<subgroup>.+?)\\][-_. ]?)?(?<title>.+?)(?:(?:_|-|\\s|\\.)+(?:e|ep)(?<absoluteepisode>\\d{2,4}(\\.\\d{1,2})?))+[-_. ].*?(?<hash>[(\\[]\\w{8}[)\\]])?$",
    dialect = DotNet
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "^(?:\\[(?<subgroup>.+?)\\][-_. ]?)?(?<title>.+?)(?:(?:_|-|\\s|\\.)+(?:e|ep)(?<absoluteepisode>\\d{2,4}(\\.\\d{1,2})?))+[-_. ].*?(?<hash>[(\\[]\\w{8}[)\\]])?$",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^-?(\\d+\\.)?\\d{2}:\\d{2}:\\d{2}(\\.\\d{1,7})?$",
    dialect = DotNet
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^-?(\\d+\\.)?\\d{2}:\\d{2}:\\d{2}(\\.\\d{1,7})?$",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^[\\p{L}\\p{Nl}_][\\p{L}\\p{Nl}\\p{Nd}\\p{Pc}\\p{Mn}\\p{Mc}\\p{Cf}_]*(?:\\.[\\p{L}\\p{Nl}_][\\p{L}\\p{Nl}\\p{Nd}\\p{Pc}\\p{Mn}\\p{Mc}\\p{Cf}_]*)*$",
    dialect = DotNet
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^[\\p{L}\\p{Nl}_][\\p{L}\\p{Nl}\\p{Nd}\\p{Pc}\\p{Mn}\\p{Mc}\\p{Cf}_]*(?:\\.[\\p{L}\\p{Nl}_][\\p{L}\\p{Nl}\\p{Nd}\\p{Pc}\\p{Mn}\\p{Mc}\\p{Cf}_]*)*$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^refs/tags/(?<tagName>v(?<mainVersion>\\d+\\.\\d+\\.\\d+)(?:-(?<previewVersion>.+))?)$",
    dialect = DotNet
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "^refs/tags/(?<tagName>v(?<mainVersion>\\d+\\.\\d+\\.\\d+)(?:-(?<previewVersion>.+))?)$",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^\\[(?<subgroup>.+?)\\][-_. ]?(?<title>.+?)(?:[-_. ]+(?<special>special|ova|ovd|ncop|nced)).*?(?<hash>[(\\[]\\w{8}[)\\]])?(?:$|\\.mkv)",
    dialect = DotNet
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "^\\[(?<subgroup>.+?)\\][-_. ]?(?<title>.+?)(?:[-_. ]+(?<special>special|ova|ovd|ncop|nced)).*?(?<hash>[(\\[]\\w{8}[)\\]])?(?:$|\\.mkv)",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "^Username=(?<user>.*?);\\s*Password=(?<pass>.*?)(?:;ValidAuthenticationTypes=(?<authTypes>.*?))?$",
    dialect = DotNet
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "^Username=(?<user>.*?);\\s*Password=(?<pass>.*?)(?:;ValidAuthenticationTypes=(?<authTypes>.*?))?$",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^\\{\\s*(?:(\\w+):)?(\\w+)\\s*\\}$",
    dialect = DotNet
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^\\{\\s*(?:(\\w+):)?(\\w+)\\s*\\}$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^l(ist)?(\\s+(?<start>\\S+))?(\\s+(?<count>\\S+))?$",
    dialect = DotNet
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^l(ist)?(\\s+(?<start>\\S+))?(\\s+(?<count>\\S+))?$",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\bS\\d{1,2}(?:E\\d{1,2})?\\b", dialect = DotNet);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\bS\\d{1,2}(?:E\\d{1,2})?\\b", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "[^\\/\\\\]+?(\\.[^\\/\\\\\\n.]+)?$",
    dialect = DotNet
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "[^\\/\\\\]+?(\\.[^\\/\\\\\\n.]+)?$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "(\\r\\n)+## Installer Hashes(\\r\\n.*)+$",
    dialect = DotNet
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "(\\r\\n)+## Installer Hashes(\\r\\n.*)+$",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "\\W(S\\d\\d?E)?\\d?\\d$", dialect = DotNet);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\W(S\\d\\d?E)?\\d?\\d$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "S(?<season>\\d{1,3})(?:E(?<episode>\\d{1,3}))?$",
    dialect = DotNet
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "S(?<season>\\d{1,3})(?:E(?<episode>\\d{1,3}))?$",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "\\[(.*?)(?: \\(.*?\\))? из (.*?)\\]$",
    dialect = DotNet
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "\\[(.*?)(?: \\(.*?\\))? из (.*?)\\]$",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "\n                ^                                           # Beginning of line\n                (\\d+>)?                                     # Optional ddd> project number prefix\n                (?<FILENAME>.*)                             # Match anything.\n                \\(                                          # Find a parenthesis.\n                (?<LOCATION>[\\,,0-9,-]*)                    # Match any combination of numbers and ',' and '-'\n                \\)\\s*                                       # Find the closing paren then any amount of spaces.\n                $                                           # End-of-line",
    dialect = DotNet
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "\n                ^                                           # Beginning of line\n                (\\d+>)?                                     # Optional ddd> project number prefix\n                (?<FILENAME>.*)                             # Match anything.\n                \\(                                          # Find a parenthesis.\n                (?<LOCATION>[\\,,0-9,-]*)                    # Match any combination of numbers and ',' and '-'\n                \\)\\s*                                       # Find the closing paren then any amount of spaces.\n                $                                           # End-of-line",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "\n\t\t\t^\n\t\t\t(\\s*(?<file>[^\\(]+)                         # filename (optional)\n\t\t\t (\\((?<line>\\d*)(,(?<column>\\d*[\\+]*))?\\))? # line+column (optional)\n\t\t\t :\\s+)?\n\t\t\t(?<level>\\w+)                               # error|warning\n\t\t\t\\s+\n\t\t\t(?<number>[^:]*\\d)                          # CS1234\n\t\t\t:\n\t\t\t\\s*\n\t\t\t(?<message>.*)$",
    dialect = DotNet
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "\n\t\t\t^\n\t\t\t(\\s*(?<file>[^\\(]+)                         # filename (optional)\n\t\t\t (\\((?<line>\\d*)(,(?<column>\\d*[\\+]*))?\\))? # line+column (optional)\n\t\t\t :\\s+)?\n\t\t\t(?<level>\\w+)                               # error|warning\n\t\t\t\\s+\n\t\t\t(?<number>[^:]*\\d)                          # CS1234\n\t\t\t:\n\t\t\t\\s*\n\t\t\t(?<message>.*)$",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 8783usize,
        id: "18af00904fa95a4a",
        pattern: "^((?<file>.*)\\((?<line>\\d*)(,(?<column>\\d*))?\\)\\s){0,}(?<level>\\w+)\\sCS(?<number>\\d*):\\s(?<message>.*)",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/class/Cscompmgd/Microsoft.CSharp/Compiler.cs",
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
        index: 10026usize,
        id: "5ae91a75b6a57089",
        pattern: "^(\\s*(\\S+)\\s*)*",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/runtime/blob/cd254340926a9de135f596224d5d4daff12c2395/src/coreclr/inc/CrstTypeTool/CrstTypeTool.cs",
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
        index: 12084usize,
        id: "aedb8c9130cbaa8d",
        pattern: "^\\s*([\\w\\.\\-_]+)\\s*[=:]\\s*(.*?)\\s*([#;].*)?$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/roslyn/blob/db9d3ac1849fe38e93508992e76309063da6ed4c/src/Compilers/Core/Portable/CommandLine/AnalyzerConfig.cs",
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
        index: 12037usize,
        id: "c33522c12ef425ad",
        pattern: "^\\s*(((?<ORIGIN>(((\\d+>)?[a-zA-Z]?:[^:]*)|([^:]*))):)|())(?<SUBCATEGORY>(()|([^:]*? )))(?<CATEGORY>(error|warning))( \\s*(?<CODE>[^: ]*))?\\s*:(?<TEXT>.*)$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/msbuild/blob/b75ae9ed59e4e35f38950070c886d20019fe7afd/src/Shared/CanonicalError.cs",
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
        index: 12057usize,
        id: "dbb6f4cf463f808d",
        pattern: "^\\s*(?:[a-z0-9-]+)(?:\\s*,\\s*[a-z0-9-]+)*\\s*$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/docfx/blob/99467658e2303a46aa238e330e8172c341d586de/src/Docfx.MarkdigEngine.Extensions/TripleColon/ZoneExtension.cs",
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
        index: 12040usize,
        id: "0b4d6c526b2bce49",
        pattern: "^\\s*((?<file>.*)\\s?\\((?<line>\\d*)(,(?<column>\\d*))?\\) : )?(?<level>\\w+) :? ?(?<number>[^:]*): (?<message>.*)$",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/class/Microsoft.Build.Tasks/Microsoft.Build.Tasks/Vbc.cs",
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
        index: 12200usize,
        id: "9f7126d12b6712b0",
        pattern: "^\\s*\\[(([^#;]|\\\\#|\\\\;)+)\\]\\s*([#;].*)?$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/roslyn/blob/db9d3ac1849fe38e93508992e76309063da6ed4c/src/Compilers/Core/Portable/CommandLine/AnalyzerConfig.cs",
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
        index: 12193usize,
        id: "055c36701b2072d8",
        pattern: "^\\s*\\.(\\w+)(\\s+(\\S.*))?\\s*$",
        engine: ".NET Regex",
        url: "https://github.com/PowerShell/PowerShell/blob/5e7d60bac8b5cfe798e92188882a774d19cf1642/src/System.Management.Automation/help/HelpCommentsParser.cs",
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
        index: 9381usize,
        id: "acaddc61d9c624ea",
        pattern: "^(?<scheme>[a-zA-Z][a-zA-Z0-9+._\\-]+:/{0,2})??[^/\\\\]*@",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/Duplicati/Library/Utility/Utility.cs",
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
        index: 8784usize,
        id: "ef8a8737c5a36ca8",
        pattern: "^((?<scheme>[^:/?#]+):)?(//(?<authority>[^/?#]*))?(?<path>[^?#]*)(\\?(?<query>[^#]*))?(#(?<fragment>.*))?$",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/launcher/Plugins/Community.PowerToys.Run.Plugin.VSCodeWorkspaces/WorkspacesHelper/Rfc3986Uri.cs",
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
        index: 9984usize,
        id: "34000ac0d9e55131",
        pattern: "^(\\d+>)?(?<FILENAME>.*)\\((?<LOCATION>[\\,,0-9,-]*)\\)\\s*$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/msbuild/blob/b75ae9ed59e4e35f38950070c886d20019fe7afd/src/Shared/CanonicalError.cs",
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
        index: 10025usize,
        id: "7474686bebff1404",
        pattern: "^(\\s*(?<file>.*)?\\((?<line>\\d*)(,(?<column>\\d*))?\\)\\s+)?:\\s*(?<level>Error|Warning)?\\s*(?<number>.*):\\s(?<message>.*)",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/class/System/Microsoft.VisualBasic/VBCodeGenerator.cs",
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
        index: 9380usize,
        id: "86ee4509da39a24f",
        pattern: "^(?<scheme>.*://)?(?<host>[^:]*)(?<port>:[0-9]{1,5})?$",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/class/referencesource/System/net/System/Net/_WebProxyDataBuilder.cs",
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
        index: 9369usize,
        id: "45c7a0564adf6911",
        pattern: "^(?<preLabel>(?:0|[1-9]\\d*|\\d*[a-zA-Z-][0-9a-zA-Z-]*)(?:\\.(?:0|[1-9]\\d*|\\d*[a-zA-Z-][0-9a-zA-Z-]*))*)?(?:\\+(?<buildLabel>[0-9a-zA-Z-]+(?:\\.[0-9a-zA-Z-]+)*))?$",
        engine: ".NET Regex",
        url: "https://github.com/PowerShell/PowerShell/blob/5e7d60bac8b5cfe798e92188882a774d19cf1642/src/System.Management.Automation/engine/PSVersionInfo.cs",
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
        index: 9157usize,
        id: "85908e1ec9f58f9b",
        pattern: "^(?:[a-zA-Z][a-zA-Z0-9+\\-.]*://)?([^/:]+)",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/Duplicati/Library/Utility/Utility.cs",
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
        index: 9204usize,
        id: "c8d149fdabb92c22",
        pattern: "^(?:\\[(?<subgroup>.+?)\\][-_. ]?)?(?<title>.+?)(?:(?:_|-|\\s|\\.)+(?:e|ep)(?<absoluteepisode>(\\d{3}|\\d{4})(\\.\\d{1,2})?))+[-_. ].*?(?<hash>[(\\[]\\w{8}[)\\]])?$",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
        index: 9205usize,
        id: "3fc07b9b38d87820",
        pattern: "^(?:\\[(?<subgroup>.+?)\\][-_. ]?)?(?<title>.+?)(?:(?:_|-|\\s|\\.)+(?:e|ep)(?<absoluteepisode>\\d{2,4}(\\.\\d{1,2})?))+[-_. ].*?(?<hash>[(\\[]\\w{8}[)\\]])?$",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
        index: 10339usize,
        id: "a7e049936e270690",
        pattern: "^-?(\\d+\\.)?\\d{2}:\\d{2}:\\d{2}(\\.\\d{1,7})?$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/efcore/blob/92af53b4e2f9b761f8aaf2f4b8bd804d2cd39a2c/src/EFCore.Sqlite.Core/Scaffolding/Internal/SqliteDatabaseModelFactory.cs",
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
        index: 11262usize,
        id: "e5b5a27d57911b1f",
        pattern: "^[\\p{L}\\p{Nl}_][\\p{L}\\p{Nl}\\p{Nd}\\p{Pc}\\p{Mn}\\p{Mc}\\p{Cf}_]*(?:\\.[\\p{L}\\p{Nl}_][\\p{L}\\p{Nl}\\p{Nd}\\p{Pc}\\p{Mn}\\p{Mc}\\p{Cf}_]*)*$",
        engine: ".NET Regex",
        url: "https://github.com/PowerShell/PowerShell/blob/5e7d60bac8b5cfe798e92188882a774d19cf1642/src/System.Management.Automation/engine/parser/SemanticChecks.cs",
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
        index: 12823usize,
        id: "0aece23696e03290",
        pattern: "^refs/tags/(?<tagName>v(?<mainVersion>\\d+\\.\\d+\\.\\d+)(?:-(?<previewVersion>.+))?)$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/roslyn/blob/db9d3ac1849fe38e93508992e76309063da6ed4c/src/Tools/dotnet-roslyn-tools/Tool/CreateReleaseTags/SdkReleaseTagger.cs",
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
        index: 11885usize,
        id: "03f8f2f9fcb43dab",
        pattern: "^\\[(?<subgroup>.+?)\\][-_. ]?(?<title>.+?)(?:[-_. ]+(?<special>special|ova|ovd|ncop|nced)).*?(?<hash>[(\\[]\\w{8}[)\\]])?(?:$|\\.mkv)",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
        index: 10887usize,
        id: "029c9570f3e8428c",
        pattern: "^Username=(?<user>.*?);\\s*Password=(?<pass>.*?)(?:;ValidAuthenticationTypes=(?<authTypes>.*?))?$",
        engine: ".NET Regex",
        url: "https://github.com/NuGet/NuGet.Client/blob/baf40afdc54efdcf4a0541dc6bbedc91ad52d5eb/src/NuGet.Core/NuGet.Configuration/PackageSource/PackageSourceProvider.cs",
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
        index: 12328usize,
        id: "e72a8abfe33efffa",
        pattern: "^\\{\\s*(?:(\\w+):)?(\\w+)\\s*\\}$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/maui/blob/90afade36f072e82f5918ebaf91427fb42310caa/src/Controls/src/SourceGen/CSharpExpressionHelpers.cs",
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
        index: 12687usize,
        id: "3719741e1fa082ea",
        pattern: "^l(ist)?(\\s+(?<start>\\S+))?(\\s+(?<count>\\S+))?$",
        engine: ".NET Regex",
        url: "https://github.com/PowerShell/PowerShell/blob/5e7d60bac8b5cfe798e92188882a774d19cf1642/src/System.Management.Automation/engine/debugger/debugger.cs",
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
        index: 7805usize,
        id: "4916dd9f449f7948",
        pattern: "\\bS\\d{1,2}(?:E\\d{1,2})?\\b",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Abstract/PublicBrazilianIndexerBase.cs",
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
        index: 5966usize,
        id: "06e0656b045393c0",
        pattern: "[^\\/\\\\]+?(\\.[^\\/\\\\\\n.]+)?$",
        engine: ".NET Regex",
        url: "https://github.com/jellyfin/jellyfin/blob/904699ba21be3479f6133f3903f87f8adfe81c53/MediaBrowser.MediaEncoding/Encoder/MediaEncoder.cs",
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
        index: 2814usize,
        id: "fc00a3c0bda61817",
        pattern: "(\\r\\n)+## Installer Hashes(\\r\\n.*)+$",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/settings-ui/Settings.UI/SettingsXAML/OOBE/Views/ScoobeReleaseNotesPage.xaml.cs",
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
        index: 7305usize,
        id: "93aba063b4596c9e",
        pattern: "\\W(S\\d\\d?E)?\\d?\\d$",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/AnimeBytes.cs",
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
        index: 5125usize,
        id: "61d3a246b4316256",
        pattern: "S(?<season>\\d{1,3})(?:E(?<episode>\\d{1,3}))?$",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/TVStore.cs",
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
        index: 7322usize,
        id: "c6c83044ae99642d",
        pattern: "\\[(.*?)(?: \\(.*?\\))? из (.*?)\\]$",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/AniDUB.cs",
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
        index: 16usize,
        id: "c8724b6b549efda7",
        pattern: "\n                ^                                           # Beginning of line\n                (\\d+>)?                                     # Optional ddd> project number prefix\n                (?<FILENAME>.*)                             # Match anything.\n                \\(                                          # Find a parenthesis.\n                (?<LOCATION>[\\,,0-9,-]*)                    # Match any combination of numbers and ',' and '-'\n                \\)\\s*                                       # Find the closing paren then any amount of spaces.\n                $                                           # End-of-line",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/roslyn/blob/db9d3ac1849fe38e93508992e76309063da6ed4c/src/Compilers/Core/MSBuildTask/CanonicalError.cs",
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
        index: 0usize,
        id: "690bd3a84a6e73c0",
        pattern: "\n\t\t\t^\n\t\t\t(\\s*(?<file>[^\\(]+)                         # filename (optional)\n\t\t\t (\\((?<line>\\d*)(,(?<column>\\d*[\\+]*))?\\))? # line+column (optional)\n\t\t\t :\\s+)?\n\t\t\t(?<level>\\w+)                               # error|warning\n\t\t\t\\s+\n\t\t\t(?<number>[^:]*\\d)                          # CS1234\n\t\t\t:\n\t\t\t\\s*\n\t\t\t(?<message>.*)$",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/class/System/Microsoft.CSharp/CSharpCodeGenerator.cs",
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
    fn setup_native_18af00904fa95a4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_18AF00904FA95A4A,
        GROUP_NAME,
        "count_dotnet_file_line_d_column_18af00904fa95a4a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_18af00904fa95a4a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_18af00904fa95a4a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_18af00904fa95a4a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_18af00904fa95a4a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_18af00904fa95a4a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_18af00904fa95a4a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_18af00904fa95a4a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_18af00904fa95a4a)]
    #[bench::space_run(args = (8usize), setup = setup_native_18af00904fa95a4a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_18af00904fa95a4a)]
    #[bench::alternating(args = (10usize), setup = setup_native_18af00904fa95a4a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_18af00904fa95a4a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_18af00904fa95a4a)]
    fn native_18af00904fa95a4a(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_18af00904fa95a4a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_18af00904fa95a4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_18AF00904FA95A4A,
        GROUP_NAME,
        "count_rust_file_line_d_column_18af00904fa95a4a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_18af00904fa95a4a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_18af00904fa95a4a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_18af00904fa95a4a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_18af00904fa95a4a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_18af00904fa95a4a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_18af00904fa95a4a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_18af00904fa95a4a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_18af00904fa95a4a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_18af00904fa95a4a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_18af00904fa95a4a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_18af00904fa95a4a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_18af00904fa95a4a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_18af00904fa95a4a)]
    fn rust_18af00904fa95a4a(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_18af00904fa95a4a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_18af00904fa95a4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_18AF00904FA95A4A,
        GROUP_NAME,
        "count_rust_file_line_d_column_18af00904fa95a4a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_18af00904fa95a4a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_18af00904fa95a4a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_18af00904fa95a4a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_18af00904fa95a4a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_18af00904fa95a4a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_18af00904fa95a4a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_18af00904fa95a4a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_18af00904fa95a4a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_18af00904fa95a4a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_18af00904fa95a4a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_18af00904fa95a4a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_18af00904fa95a4a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_18af00904fa95a4a)]
    fn reference_18af00904fa95a4a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_18af00904fa95a4a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5ae91a75b6a57089(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5AE91A75B6A57089, GROUP_NAME, "count_rust_s_s_s_5ae91a75b6a57089")]
    #[bench::empty(args = (0usize), setup = setup_rust_5ae91a75b6a57089)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5ae91a75b6a57089)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5ae91a75b6a57089)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5ae91a75b6a57089)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5ae91a75b6a57089)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5ae91a75b6a57089)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5ae91a75b6a57089)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5ae91a75b6a57089)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5ae91a75b6a57089)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5ae91a75b6a57089)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5ae91a75b6a57089)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5ae91a75b6a57089)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5ae91a75b6a57089)]
    fn rust_5ae91a75b6a57089(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5ae91a75b6a57089"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ae91a75b6a57089(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5AE91A75B6A57089,
        GROUP_NAME,
        "count_rust_s_s_s_5ae91a75b6a57089"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ae91a75b6a57089)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ae91a75b6a57089)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ae91a75b6a57089)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ae91a75b6a57089)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ae91a75b6a57089)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ae91a75b6a57089)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ae91a75b6a57089)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ae91a75b6a57089)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ae91a75b6a57089)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ae91a75b6a57089)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ae91a75b6a57089)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ae91a75b6a57089)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ae91a75b6a57089)]
    fn reference_5ae91a75b6a57089(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ae91a75b6a57089"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aedb8c9130cbaa8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AEDB8C9130CBAA8D,
        GROUP_NAME,
        "count_dotnet_s_w_s_s_aedb8c9130cbaa8d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aedb8c9130cbaa8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aedb8c9130cbaa8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aedb8c9130cbaa8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aedb8c9130cbaa8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aedb8c9130cbaa8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aedb8c9130cbaa8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aedb8c9130cbaa8d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aedb8c9130cbaa8d)]
    #[bench::space_run(args = (8usize), setup = setup_native_aedb8c9130cbaa8d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aedb8c9130cbaa8d)]
    #[bench::alternating(args = (10usize), setup = setup_native_aedb8c9130cbaa8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aedb8c9130cbaa8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aedb8c9130cbaa8d)]
    fn native_aedb8c9130cbaa8d(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aedb8c9130cbaa8d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aedb8c9130cbaa8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AEDB8C9130CBAA8D,
        GROUP_NAME,
        "count_rust_s_w_s_s_aedb8c9130cbaa8d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aedb8c9130cbaa8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aedb8c9130cbaa8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aedb8c9130cbaa8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aedb8c9130cbaa8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aedb8c9130cbaa8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aedb8c9130cbaa8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aedb8c9130cbaa8d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aedb8c9130cbaa8d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aedb8c9130cbaa8d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aedb8c9130cbaa8d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aedb8c9130cbaa8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aedb8c9130cbaa8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aedb8c9130cbaa8d)]
    fn rust_aedb8c9130cbaa8d(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aedb8c9130cbaa8d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aedb8c9130cbaa8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AEDB8C9130CBAA8D,
        GROUP_NAME,
        "count_rust_s_w_s_s_aedb8c9130cbaa8d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aedb8c9130cbaa8d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aedb8c9130cbaa8d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aedb8c9130cbaa8d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aedb8c9130cbaa8d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aedb8c9130cbaa8d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aedb8c9130cbaa8d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aedb8c9130cbaa8d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aedb8c9130cbaa8d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aedb8c9130cbaa8d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aedb8c9130cbaa8d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aedb8c9130cbaa8d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aedb8c9130cbaa8d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aedb8c9130cbaa8d)]
    fn reference_aedb8c9130cbaa8d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aedb8c9130cbaa8d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c33522c12ef425ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C33522C12EF425AD,
        GROUP_NAME,
        "count_dotnet_s_origin_d_a_c33522c12ef425ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c33522c12ef425ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c33522c12ef425ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c33522c12ef425ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c33522c12ef425ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c33522c12ef425ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c33522c12ef425ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c33522c12ef425ad)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c33522c12ef425ad)]
    #[bench::space_run(args = (8usize), setup = setup_native_c33522c12ef425ad)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c33522c12ef425ad)]
    #[bench::alternating(args = (10usize), setup = setup_native_c33522c12ef425ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c33522c12ef425ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c33522c12ef425ad)]
    fn native_c33522c12ef425ad(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c33522c12ef425ad"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c33522c12ef425ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C33522C12EF425AD,
        GROUP_NAME,
        "count_rust_s_origin_d_a_c33522c12ef425ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c33522c12ef425ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c33522c12ef425ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c33522c12ef425ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c33522c12ef425ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c33522c12ef425ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c33522c12ef425ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c33522c12ef425ad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c33522c12ef425ad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c33522c12ef425ad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c33522c12ef425ad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c33522c12ef425ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c33522c12ef425ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c33522c12ef425ad)]
    fn rust_c33522c12ef425ad(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c33522c12ef425ad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c33522c12ef425ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C33522C12EF425AD,
        GROUP_NAME,
        "count_rust_s_origin_d_a_c33522c12ef425ad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c33522c12ef425ad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c33522c12ef425ad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c33522c12ef425ad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c33522c12ef425ad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c33522c12ef425ad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c33522c12ef425ad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c33522c12ef425ad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c33522c12ef425ad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c33522c12ef425ad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c33522c12ef425ad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c33522c12ef425ad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c33522c12ef425ad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c33522c12ef425ad)]
    fn reference_c33522c12ef425ad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c33522c12ef425ad"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dbb6f4cf463f808d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DBB6F4CF463F808D,
        GROUP_NAME,
        "count_dotnet_s_a_z0_9_dbb6f4cf463f808d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dbb6f4cf463f808d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dbb6f4cf463f808d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dbb6f4cf463f808d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dbb6f4cf463f808d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dbb6f4cf463f808d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dbb6f4cf463f808d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dbb6f4cf463f808d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dbb6f4cf463f808d)]
    #[bench::space_run(args = (8usize), setup = setup_native_dbb6f4cf463f808d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dbb6f4cf463f808d)]
    #[bench::alternating(args = (10usize), setup = setup_native_dbb6f4cf463f808d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dbb6f4cf463f808d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dbb6f4cf463f808d)]
    fn native_dbb6f4cf463f808d(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dbb6f4cf463f808d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dbb6f4cf463f808d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DBB6F4CF463F808D,
        GROUP_NAME,
        "count_rust_s_a_z0_9_dbb6f4cf463f808d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dbb6f4cf463f808d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dbb6f4cf463f808d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dbb6f4cf463f808d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dbb6f4cf463f808d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dbb6f4cf463f808d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dbb6f4cf463f808d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dbb6f4cf463f808d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dbb6f4cf463f808d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dbb6f4cf463f808d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dbb6f4cf463f808d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dbb6f4cf463f808d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dbb6f4cf463f808d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dbb6f4cf463f808d)]
    fn rust_dbb6f4cf463f808d(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dbb6f4cf463f808d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dbb6f4cf463f808d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DBB6F4CF463F808D,
        GROUP_NAME,
        "count_rust_s_a_z0_9_dbb6f4cf463f808d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dbb6f4cf463f808d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dbb6f4cf463f808d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dbb6f4cf463f808d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dbb6f4cf463f808d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dbb6f4cf463f808d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dbb6f4cf463f808d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dbb6f4cf463f808d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dbb6f4cf463f808d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dbb6f4cf463f808d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dbb6f4cf463f808d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dbb6f4cf463f808d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dbb6f4cf463f808d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dbb6f4cf463f808d)]
    fn reference_dbb6f4cf463f808d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dbb6f4cf463f808d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0b4d6c526b2bce49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0B4D6C526B2BCE49,
        GROUP_NAME,
        "count_dotnet_s_file_s_line_0b4d6c526b2bce49"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0b4d6c526b2bce49)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0b4d6c526b2bce49)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0b4d6c526b2bce49)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0b4d6c526b2bce49)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0b4d6c526b2bce49)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0b4d6c526b2bce49)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0b4d6c526b2bce49)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0b4d6c526b2bce49)]
    #[bench::space_run(args = (8usize), setup = setup_native_0b4d6c526b2bce49)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0b4d6c526b2bce49)]
    #[bench::alternating(args = (10usize), setup = setup_native_0b4d6c526b2bce49)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0b4d6c526b2bce49)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0b4d6c526b2bce49)]
    fn native_0b4d6c526b2bce49(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0b4d6c526b2bce49"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0b4d6c526b2bce49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0B4D6C526B2BCE49,
        GROUP_NAME,
        "count_rust_s_file_s_line_0b4d6c526b2bce49"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0b4d6c526b2bce49)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0b4d6c526b2bce49)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0b4d6c526b2bce49)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0b4d6c526b2bce49)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0b4d6c526b2bce49)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0b4d6c526b2bce49)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0b4d6c526b2bce49)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0b4d6c526b2bce49)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0b4d6c526b2bce49)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0b4d6c526b2bce49)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0b4d6c526b2bce49)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0b4d6c526b2bce49)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0b4d6c526b2bce49)]
    fn rust_0b4d6c526b2bce49(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0b4d6c526b2bce49"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0b4d6c526b2bce49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0B4D6C526B2BCE49,
        GROUP_NAME,
        "count_rust_s_file_s_line_0b4d6c526b2bce49"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0b4d6c526b2bce49)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0b4d6c526b2bce49)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0b4d6c526b2bce49)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0b4d6c526b2bce49)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0b4d6c526b2bce49)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0b4d6c526b2bce49)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0b4d6c526b2bce49)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0b4d6c526b2bce49)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0b4d6c526b2bce49)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0b4d6c526b2bce49)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0b4d6c526b2bce49)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0b4d6c526b2bce49)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0b4d6c526b2bce49)]
    fn reference_0b4d6c526b2bce49(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0b4d6c526b2bce49"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9f7126d12b6712b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9F7126D12B6712B0,
        GROUP_NAME,
        "count_dotnet_s_s_9f7126d12b6712b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9f7126d12b6712b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9f7126d12b6712b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9f7126d12b6712b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9f7126d12b6712b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9f7126d12b6712b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9f7126d12b6712b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9f7126d12b6712b0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9f7126d12b6712b0)]
    #[bench::space_run(args = (8usize), setup = setup_native_9f7126d12b6712b0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9f7126d12b6712b0)]
    #[bench::alternating(args = (10usize), setup = setup_native_9f7126d12b6712b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9f7126d12b6712b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9f7126d12b6712b0)]
    fn native_9f7126d12b6712b0(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9f7126d12b6712b0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9f7126d12b6712b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9F7126D12B6712B0, GROUP_NAME, "count_rust_s_s_9f7126d12b6712b0")]
    #[bench::empty(args = (0usize), setup = setup_rust_9f7126d12b6712b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9f7126d12b6712b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9f7126d12b6712b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9f7126d12b6712b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9f7126d12b6712b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9f7126d12b6712b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9f7126d12b6712b0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9f7126d12b6712b0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9f7126d12b6712b0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9f7126d12b6712b0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9f7126d12b6712b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9f7126d12b6712b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9f7126d12b6712b0)]
    fn rust_9f7126d12b6712b0(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9f7126d12b6712b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9f7126d12b6712b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9F7126D12B6712B0,
        GROUP_NAME,
        "count_rust_s_s_9f7126d12b6712b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9f7126d12b6712b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9f7126d12b6712b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9f7126d12b6712b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9f7126d12b6712b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9f7126d12b6712b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9f7126d12b6712b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9f7126d12b6712b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9f7126d12b6712b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9f7126d12b6712b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9f7126d12b6712b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9f7126d12b6712b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9f7126d12b6712b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9f7126d12b6712b0)]
    fn reference_9f7126d12b6712b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9f7126d12b6712b0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_055c36701b2072d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_055C36701B2072D8,
        GROUP_NAME,
        "count_dotnet_s_w_s_s_055c36701b2072d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_055c36701b2072d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_055c36701b2072d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_055c36701b2072d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_055c36701b2072d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_055c36701b2072d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_055c36701b2072d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_055c36701b2072d8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_055c36701b2072d8)]
    #[bench::space_run(args = (8usize), setup = setup_native_055c36701b2072d8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_055c36701b2072d8)]
    #[bench::alternating(args = (10usize), setup = setup_native_055c36701b2072d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_055c36701b2072d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_055c36701b2072d8)]
    fn native_055c36701b2072d8(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_055c36701b2072d8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_055c36701b2072d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_055C36701B2072D8,
        GROUP_NAME,
        "count_rust_s_w_s_s_055c36701b2072d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_055c36701b2072d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_055c36701b2072d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_055c36701b2072d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_055c36701b2072d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_055c36701b2072d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_055c36701b2072d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_055c36701b2072d8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_055c36701b2072d8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_055c36701b2072d8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_055c36701b2072d8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_055c36701b2072d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_055c36701b2072d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_055c36701b2072d8)]
    fn rust_055c36701b2072d8(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_055c36701b2072d8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_055c36701b2072d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_055C36701B2072D8,
        GROUP_NAME,
        "count_rust_s_w_s_s_055c36701b2072d8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_055c36701b2072d8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_055c36701b2072d8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_055c36701b2072d8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_055c36701b2072d8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_055c36701b2072d8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_055c36701b2072d8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_055c36701b2072d8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_055c36701b2072d8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_055c36701b2072d8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_055c36701b2072d8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_055c36701b2072d8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_055c36701b2072d8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_055c36701b2072d8)]
    fn reference_055c36701b2072d8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_055c36701b2072d8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_acaddc61d9c624ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ACADDC61D9C624EA,
        GROUP_NAME,
        "count_rust_scheme_a_za_z_acaddc61d9c624ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_acaddc61d9c624ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_acaddc61d9c624ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_acaddc61d9c624ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_acaddc61d9c624ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_acaddc61d9c624ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_acaddc61d9c624ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_acaddc61d9c624ea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_acaddc61d9c624ea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_acaddc61d9c624ea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_acaddc61d9c624ea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_acaddc61d9c624ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_acaddc61d9c624ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_acaddc61d9c624ea)]
    fn rust_acaddc61d9c624ea(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_acaddc61d9c624ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_acaddc61d9c624ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ACADDC61D9C624EA,
        GROUP_NAME,
        "count_rust_scheme_a_za_z_acaddc61d9c624ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_acaddc61d9c624ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_acaddc61d9c624ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_acaddc61d9c624ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_acaddc61d9c624ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_acaddc61d9c624ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_acaddc61d9c624ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_acaddc61d9c624ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_acaddc61d9c624ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_acaddc61d9c624ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_acaddc61d9c624ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_acaddc61d9c624ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_acaddc61d9c624ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_acaddc61d9c624ea)]
    fn reference_acaddc61d9c624ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_acaddc61d9c624ea"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ef8a8737c5a36ca8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EF8A8737C5A36CA8,
        GROUP_NAME,
        "count_dotnet_scheme_authority_path_query_ef8a8737c5a36ca8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ef8a8737c5a36ca8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ef8a8737c5a36ca8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ef8a8737c5a36ca8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ef8a8737c5a36ca8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ef8a8737c5a36ca8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ef8a8737c5a36ca8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ef8a8737c5a36ca8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ef8a8737c5a36ca8)]
    #[bench::space_run(args = (8usize), setup = setup_native_ef8a8737c5a36ca8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ef8a8737c5a36ca8)]
    #[bench::alternating(args = (10usize), setup = setup_native_ef8a8737c5a36ca8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ef8a8737c5a36ca8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ef8a8737c5a36ca8)]
    fn native_ef8a8737c5a36ca8(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ef8a8737c5a36ca8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ef8a8737c5a36ca8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EF8A8737C5A36CA8,
        GROUP_NAME,
        "count_rust_scheme_authority_path_query_ef8a8737c5a36ca8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ef8a8737c5a36ca8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ef8a8737c5a36ca8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ef8a8737c5a36ca8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ef8a8737c5a36ca8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ef8a8737c5a36ca8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ef8a8737c5a36ca8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ef8a8737c5a36ca8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ef8a8737c5a36ca8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ef8a8737c5a36ca8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ef8a8737c5a36ca8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ef8a8737c5a36ca8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ef8a8737c5a36ca8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ef8a8737c5a36ca8)]
    fn rust_ef8a8737c5a36ca8(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ef8a8737c5a36ca8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ef8a8737c5a36ca8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EF8A8737C5A36CA8,
        GROUP_NAME,
        "count_rust_scheme_authority_path_query_ef8a8737c5a36ca8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ef8a8737c5a36ca8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ef8a8737c5a36ca8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ef8a8737c5a36ca8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ef8a8737c5a36ca8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ef8a8737c5a36ca8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ef8a8737c5a36ca8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ef8a8737c5a36ca8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ef8a8737c5a36ca8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ef8a8737c5a36ca8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ef8a8737c5a36ca8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ef8a8737c5a36ca8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ef8a8737c5a36ca8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ef8a8737c5a36ca8)]
    fn reference_ef8a8737c5a36ca8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ef8a8737c5a36ca8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_34000ac0d9e55131(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_34000AC0D9E55131,
        GROUP_NAME,
        "count_dotnet_d_filename_location_0_34000ac0d9e55131"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_34000ac0d9e55131)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_34000ac0d9e55131)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_34000ac0d9e55131)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_34000ac0d9e55131)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_34000ac0d9e55131)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_34000ac0d9e55131)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_34000ac0d9e55131)]
    #[bench::zero_run(args = (7usize), setup = setup_native_34000ac0d9e55131)]
    #[bench::space_run(args = (8usize), setup = setup_native_34000ac0d9e55131)]
    #[bench::newline_run(args = (9usize), setup = setup_native_34000ac0d9e55131)]
    #[bench::alternating(args = (10usize), setup = setup_native_34000ac0d9e55131)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_34000ac0d9e55131)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_34000ac0d9e55131)]
    fn native_34000ac0d9e55131(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_34000ac0d9e55131"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_34000ac0d9e55131(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_34000AC0D9E55131,
        GROUP_NAME,
        "count_rust_d_filename_location_0_34000ac0d9e55131"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_34000ac0d9e55131)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_34000ac0d9e55131)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_34000ac0d9e55131)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_34000ac0d9e55131)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_34000ac0d9e55131)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_34000ac0d9e55131)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_34000ac0d9e55131)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_34000ac0d9e55131)]
    #[bench::space_run(args = (8usize), setup = setup_rust_34000ac0d9e55131)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_34000ac0d9e55131)]
    #[bench::alternating(args = (10usize), setup = setup_rust_34000ac0d9e55131)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_34000ac0d9e55131)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_34000ac0d9e55131)]
    fn rust_34000ac0d9e55131(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_34000ac0d9e55131"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_34000ac0d9e55131(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_34000AC0D9E55131,
        GROUP_NAME,
        "count_rust_d_filename_location_0_34000ac0d9e55131"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_34000ac0d9e55131)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_34000ac0d9e55131)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_34000ac0d9e55131)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_34000ac0d9e55131)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_34000ac0d9e55131)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_34000ac0d9e55131)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_34000ac0d9e55131)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_34000ac0d9e55131)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_34000ac0d9e55131)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_34000ac0d9e55131)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_34000ac0d9e55131)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_34000ac0d9e55131)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_34000ac0d9e55131)]
    fn reference_34000ac0d9e55131(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_34000ac0d9e55131"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7474686bebff1404(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7474686BEBFF1404,
        GROUP_NAME,
        "count_dotnet_s_file_line_d_7474686bebff1404"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7474686bebff1404)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7474686bebff1404)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7474686bebff1404)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7474686bebff1404)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7474686bebff1404)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7474686bebff1404)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7474686bebff1404)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7474686bebff1404)]
    #[bench::space_run(args = (8usize), setup = setup_native_7474686bebff1404)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7474686bebff1404)]
    #[bench::alternating(args = (10usize), setup = setup_native_7474686bebff1404)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7474686bebff1404)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7474686bebff1404)]
    fn native_7474686bebff1404(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7474686bebff1404"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7474686bebff1404(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7474686BEBFF1404,
        GROUP_NAME,
        "count_rust_s_file_line_d_7474686bebff1404"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7474686bebff1404)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7474686bebff1404)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7474686bebff1404)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7474686bebff1404)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7474686bebff1404)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7474686bebff1404)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7474686bebff1404)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7474686bebff1404)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7474686bebff1404)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7474686bebff1404)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7474686bebff1404)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7474686bebff1404)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7474686bebff1404)]
    fn rust_7474686bebff1404(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7474686bebff1404"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7474686bebff1404(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7474686BEBFF1404,
        GROUP_NAME,
        "count_rust_s_file_line_d_7474686bebff1404"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7474686bebff1404)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7474686bebff1404)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7474686bebff1404)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7474686bebff1404)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7474686bebff1404)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7474686bebff1404)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7474686bebff1404)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7474686bebff1404)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7474686bebff1404)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7474686bebff1404)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7474686bebff1404)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7474686bebff1404)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7474686bebff1404)]
    fn reference_7474686bebff1404(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7474686bebff1404"
        );
        std::hint::black_box(result)
    }
    fn setup_native_86ee4509da39a24f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_86EE4509DA39A24F,
        GROUP_NAME,
        "count_dotnet_scheme_host_port_0_86ee4509da39a24f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_86ee4509da39a24f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_86ee4509da39a24f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_86ee4509da39a24f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_86ee4509da39a24f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_86ee4509da39a24f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_86ee4509da39a24f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_86ee4509da39a24f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_86ee4509da39a24f)]
    #[bench::space_run(args = (8usize), setup = setup_native_86ee4509da39a24f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_86ee4509da39a24f)]
    #[bench::alternating(args = (10usize), setup = setup_native_86ee4509da39a24f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_86ee4509da39a24f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_86ee4509da39a24f)]
    fn native_86ee4509da39a24f(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_86ee4509da39a24f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_86ee4509da39a24f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_86EE4509DA39A24F,
        GROUP_NAME,
        "count_rust_scheme_host_port_0_86ee4509da39a24f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_86ee4509da39a24f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_86ee4509da39a24f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_86ee4509da39a24f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_86ee4509da39a24f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_86ee4509da39a24f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_86ee4509da39a24f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_86ee4509da39a24f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_86ee4509da39a24f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_86ee4509da39a24f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_86ee4509da39a24f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_86ee4509da39a24f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_86ee4509da39a24f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_86ee4509da39a24f)]
    fn rust_86ee4509da39a24f(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_86ee4509da39a24f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_86ee4509da39a24f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_86EE4509DA39A24F,
        GROUP_NAME,
        "count_rust_scheme_host_port_0_86ee4509da39a24f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_86ee4509da39a24f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_86ee4509da39a24f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_86ee4509da39a24f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_86ee4509da39a24f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_86ee4509da39a24f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_86ee4509da39a24f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_86ee4509da39a24f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_86ee4509da39a24f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_86ee4509da39a24f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_86ee4509da39a24f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_86ee4509da39a24f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_86ee4509da39a24f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_86ee4509da39a24f)]
    fn reference_86ee4509da39a24f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_86ee4509da39a24f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_45c7a0564adf6911(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_45C7A0564ADF6911,
        GROUP_NAME,
        "count_dotnet_prelabel_0_1_9_45c7a0564adf6911"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_45c7a0564adf6911)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_45c7a0564adf6911)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_45c7a0564adf6911)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_45c7a0564adf6911)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_45c7a0564adf6911)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_45c7a0564adf6911)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_45c7a0564adf6911)]
    #[bench::zero_run(args = (7usize), setup = setup_native_45c7a0564adf6911)]
    #[bench::space_run(args = (8usize), setup = setup_native_45c7a0564adf6911)]
    #[bench::newline_run(args = (9usize), setup = setup_native_45c7a0564adf6911)]
    #[bench::alternating(args = (10usize), setup = setup_native_45c7a0564adf6911)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_45c7a0564adf6911)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_45c7a0564adf6911)]
    fn native_45c7a0564adf6911(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_45c7a0564adf6911"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_45c7a0564adf6911(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_45C7A0564ADF6911,
        GROUP_NAME,
        "count_rust_prelabel_0_1_9_45c7a0564adf6911"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_45c7a0564adf6911)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_45c7a0564adf6911)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_45c7a0564adf6911)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_45c7a0564adf6911)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_45c7a0564adf6911)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_45c7a0564adf6911)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_45c7a0564adf6911)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_45c7a0564adf6911)]
    #[bench::space_run(args = (8usize), setup = setup_rust_45c7a0564adf6911)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_45c7a0564adf6911)]
    #[bench::alternating(args = (10usize), setup = setup_rust_45c7a0564adf6911)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_45c7a0564adf6911)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_45c7a0564adf6911)]
    fn rust_45c7a0564adf6911(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_45c7a0564adf6911"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_45c7a0564adf6911(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_45C7A0564ADF6911,
        GROUP_NAME,
        "count_rust_prelabel_0_1_9_45c7a0564adf6911"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_45c7a0564adf6911)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_45c7a0564adf6911)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_45c7a0564adf6911)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_45c7a0564adf6911)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_45c7a0564adf6911)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_45c7a0564adf6911)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_45c7a0564adf6911)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_45c7a0564adf6911)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_45c7a0564adf6911)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_45c7a0564adf6911)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_45c7a0564adf6911)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_45c7a0564adf6911)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_45c7a0564adf6911)]
    fn reference_45c7a0564adf6911(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_45c7a0564adf6911"
        );
        std::hint::black_box(result)
    }
    fn setup_native_85908e1ec9f58f9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_85908E1EC9F58F9B,
        GROUP_NAME,
        "count_dotnet_a_za_z_a_85908e1ec9f58f9b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_85908e1ec9f58f9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_85908e1ec9f58f9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_85908e1ec9f58f9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_85908e1ec9f58f9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_85908e1ec9f58f9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_85908e1ec9f58f9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_85908e1ec9f58f9b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_85908e1ec9f58f9b)]
    #[bench::space_run(args = (8usize), setup = setup_native_85908e1ec9f58f9b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_85908e1ec9f58f9b)]
    #[bench::alternating(args = (10usize), setup = setup_native_85908e1ec9f58f9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_85908e1ec9f58f9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_85908e1ec9f58f9b)]
    fn native_85908e1ec9f58f9b(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_85908e1ec9f58f9b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_85908e1ec9f58f9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_85908E1EC9F58F9B,
        GROUP_NAME,
        "count_rust_a_za_z_a_85908e1ec9f58f9b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_85908e1ec9f58f9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_85908e1ec9f58f9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_85908e1ec9f58f9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_85908e1ec9f58f9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_85908e1ec9f58f9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_85908e1ec9f58f9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_85908e1ec9f58f9b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_85908e1ec9f58f9b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_85908e1ec9f58f9b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_85908e1ec9f58f9b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_85908e1ec9f58f9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_85908e1ec9f58f9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_85908e1ec9f58f9b)]
    fn rust_85908e1ec9f58f9b(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_85908e1ec9f58f9b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_85908e1ec9f58f9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_85908E1EC9F58F9B,
        GROUP_NAME,
        "count_rust_a_za_z_a_85908e1ec9f58f9b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_85908e1ec9f58f9b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_85908e1ec9f58f9b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_85908e1ec9f58f9b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_85908e1ec9f58f9b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_85908e1ec9f58f9b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_85908e1ec9f58f9b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_85908e1ec9f58f9b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_85908e1ec9f58f9b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_85908e1ec9f58f9b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_85908e1ec9f58f9b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_85908e1ec9f58f9b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_85908e1ec9f58f9b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_85908e1ec9f58f9b)]
    fn reference_85908e1ec9f58f9b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_85908e1ec9f58f9b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c8d149fdabb92c22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C8D149FDABB92C22,
        GROUP_NAME,
        "count_dotnet_subgroup_title_s_e_c8d149fdabb92c22"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c8d149fdabb92c22)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c8d149fdabb92c22)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c8d149fdabb92c22)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c8d149fdabb92c22)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c8d149fdabb92c22)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c8d149fdabb92c22)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c8d149fdabb92c22)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c8d149fdabb92c22)]
    #[bench::space_run(args = (8usize), setup = setup_native_c8d149fdabb92c22)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c8d149fdabb92c22)]
    #[bench::alternating(args = (10usize), setup = setup_native_c8d149fdabb92c22)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c8d149fdabb92c22)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c8d149fdabb92c22)]
    fn native_c8d149fdabb92c22(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c8d149fdabb92c22"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c8d149fdabb92c22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C8D149FDABB92C22,
        GROUP_NAME,
        "count_rust_subgroup_title_s_e_c8d149fdabb92c22"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c8d149fdabb92c22)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c8d149fdabb92c22)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c8d149fdabb92c22)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c8d149fdabb92c22)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c8d149fdabb92c22)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c8d149fdabb92c22)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c8d149fdabb92c22)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c8d149fdabb92c22)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c8d149fdabb92c22)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c8d149fdabb92c22)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c8d149fdabb92c22)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c8d149fdabb92c22)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c8d149fdabb92c22)]
    fn rust_c8d149fdabb92c22(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c8d149fdabb92c22"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c8d149fdabb92c22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C8D149FDABB92C22,
        GROUP_NAME,
        "count_rust_subgroup_title_s_e_c8d149fdabb92c22"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c8d149fdabb92c22)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c8d149fdabb92c22)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c8d149fdabb92c22)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c8d149fdabb92c22)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c8d149fdabb92c22)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c8d149fdabb92c22)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c8d149fdabb92c22)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c8d149fdabb92c22)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c8d149fdabb92c22)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c8d149fdabb92c22)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c8d149fdabb92c22)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c8d149fdabb92c22)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c8d149fdabb92c22)]
    fn reference_c8d149fdabb92c22(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c8d149fdabb92c22"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3fc07b9b38d87820(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3FC07B9B38D87820,
        GROUP_NAME,
        "count_dotnet_subgroup_title_s_e_3fc07b9b38d87820"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3fc07b9b38d87820)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3fc07b9b38d87820)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3fc07b9b38d87820)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3fc07b9b38d87820)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3fc07b9b38d87820)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3fc07b9b38d87820)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3fc07b9b38d87820)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3fc07b9b38d87820)]
    #[bench::space_run(args = (8usize), setup = setup_native_3fc07b9b38d87820)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3fc07b9b38d87820)]
    #[bench::alternating(args = (10usize), setup = setup_native_3fc07b9b38d87820)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3fc07b9b38d87820)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3fc07b9b38d87820)]
    fn native_3fc07b9b38d87820(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3fc07b9b38d87820"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3fc07b9b38d87820(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3FC07B9B38D87820,
        GROUP_NAME,
        "count_rust_subgroup_title_s_e_3fc07b9b38d87820"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3fc07b9b38d87820)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3fc07b9b38d87820)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3fc07b9b38d87820)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3fc07b9b38d87820)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3fc07b9b38d87820)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3fc07b9b38d87820)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3fc07b9b38d87820)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3fc07b9b38d87820)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3fc07b9b38d87820)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3fc07b9b38d87820)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3fc07b9b38d87820)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3fc07b9b38d87820)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3fc07b9b38d87820)]
    fn rust_3fc07b9b38d87820(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3fc07b9b38d87820"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3fc07b9b38d87820(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3FC07B9B38D87820,
        GROUP_NAME,
        "count_rust_subgroup_title_s_e_3fc07b9b38d87820"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3fc07b9b38d87820)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3fc07b9b38d87820)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3fc07b9b38d87820)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3fc07b9b38d87820)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3fc07b9b38d87820)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3fc07b9b38d87820)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3fc07b9b38d87820)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3fc07b9b38d87820)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3fc07b9b38d87820)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3fc07b9b38d87820)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3fc07b9b38d87820)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3fc07b9b38d87820)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3fc07b9b38d87820)]
    fn reference_3fc07b9b38d87820(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3fc07b9b38d87820"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a7e049936e270690(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A7E049936E270690,
        GROUP_NAME,
        "count_dotnet_d_d_2_d_a7e049936e270690"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a7e049936e270690)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a7e049936e270690)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a7e049936e270690)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a7e049936e270690)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a7e049936e270690)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a7e049936e270690)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a7e049936e270690)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a7e049936e270690)]
    #[bench::space_run(args = (8usize), setup = setup_native_a7e049936e270690)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a7e049936e270690)]
    #[bench::alternating(args = (10usize), setup = setup_native_a7e049936e270690)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a7e049936e270690)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a7e049936e270690)]
    fn native_a7e049936e270690(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a7e049936e270690"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a7e049936e270690(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A7E049936E270690,
        GROUP_NAME,
        "count_rust_d_d_2_d_a7e049936e270690"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a7e049936e270690)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a7e049936e270690)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a7e049936e270690)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a7e049936e270690)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a7e049936e270690)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a7e049936e270690)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a7e049936e270690)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a7e049936e270690)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a7e049936e270690)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a7e049936e270690)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a7e049936e270690)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a7e049936e270690)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a7e049936e270690)]
    fn rust_a7e049936e270690(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a7e049936e270690"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a7e049936e270690(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A7E049936E270690,
        GROUP_NAME,
        "count_rust_d_d_2_d_a7e049936e270690"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a7e049936e270690)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a7e049936e270690)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a7e049936e270690)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a7e049936e270690)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a7e049936e270690)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a7e049936e270690)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a7e049936e270690)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a7e049936e270690)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a7e049936e270690)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a7e049936e270690)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a7e049936e270690)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a7e049936e270690)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a7e049936e270690)]
    fn reference_a7e049936e270690(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a7e049936e270690"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e5b5a27d57911b1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E5B5A27D57911B1F,
        GROUP_NAME,
        "count_dotnet_p_l_p_nl_e5b5a27d57911b1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e5b5a27d57911b1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e5b5a27d57911b1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e5b5a27d57911b1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e5b5a27d57911b1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e5b5a27d57911b1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e5b5a27d57911b1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e5b5a27d57911b1f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e5b5a27d57911b1f)]
    #[bench::space_run(args = (8usize), setup = setup_native_e5b5a27d57911b1f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e5b5a27d57911b1f)]
    #[bench::alternating(args = (10usize), setup = setup_native_e5b5a27d57911b1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e5b5a27d57911b1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e5b5a27d57911b1f)]
    fn native_e5b5a27d57911b1f(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e5b5a27d57911b1f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e5b5a27d57911b1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E5B5A27D57911B1F,
        GROUP_NAME,
        "count_rust_p_l_p_nl_e5b5a27d57911b1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e5b5a27d57911b1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e5b5a27d57911b1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e5b5a27d57911b1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e5b5a27d57911b1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e5b5a27d57911b1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e5b5a27d57911b1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e5b5a27d57911b1f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e5b5a27d57911b1f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e5b5a27d57911b1f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e5b5a27d57911b1f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e5b5a27d57911b1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e5b5a27d57911b1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e5b5a27d57911b1f)]
    fn rust_e5b5a27d57911b1f(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e5b5a27d57911b1f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e5b5a27d57911b1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E5B5A27D57911B1F,
        GROUP_NAME,
        "count_rust_p_l_p_nl_e5b5a27d57911b1f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e5b5a27d57911b1f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e5b5a27d57911b1f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e5b5a27d57911b1f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e5b5a27d57911b1f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e5b5a27d57911b1f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e5b5a27d57911b1f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e5b5a27d57911b1f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e5b5a27d57911b1f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e5b5a27d57911b1f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e5b5a27d57911b1f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e5b5a27d57911b1f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e5b5a27d57911b1f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e5b5a27d57911b1f)]
    fn reference_e5b5a27d57911b1f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e5b5a27d57911b1f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0aece23696e03290(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0AECE23696E03290,
        GROUP_NAME,
        "count_dotnet_refs_tags_tagname_v_0aece23696e03290"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0aece23696e03290)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0aece23696e03290)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0aece23696e03290)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0aece23696e03290)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0aece23696e03290)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0aece23696e03290)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0aece23696e03290)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0aece23696e03290)]
    #[bench::space_run(args = (8usize), setup = setup_native_0aece23696e03290)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0aece23696e03290)]
    #[bench::alternating(args = (10usize), setup = setup_native_0aece23696e03290)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0aece23696e03290)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0aece23696e03290)]
    fn native_0aece23696e03290(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0aece23696e03290"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0aece23696e03290(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0AECE23696E03290,
        GROUP_NAME,
        "count_rust_refs_tags_tagname_v_0aece23696e03290"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0aece23696e03290)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0aece23696e03290)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0aece23696e03290)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0aece23696e03290)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0aece23696e03290)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0aece23696e03290)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0aece23696e03290)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0aece23696e03290)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0aece23696e03290)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0aece23696e03290)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0aece23696e03290)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0aece23696e03290)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0aece23696e03290)]
    fn rust_0aece23696e03290(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0aece23696e03290"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0aece23696e03290(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0AECE23696E03290,
        GROUP_NAME,
        "count_rust_refs_tags_tagname_v_0aece23696e03290"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0aece23696e03290)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0aece23696e03290)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0aece23696e03290)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0aece23696e03290)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0aece23696e03290)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0aece23696e03290)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0aece23696e03290)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0aece23696e03290)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0aece23696e03290)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0aece23696e03290)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0aece23696e03290)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0aece23696e03290)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0aece23696e03290)]
    fn reference_0aece23696e03290(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0aece23696e03290"
        );
        std::hint::black_box(result)
    }
    fn setup_native_03f8f2f9fcb43dab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_03F8F2F9FCB43DAB,
        GROUP_NAME,
        "count_dotnet_subgroup_title_special_speci_03f8f2f9fcb43dab"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_03f8f2f9fcb43dab)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_03f8f2f9fcb43dab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_03f8f2f9fcb43dab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_03f8f2f9fcb43dab)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_03f8f2f9fcb43dab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_03f8f2f9fcb43dab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_03f8f2f9fcb43dab)]
    #[bench::zero_run(args = (7usize), setup = setup_native_03f8f2f9fcb43dab)]
    #[bench::space_run(args = (8usize), setup = setup_native_03f8f2f9fcb43dab)]
    #[bench::newline_run(args = (9usize), setup = setup_native_03f8f2f9fcb43dab)]
    #[bench::alternating(args = (10usize), setup = setup_native_03f8f2f9fcb43dab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_03f8f2f9fcb43dab)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_03f8f2f9fcb43dab)]
    fn native_03f8f2f9fcb43dab(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_03f8f2f9fcb43dab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_03f8f2f9fcb43dab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_03F8F2F9FCB43DAB,
        GROUP_NAME,
        "count_rust_subgroup_title_special_speci_03f8f2f9fcb43dab"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_03f8f2f9fcb43dab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_03f8f2f9fcb43dab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_03f8f2f9fcb43dab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_03f8f2f9fcb43dab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_03f8f2f9fcb43dab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_03f8f2f9fcb43dab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_03f8f2f9fcb43dab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_03f8f2f9fcb43dab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_03f8f2f9fcb43dab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_03f8f2f9fcb43dab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_03f8f2f9fcb43dab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_03f8f2f9fcb43dab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_03f8f2f9fcb43dab)]
    fn rust_03f8f2f9fcb43dab(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_03f8f2f9fcb43dab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_03f8f2f9fcb43dab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_03F8F2F9FCB43DAB,
        GROUP_NAME,
        "count_rust_subgroup_title_special_speci_03f8f2f9fcb43dab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_03f8f2f9fcb43dab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_03f8f2f9fcb43dab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_03f8f2f9fcb43dab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_03f8f2f9fcb43dab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_03f8f2f9fcb43dab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_03f8f2f9fcb43dab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_03f8f2f9fcb43dab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_03f8f2f9fcb43dab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_03f8f2f9fcb43dab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_03f8f2f9fcb43dab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_03f8f2f9fcb43dab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_03f8f2f9fcb43dab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_03f8f2f9fcb43dab)]
    fn reference_03f8f2f9fcb43dab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_03f8f2f9fcb43dab"
        );
        std::hint::black_box(result)
    }
    fn setup_native_029c9570f3e8428c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_029C9570F3E8428C,
        GROUP_NAME,
        "count_dotnet_username_user_s_password_029c9570f3e8428c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_029c9570f3e8428c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_029c9570f3e8428c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_029c9570f3e8428c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_029c9570f3e8428c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_029c9570f3e8428c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_029c9570f3e8428c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_029c9570f3e8428c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_029c9570f3e8428c)]
    #[bench::space_run(args = (8usize), setup = setup_native_029c9570f3e8428c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_029c9570f3e8428c)]
    #[bench::alternating(args = (10usize), setup = setup_native_029c9570f3e8428c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_029c9570f3e8428c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_029c9570f3e8428c)]
    fn native_029c9570f3e8428c(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_029c9570f3e8428c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_029c9570f3e8428c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_029C9570F3E8428C,
        GROUP_NAME,
        "count_rust_username_user_s_password_029c9570f3e8428c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_029c9570f3e8428c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_029c9570f3e8428c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_029c9570f3e8428c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_029c9570f3e8428c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_029c9570f3e8428c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_029c9570f3e8428c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_029c9570f3e8428c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_029c9570f3e8428c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_029c9570f3e8428c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_029c9570f3e8428c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_029c9570f3e8428c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_029c9570f3e8428c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_029c9570f3e8428c)]
    fn rust_029c9570f3e8428c(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_029c9570f3e8428c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_029c9570f3e8428c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_029C9570F3E8428C,
        GROUP_NAME,
        "count_rust_username_user_s_password_029c9570f3e8428c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_029c9570f3e8428c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_029c9570f3e8428c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_029c9570f3e8428c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_029c9570f3e8428c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_029c9570f3e8428c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_029c9570f3e8428c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_029c9570f3e8428c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_029c9570f3e8428c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_029c9570f3e8428c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_029c9570f3e8428c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_029c9570f3e8428c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_029c9570f3e8428c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_029c9570f3e8428c)]
    fn reference_029c9570f3e8428c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_029c9570f3e8428c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e72a8abfe33efffa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E72A8ABFE33EFFFA,
        GROUP_NAME,
        "count_dotnet_s_w_w_s_e72a8abfe33efffa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e72a8abfe33efffa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e72a8abfe33efffa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e72a8abfe33efffa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e72a8abfe33efffa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e72a8abfe33efffa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e72a8abfe33efffa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e72a8abfe33efffa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e72a8abfe33efffa)]
    #[bench::space_run(args = (8usize), setup = setup_native_e72a8abfe33efffa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e72a8abfe33efffa)]
    #[bench::alternating(args = (10usize), setup = setup_native_e72a8abfe33efffa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e72a8abfe33efffa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e72a8abfe33efffa)]
    fn native_e72a8abfe33efffa(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e72a8abfe33efffa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e72a8abfe33efffa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E72A8ABFE33EFFFA,
        GROUP_NAME,
        "count_rust_s_w_w_s_e72a8abfe33efffa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e72a8abfe33efffa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e72a8abfe33efffa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e72a8abfe33efffa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e72a8abfe33efffa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e72a8abfe33efffa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e72a8abfe33efffa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e72a8abfe33efffa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e72a8abfe33efffa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e72a8abfe33efffa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e72a8abfe33efffa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e72a8abfe33efffa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e72a8abfe33efffa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e72a8abfe33efffa)]
    fn rust_e72a8abfe33efffa(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e72a8abfe33efffa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e72a8abfe33efffa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E72A8ABFE33EFFFA,
        GROUP_NAME,
        "count_rust_s_w_w_s_e72a8abfe33efffa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e72a8abfe33efffa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e72a8abfe33efffa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e72a8abfe33efffa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e72a8abfe33efffa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e72a8abfe33efffa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e72a8abfe33efffa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e72a8abfe33efffa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e72a8abfe33efffa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e72a8abfe33efffa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e72a8abfe33efffa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e72a8abfe33efffa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e72a8abfe33efffa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e72a8abfe33efffa)]
    fn reference_e72a8abfe33efffa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e72a8abfe33efffa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3719741e1fa082ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3719741E1FA082EA,
        GROUP_NAME,
        "count_dotnet_l_ist_s_start_3719741e1fa082ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3719741e1fa082ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3719741e1fa082ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3719741e1fa082ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3719741e1fa082ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3719741e1fa082ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3719741e1fa082ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3719741e1fa082ea)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3719741e1fa082ea)]
    #[bench::space_run(args = (8usize), setup = setup_native_3719741e1fa082ea)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3719741e1fa082ea)]
    #[bench::alternating(args = (10usize), setup = setup_native_3719741e1fa082ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3719741e1fa082ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3719741e1fa082ea)]
    fn native_3719741e1fa082ea(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3719741e1fa082ea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3719741e1fa082ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3719741E1FA082EA,
        GROUP_NAME,
        "count_rust_l_ist_s_start_3719741e1fa082ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3719741e1fa082ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3719741e1fa082ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3719741e1fa082ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3719741e1fa082ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3719741e1fa082ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3719741e1fa082ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3719741e1fa082ea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3719741e1fa082ea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3719741e1fa082ea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3719741e1fa082ea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3719741e1fa082ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3719741e1fa082ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3719741e1fa082ea)]
    fn rust_3719741e1fa082ea(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3719741e1fa082ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3719741e1fa082ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3719741E1FA082EA,
        GROUP_NAME,
        "count_rust_l_ist_s_start_3719741e1fa082ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3719741e1fa082ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3719741e1fa082ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3719741e1fa082ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3719741e1fa082ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3719741e1fa082ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3719741e1fa082ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3719741e1fa082ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3719741e1fa082ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3719741e1fa082ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3719741e1fa082ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3719741e1fa082ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3719741e1fa082ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3719741e1fa082ea)]
    fn reference_3719741e1fa082ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3719741e1fa082ea"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4916dd9f449f7948(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4916DD9F449F7948,
        GROUP_NAME,
        "count_dotnet_bs_d_1_2_4916dd9f449f7948"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4916dd9f449f7948)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4916dd9f449f7948)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4916dd9f449f7948)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4916dd9f449f7948)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4916dd9f449f7948)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4916dd9f449f7948)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4916dd9f449f7948)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4916dd9f449f7948)]
    #[bench::space_run(args = (8usize), setup = setup_native_4916dd9f449f7948)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4916dd9f449f7948)]
    #[bench::alternating(args = (10usize), setup = setup_native_4916dd9f449f7948)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4916dd9f449f7948)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4916dd9f449f7948)]
    fn native_4916dd9f449f7948(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4916dd9f449f7948"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4916dd9f449f7948(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4916DD9F449F7948,
        GROUP_NAME,
        "count_rust_bs_d_1_2_4916dd9f449f7948"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4916dd9f449f7948)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4916dd9f449f7948)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4916dd9f449f7948)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4916dd9f449f7948)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4916dd9f449f7948)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4916dd9f449f7948)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4916dd9f449f7948)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4916dd9f449f7948)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4916dd9f449f7948)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4916dd9f449f7948)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4916dd9f449f7948)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4916dd9f449f7948)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4916dd9f449f7948)]
    fn rust_4916dd9f449f7948(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4916dd9f449f7948"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4916dd9f449f7948(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4916DD9F449F7948,
        GROUP_NAME,
        "count_rust_bs_d_1_2_4916dd9f449f7948"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4916dd9f449f7948)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4916dd9f449f7948)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4916dd9f449f7948)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4916dd9f449f7948)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4916dd9f449f7948)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4916dd9f449f7948)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4916dd9f449f7948)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4916dd9f449f7948)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4916dd9f449f7948)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4916dd9f449f7948)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4916dd9f449f7948)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4916dd9f449f7948)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4916dd9f449f7948)]
    fn reference_4916dd9f449f7948(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4916dd9f449f7948"
        );
        std::hint::black_box(result)
    }
    fn setup_native_06e0656b045393c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_06E0656B045393C0, GROUP_NAME, "count_dotnet_n_06e0656b045393c0")]
    #[bench::empty(args = (0usize), setup = setup_native_06e0656b045393c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_06e0656b045393c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_06e0656b045393c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_06e0656b045393c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_06e0656b045393c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_06e0656b045393c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_06e0656b045393c0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_06e0656b045393c0)]
    #[bench::space_run(args = (8usize), setup = setup_native_06e0656b045393c0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_06e0656b045393c0)]
    #[bench::alternating(args = (10usize), setup = setup_native_06e0656b045393c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_06e0656b045393c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_06e0656b045393c0)]
    fn native_06e0656b045393c0(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_06e0656b045393c0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_06e0656b045393c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_06E0656B045393C0, GROUP_NAME, "count_rust_n_06e0656b045393c0")]
    #[bench::empty(args = (0usize), setup = setup_rust_06e0656b045393c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_06e0656b045393c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_06e0656b045393c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_06e0656b045393c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_06e0656b045393c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_06e0656b045393c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_06e0656b045393c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_06e0656b045393c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_06e0656b045393c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_06e0656b045393c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_06e0656b045393c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_06e0656b045393c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_06e0656b045393c0)]
    fn rust_06e0656b045393c0(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_06e0656b045393c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_06e0656b045393c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_06E0656B045393C0,
        GROUP_NAME,
        "count_rust_n_06e0656b045393c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_06e0656b045393c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_06e0656b045393c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_06e0656b045393c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_06e0656b045393c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_06e0656b045393c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_06e0656b045393c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_06e0656b045393c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_06e0656b045393c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_06e0656b045393c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_06e0656b045393c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_06e0656b045393c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_06e0656b045393c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_06e0656b045393c0)]
    fn reference_06e0656b045393c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_06e0656b045393c0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fc00a3c0bda61817(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FC00A3C0BDA61817,
        GROUP_NAME,
        "count_dotnet_r_n_installer_hashes_fc00a3c0bda61817"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fc00a3c0bda61817)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fc00a3c0bda61817)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fc00a3c0bda61817)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fc00a3c0bda61817)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fc00a3c0bda61817)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fc00a3c0bda61817)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fc00a3c0bda61817)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fc00a3c0bda61817)]
    #[bench::space_run(args = (8usize), setup = setup_native_fc00a3c0bda61817)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fc00a3c0bda61817)]
    #[bench::alternating(args = (10usize), setup = setup_native_fc00a3c0bda61817)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fc00a3c0bda61817)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fc00a3c0bda61817)]
    fn native_fc00a3c0bda61817(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fc00a3c0bda61817"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fc00a3c0bda61817(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FC00A3C0BDA61817,
        GROUP_NAME,
        "count_rust_r_n_installer_hashes_fc00a3c0bda61817"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fc00a3c0bda61817)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fc00a3c0bda61817)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fc00a3c0bda61817)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fc00a3c0bda61817)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fc00a3c0bda61817)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fc00a3c0bda61817)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fc00a3c0bda61817)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fc00a3c0bda61817)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fc00a3c0bda61817)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fc00a3c0bda61817)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fc00a3c0bda61817)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fc00a3c0bda61817)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fc00a3c0bda61817)]
    fn rust_fc00a3c0bda61817(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fc00a3c0bda61817"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fc00a3c0bda61817(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FC00A3C0BDA61817,
        GROUP_NAME,
        "count_rust_r_n_installer_hashes_fc00a3c0bda61817"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fc00a3c0bda61817)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fc00a3c0bda61817)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fc00a3c0bda61817)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fc00a3c0bda61817)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fc00a3c0bda61817)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fc00a3c0bda61817)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fc00a3c0bda61817)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fc00a3c0bda61817)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fc00a3c0bda61817)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fc00a3c0bda61817)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fc00a3c0bda61817)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fc00a3c0bda61817)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fc00a3c0bda61817)]
    fn reference_fc00a3c0bda61817(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fc00a3c0bda61817"
        );
        std::hint::black_box(result)
    }
    fn setup_native_93aba063b4596c9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_93ABA063B4596C9E,
        GROUP_NAME,
        "count_dotnet_w_s_d_d_93aba063b4596c9e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_93aba063b4596c9e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_93aba063b4596c9e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_93aba063b4596c9e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_93aba063b4596c9e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_93aba063b4596c9e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_93aba063b4596c9e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_93aba063b4596c9e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_93aba063b4596c9e)]
    #[bench::space_run(args = (8usize), setup = setup_native_93aba063b4596c9e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_93aba063b4596c9e)]
    #[bench::alternating(args = (10usize), setup = setup_native_93aba063b4596c9e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_93aba063b4596c9e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_93aba063b4596c9e)]
    fn native_93aba063b4596c9e(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_93aba063b4596c9e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_93aba063b4596c9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_93ABA063B4596C9E,
        GROUP_NAME,
        "count_rust_w_s_d_d_93aba063b4596c9e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_93aba063b4596c9e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_93aba063b4596c9e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_93aba063b4596c9e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_93aba063b4596c9e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_93aba063b4596c9e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_93aba063b4596c9e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_93aba063b4596c9e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_93aba063b4596c9e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_93aba063b4596c9e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_93aba063b4596c9e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_93aba063b4596c9e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_93aba063b4596c9e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_93aba063b4596c9e)]
    fn rust_93aba063b4596c9e(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_93aba063b4596c9e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_93aba063b4596c9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_93ABA063B4596C9E,
        GROUP_NAME,
        "count_rust_w_s_d_d_93aba063b4596c9e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_93aba063b4596c9e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_93aba063b4596c9e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_93aba063b4596c9e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_93aba063b4596c9e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_93aba063b4596c9e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_93aba063b4596c9e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_93aba063b4596c9e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_93aba063b4596c9e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_93aba063b4596c9e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_93aba063b4596c9e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_93aba063b4596c9e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_93aba063b4596c9e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_93aba063b4596c9e)]
    fn reference_93aba063b4596c9e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_93aba063b4596c9e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_61d3a246b4316256(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_61D3A246B4316256,
        GROUP_NAME,
        "count_dotnet_s_season_d_1_61d3a246b4316256"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_61d3a246b4316256)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_61d3a246b4316256)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_61d3a246b4316256)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_61d3a246b4316256)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_61d3a246b4316256)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_61d3a246b4316256)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_61d3a246b4316256)]
    #[bench::zero_run(args = (7usize), setup = setup_native_61d3a246b4316256)]
    #[bench::space_run(args = (8usize), setup = setup_native_61d3a246b4316256)]
    #[bench::newline_run(args = (9usize), setup = setup_native_61d3a246b4316256)]
    #[bench::alternating(args = (10usize), setup = setup_native_61d3a246b4316256)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_61d3a246b4316256)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_61d3a246b4316256)]
    fn native_61d3a246b4316256(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_61d3a246b4316256"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_61d3a246b4316256(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_61D3A246B4316256,
        GROUP_NAME,
        "count_rust_s_season_d_1_61d3a246b4316256"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_61d3a246b4316256)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_61d3a246b4316256)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_61d3a246b4316256)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_61d3a246b4316256)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_61d3a246b4316256)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_61d3a246b4316256)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_61d3a246b4316256)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_61d3a246b4316256)]
    #[bench::space_run(args = (8usize), setup = setup_rust_61d3a246b4316256)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_61d3a246b4316256)]
    #[bench::alternating(args = (10usize), setup = setup_rust_61d3a246b4316256)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_61d3a246b4316256)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_61d3a246b4316256)]
    fn rust_61d3a246b4316256(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_61d3a246b4316256"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_61d3a246b4316256(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_61D3A246B4316256,
        GROUP_NAME,
        "count_rust_s_season_d_1_61d3a246b4316256"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_61d3a246b4316256)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_61d3a246b4316256)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_61d3a246b4316256)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_61d3a246b4316256)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_61d3a246b4316256)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_61d3a246b4316256)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_61d3a246b4316256)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_61d3a246b4316256)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_61d3a246b4316256)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_61d3a246b4316256)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_61d3a246b4316256)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_61d3a246b4316256)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_61d3a246b4316256)]
    fn reference_61d3a246b4316256(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_61d3a246b4316256"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c6c83044ae99642d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C6C83044AE99642D,
        GROUP_NAME,
        "count_dotnet_pattern_c6c83044ae99642d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c6c83044ae99642d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c6c83044ae99642d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c6c83044ae99642d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c6c83044ae99642d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c6c83044ae99642d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c6c83044ae99642d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c6c83044ae99642d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c6c83044ae99642d)]
    #[bench::space_run(args = (8usize), setup = setup_native_c6c83044ae99642d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c6c83044ae99642d)]
    #[bench::alternating(args = (10usize), setup = setup_native_c6c83044ae99642d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c6c83044ae99642d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c6c83044ae99642d)]
    fn native_c6c83044ae99642d(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c6c83044ae99642d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c6c83044ae99642d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C6C83044AE99642D,
        GROUP_NAME,
        "count_rust_pattern_c6c83044ae99642d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c6c83044ae99642d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c6c83044ae99642d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c6c83044ae99642d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c6c83044ae99642d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c6c83044ae99642d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c6c83044ae99642d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c6c83044ae99642d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c6c83044ae99642d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c6c83044ae99642d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c6c83044ae99642d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c6c83044ae99642d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c6c83044ae99642d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c6c83044ae99642d)]
    fn rust_c6c83044ae99642d(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c6c83044ae99642d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c6c83044ae99642d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C6C83044AE99642D,
        GROUP_NAME,
        "count_rust_pattern_c6c83044ae99642d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c6c83044ae99642d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c6c83044ae99642d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c6c83044ae99642d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c6c83044ae99642d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c6c83044ae99642d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c6c83044ae99642d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c6c83044ae99642d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c6c83044ae99642d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c6c83044ae99642d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c6c83044ae99642d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c6c83044ae99642d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c6c83044ae99642d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c6c83044ae99642d)]
    fn reference_c6c83044ae99642d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c6c83044ae99642d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c8724b6b549efda7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C8724B6B549EFDA7,
        GROUP_NAME,
        "count_dotnet_beginning_of_line_d_c8724b6b549efda7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c8724b6b549efda7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c8724b6b549efda7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c8724b6b549efda7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c8724b6b549efda7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c8724b6b549efda7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c8724b6b549efda7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c8724b6b549efda7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c8724b6b549efda7)]
    #[bench::space_run(args = (8usize), setup = setup_native_c8724b6b549efda7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c8724b6b549efda7)]
    #[bench::alternating(args = (10usize), setup = setup_native_c8724b6b549efda7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c8724b6b549efda7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c8724b6b549efda7)]
    fn native_c8724b6b549efda7(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c8724b6b549efda7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c8724b6b549efda7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C8724B6B549EFDA7,
        GROUP_NAME,
        "count_rust_beginning_of_line_d_c8724b6b549efda7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c8724b6b549efda7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c8724b6b549efda7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c8724b6b549efda7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c8724b6b549efda7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c8724b6b549efda7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c8724b6b549efda7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c8724b6b549efda7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c8724b6b549efda7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c8724b6b549efda7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c8724b6b549efda7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c8724b6b549efda7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c8724b6b549efda7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c8724b6b549efda7)]
    fn rust_c8724b6b549efda7(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c8724b6b549efda7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c8724b6b549efda7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C8724B6B549EFDA7,
        GROUP_NAME,
        "count_rust_beginning_of_line_d_c8724b6b549efda7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c8724b6b549efda7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c8724b6b549efda7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c8724b6b549efda7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c8724b6b549efda7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c8724b6b549efda7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c8724b6b549efda7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c8724b6b549efda7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c8724b6b549efda7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c8724b6b549efda7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c8724b6b549efda7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c8724b6b549efda7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c8724b6b549efda7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c8724b6b549efda7)]
    fn reference_c8724b6b549efda7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c8724b6b549efda7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_690bd3a84a6e73c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_690BD3A84A6E73C0,
        GROUP_NAME,
        "count_dotnet_s_file_filename_optional_690bd3a84a6e73c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_690bd3a84a6e73c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_690bd3a84a6e73c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_690bd3a84a6e73c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_690bd3a84a6e73c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_690bd3a84a6e73c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_690bd3a84a6e73c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_690bd3a84a6e73c0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_690bd3a84a6e73c0)]
    #[bench::space_run(args = (8usize), setup = setup_native_690bd3a84a6e73c0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_690bd3a84a6e73c0)]
    #[bench::alternating(args = (10usize), setup = setup_native_690bd3a84a6e73c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_690bd3a84a6e73c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_690bd3a84a6e73c0)]
    fn native_690bd3a84a6e73c0(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_690bd3a84a6e73c0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_690bd3a84a6e73c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_690BD3A84A6E73C0,
        GROUP_NAME,
        "count_rust_s_file_filename_optional_690bd3a84a6e73c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_690bd3a84a6e73c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_690bd3a84a6e73c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_690bd3a84a6e73c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_690bd3a84a6e73c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_690bd3a84a6e73c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_690bd3a84a6e73c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_690bd3a84a6e73c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_690bd3a84a6e73c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_690bd3a84a6e73c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_690bd3a84a6e73c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_690bd3a84a6e73c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_690bd3a84a6e73c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_690bd3a84a6e73c0)]
    fn rust_690bd3a84a6e73c0(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_690bd3a84a6e73c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_690bd3a84a6e73c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_690BD3A84A6E73C0,
        GROUP_NAME,
        "count_rust_s_file_filename_optional_690bd3a84a6e73c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_690bd3a84a6e73c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_690bd3a84a6e73c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_690bd3a84a6e73c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_690bd3a84a6e73c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_690bd3a84a6e73c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_690bd3a84a6e73c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_690bd3a84a6e73c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_690bd3a84a6e73c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_690bd3a84a6e73c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_690bd3a84a6e73c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_690bd3a84a6e73c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_690bd3a84a6e73c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_690bd3a84a6e73c0)]
    fn reference_690bd3a84a6e73c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_690bd3a84a6e73c0"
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
                criterion::BenchmarkId::new(NATIVE_18AF00904FA95A4A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_18af00904fa95a4a(regime);
                    bencher.iter(|| native_18af00904fa95a4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_18AF00904FA95A4A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_18af00904fa95a4a(regime);
                    bencher.iter(|| rust_18af00904fa95a4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_18AF00904FA95A4A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_18af00904fa95a4a(regime);
                    bencher.iter(|| reference_18af00904fa95a4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5AE91A75B6A57089.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5ae91a75b6a57089(regime);
                    bencher.iter(|| rust_5ae91a75b6a57089(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5AE91A75B6A57089.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ae91a75b6a57089(regime);
                    bencher.iter(|| reference_5ae91a75b6a57089(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AEDB8C9130CBAA8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aedb8c9130cbaa8d(regime);
                    bencher.iter(|| native_aedb8c9130cbaa8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AEDB8C9130CBAA8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aedb8c9130cbaa8d(regime);
                    bencher.iter(|| rust_aedb8c9130cbaa8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AEDB8C9130CBAA8D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aedb8c9130cbaa8d(regime);
                    bencher.iter(|| reference_aedb8c9130cbaa8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C33522C12EF425AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c33522c12ef425ad(regime);
                    bencher.iter(|| native_c33522c12ef425ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C33522C12EF425AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c33522c12ef425ad(regime);
                    bencher.iter(|| rust_c33522c12ef425ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C33522C12EF425AD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c33522c12ef425ad(regime);
                    bencher.iter(|| reference_c33522c12ef425ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DBB6F4CF463F808D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dbb6f4cf463f808d(regime);
                    bencher.iter(|| native_dbb6f4cf463f808d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DBB6F4CF463F808D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dbb6f4cf463f808d(regime);
                    bencher.iter(|| rust_dbb6f4cf463f808d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DBB6F4CF463F808D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dbb6f4cf463f808d(regime);
                    bencher.iter(|| reference_dbb6f4cf463f808d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0B4D6C526B2BCE49.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0b4d6c526b2bce49(regime);
                    bencher.iter(|| native_0b4d6c526b2bce49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0B4D6C526B2BCE49.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0b4d6c526b2bce49(regime);
                    bencher.iter(|| rust_0b4d6c526b2bce49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0B4D6C526B2BCE49.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0b4d6c526b2bce49(regime);
                    bencher.iter(|| reference_0b4d6c526b2bce49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9F7126D12B6712B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9f7126d12b6712b0(regime);
                    bencher.iter(|| native_9f7126d12b6712b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9F7126D12B6712B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9f7126d12b6712b0(regime);
                    bencher.iter(|| rust_9f7126d12b6712b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9F7126D12B6712B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9f7126d12b6712b0(regime);
                    bencher.iter(|| reference_9f7126d12b6712b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_055C36701B2072D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_055c36701b2072d8(regime);
                    bencher.iter(|| native_055c36701b2072d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_055C36701B2072D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_055c36701b2072d8(regime);
                    bencher.iter(|| rust_055c36701b2072d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_055C36701B2072D8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_055c36701b2072d8(regime);
                    bencher.iter(|| reference_055c36701b2072d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ACADDC61D9C624EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_acaddc61d9c624ea(regime);
                    bencher.iter(|| rust_acaddc61d9c624ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ACADDC61D9C624EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_acaddc61d9c624ea(regime);
                    bencher.iter(|| reference_acaddc61d9c624ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EF8A8737C5A36CA8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ef8a8737c5a36ca8(regime);
                    bencher.iter(|| native_ef8a8737c5a36ca8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EF8A8737C5A36CA8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ef8a8737c5a36ca8(regime);
                    bencher.iter(|| rust_ef8a8737c5a36ca8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EF8A8737C5A36CA8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ef8a8737c5a36ca8(regime);
                    bencher.iter(|| reference_ef8a8737c5a36ca8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_34000AC0D9E55131.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_34000ac0d9e55131(regime);
                    bencher.iter(|| native_34000ac0d9e55131(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_34000AC0D9E55131.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_34000ac0d9e55131(regime);
                    bencher.iter(|| rust_34000ac0d9e55131(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_34000AC0D9E55131.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_34000ac0d9e55131(regime);
                    bencher.iter(|| reference_34000ac0d9e55131(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7474686BEBFF1404.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7474686bebff1404(regime);
                    bencher.iter(|| native_7474686bebff1404(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7474686BEBFF1404.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7474686bebff1404(regime);
                    bencher.iter(|| rust_7474686bebff1404(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7474686BEBFF1404.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7474686bebff1404(regime);
                    bencher.iter(|| reference_7474686bebff1404(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_86EE4509DA39A24F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_86ee4509da39a24f(regime);
                    bencher.iter(|| native_86ee4509da39a24f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_86EE4509DA39A24F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_86ee4509da39a24f(regime);
                    bencher.iter(|| rust_86ee4509da39a24f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_86EE4509DA39A24F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_86ee4509da39a24f(regime);
                    bencher.iter(|| reference_86ee4509da39a24f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_45C7A0564ADF6911.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_45c7a0564adf6911(regime);
                    bencher.iter(|| native_45c7a0564adf6911(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_45C7A0564ADF6911.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_45c7a0564adf6911(regime);
                    bencher.iter(|| rust_45c7a0564adf6911(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_45C7A0564ADF6911.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_45c7a0564adf6911(regime);
                    bencher.iter(|| reference_45c7a0564adf6911(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_85908E1EC9F58F9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_85908e1ec9f58f9b(regime);
                    bencher.iter(|| native_85908e1ec9f58f9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_85908E1EC9F58F9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_85908e1ec9f58f9b(regime);
                    bencher.iter(|| rust_85908e1ec9f58f9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_85908E1EC9F58F9B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_85908e1ec9f58f9b(regime);
                    bencher.iter(|| reference_85908e1ec9f58f9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C8D149FDABB92C22.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c8d149fdabb92c22(regime);
                    bencher.iter(|| native_c8d149fdabb92c22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C8D149FDABB92C22.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c8d149fdabb92c22(regime);
                    bencher.iter(|| rust_c8d149fdabb92c22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C8D149FDABB92C22.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c8d149fdabb92c22(regime);
                    bencher.iter(|| reference_c8d149fdabb92c22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3FC07B9B38D87820.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3fc07b9b38d87820(regime);
                    bencher.iter(|| native_3fc07b9b38d87820(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3FC07B9B38D87820.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3fc07b9b38d87820(regime);
                    bencher.iter(|| rust_3fc07b9b38d87820(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3FC07B9B38D87820.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3fc07b9b38d87820(regime);
                    bencher.iter(|| reference_3fc07b9b38d87820(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A7E049936E270690.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a7e049936e270690(regime);
                    bencher.iter(|| native_a7e049936e270690(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A7E049936E270690.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a7e049936e270690(regime);
                    bencher.iter(|| rust_a7e049936e270690(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A7E049936E270690.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a7e049936e270690(regime);
                    bencher.iter(|| reference_a7e049936e270690(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E5B5A27D57911B1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e5b5a27d57911b1f(regime);
                    bencher.iter(|| native_e5b5a27d57911b1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E5B5A27D57911B1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e5b5a27d57911b1f(regime);
                    bencher.iter(|| rust_e5b5a27d57911b1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E5B5A27D57911B1F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e5b5a27d57911b1f(regime);
                    bencher.iter(|| reference_e5b5a27d57911b1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0AECE23696E03290.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0aece23696e03290(regime);
                    bencher.iter(|| native_0aece23696e03290(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0AECE23696E03290.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0aece23696e03290(regime);
                    bencher.iter(|| rust_0aece23696e03290(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0AECE23696E03290.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0aece23696e03290(regime);
                    bencher.iter(|| reference_0aece23696e03290(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_03F8F2F9FCB43DAB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_03f8f2f9fcb43dab(regime);
                    bencher.iter(|| native_03f8f2f9fcb43dab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_03F8F2F9FCB43DAB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_03f8f2f9fcb43dab(regime);
                    bencher.iter(|| rust_03f8f2f9fcb43dab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_03F8F2F9FCB43DAB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_03f8f2f9fcb43dab(regime);
                    bencher.iter(|| reference_03f8f2f9fcb43dab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_029C9570F3E8428C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_029c9570f3e8428c(regime);
                    bencher.iter(|| native_029c9570f3e8428c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_029C9570F3E8428C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_029c9570f3e8428c(regime);
                    bencher.iter(|| rust_029c9570f3e8428c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_029C9570F3E8428C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_029c9570f3e8428c(regime);
                    bencher.iter(|| reference_029c9570f3e8428c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E72A8ABFE33EFFFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e72a8abfe33efffa(regime);
                    bencher.iter(|| native_e72a8abfe33efffa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E72A8ABFE33EFFFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e72a8abfe33efffa(regime);
                    bencher.iter(|| rust_e72a8abfe33efffa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E72A8ABFE33EFFFA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e72a8abfe33efffa(regime);
                    bencher.iter(|| reference_e72a8abfe33efffa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3719741E1FA082EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3719741e1fa082ea(regime);
                    bencher.iter(|| native_3719741e1fa082ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3719741E1FA082EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3719741e1fa082ea(regime);
                    bencher.iter(|| rust_3719741e1fa082ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3719741E1FA082EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3719741e1fa082ea(regime);
                    bencher.iter(|| reference_3719741e1fa082ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4916DD9F449F7948.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4916dd9f449f7948(regime);
                    bencher.iter(|| native_4916dd9f449f7948(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4916DD9F449F7948.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4916dd9f449f7948(regime);
                    bencher.iter(|| rust_4916dd9f449f7948(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4916DD9F449F7948.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4916dd9f449f7948(regime);
                    bencher.iter(|| reference_4916dd9f449f7948(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_06E0656B045393C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_06e0656b045393c0(regime);
                    bencher.iter(|| native_06e0656b045393c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_06E0656B045393C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_06e0656b045393c0(regime);
                    bencher.iter(|| rust_06e0656b045393c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_06E0656B045393C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_06e0656b045393c0(regime);
                    bencher.iter(|| reference_06e0656b045393c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FC00A3C0BDA61817.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fc00a3c0bda61817(regime);
                    bencher.iter(|| native_fc00a3c0bda61817(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FC00A3C0BDA61817.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fc00a3c0bda61817(regime);
                    bencher.iter(|| rust_fc00a3c0bda61817(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FC00A3C0BDA61817.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fc00a3c0bda61817(regime);
                    bencher.iter(|| reference_fc00a3c0bda61817(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_93ABA063B4596C9E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_93aba063b4596c9e(regime);
                    bencher.iter(|| native_93aba063b4596c9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_93ABA063B4596C9E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_93aba063b4596c9e(regime);
                    bencher.iter(|| rust_93aba063b4596c9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_93ABA063B4596C9E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_93aba063b4596c9e(regime);
                    bencher.iter(|| reference_93aba063b4596c9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_61D3A246B4316256.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_61d3a246b4316256(regime);
                    bencher.iter(|| native_61d3a246b4316256(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_61D3A246B4316256.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_61d3a246b4316256(regime);
                    bencher.iter(|| rust_61d3a246b4316256(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_61D3A246B4316256.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_61d3a246b4316256(regime);
                    bencher.iter(|| reference_61d3a246b4316256(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C6C83044AE99642D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c6c83044ae99642d(regime);
                    bencher.iter(|| native_c6c83044ae99642d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C6C83044AE99642D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c6c83044ae99642d(regime);
                    bencher.iter(|| rust_c6c83044ae99642d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C6C83044AE99642D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c6c83044ae99642d(regime);
                    bencher.iter(|| reference_c6c83044ae99642d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C8724B6B549EFDA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c8724b6b549efda7(regime);
                    bencher.iter(|| native_c8724b6b549efda7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C8724B6B549EFDA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c8724b6b549efda7(regime);
                    bencher.iter(|| rust_c8724b6b549efda7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C8724B6B549EFDA7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c8724b6b549efda7(regime);
                    bencher.iter(|| reference_c8724b6b549efda7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_690BD3A84A6E73C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_690bd3a84a6e73c0(regime);
                    bencher.iter(|| native_690bd3a84a6e73c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_690BD3A84A6E73C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_690bd3a84a6e73c0(regime);
                    bencher.iter(|| rust_690bd3a84a6e73c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_690BD3A84A6E73C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_690bd3a84a6e73c0(regime);
                    bencher.iter(|| reference_690bd3a84a6e73c0(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_18AF00904FA95A4A , RUST_18AF00904FA95A4A , REFERENCE_18AF00904FA95A4A , RUST_5AE91A75B6A57089 , REFERENCE_5AE91A75B6A57089 , NATIVE_AEDB8C9130CBAA8D , RUST_AEDB8C9130CBAA8D , REFERENCE_AEDB8C9130CBAA8D , NATIVE_C33522C12EF425AD , RUST_C33522C12EF425AD , REFERENCE_C33522C12EF425AD , NATIVE_DBB6F4CF463F808D , RUST_DBB6F4CF463F808D , REFERENCE_DBB6F4CF463F808D , NATIVE_0B4D6C526B2BCE49 , RUST_0B4D6C526B2BCE49 , REFERENCE_0B4D6C526B2BCE49 , NATIVE_9F7126D12B6712B0 , RUST_9F7126D12B6712B0 , REFERENCE_9F7126D12B6712B0 , NATIVE_055C36701B2072D8 , RUST_055C36701B2072D8 , REFERENCE_055C36701B2072D8 , RUST_ACADDC61D9C624EA , REFERENCE_ACADDC61D9C624EA , NATIVE_EF8A8737C5A36CA8 , RUST_EF8A8737C5A36CA8 , REFERENCE_EF8A8737C5A36CA8 , NATIVE_34000AC0D9E55131 , RUST_34000AC0D9E55131 , REFERENCE_34000AC0D9E55131 , NATIVE_7474686BEBFF1404 , RUST_7474686BEBFF1404 , REFERENCE_7474686BEBFF1404 , NATIVE_86EE4509DA39A24F , RUST_86EE4509DA39A24F , REFERENCE_86EE4509DA39A24F , NATIVE_45C7A0564ADF6911 , RUST_45C7A0564ADF6911 , REFERENCE_45C7A0564ADF6911 , NATIVE_85908E1EC9F58F9B , RUST_85908E1EC9F58F9B , REFERENCE_85908E1EC9F58F9B , NATIVE_C8D149FDABB92C22 , RUST_C8D149FDABB92C22 , REFERENCE_C8D149FDABB92C22 , NATIVE_3FC07B9B38D87820 , RUST_3FC07B9B38D87820 , REFERENCE_3FC07B9B38D87820 , NATIVE_A7E049936E270690 , RUST_A7E049936E270690 , REFERENCE_A7E049936E270690 , NATIVE_E5B5A27D57911B1F , RUST_E5B5A27D57911B1F , REFERENCE_E5B5A27D57911B1F , NATIVE_0AECE23696E03290 , RUST_0AECE23696E03290 , REFERENCE_0AECE23696E03290 , NATIVE_03F8F2F9FCB43DAB , RUST_03F8F2F9FCB43DAB , REFERENCE_03F8F2F9FCB43DAB , NATIVE_029C9570F3E8428C , RUST_029C9570F3E8428C , REFERENCE_029C9570F3E8428C , NATIVE_E72A8ABFE33EFFFA , RUST_E72A8ABFE33EFFFA , REFERENCE_E72A8ABFE33EFFFA , NATIVE_3719741E1FA082EA , RUST_3719741E1FA082EA , REFERENCE_3719741E1FA082EA , NATIVE_4916DD9F449F7948 , RUST_4916DD9F449F7948 , REFERENCE_4916DD9F449F7948 , NATIVE_06E0656B045393C0 , RUST_06E0656B045393C0 , REFERENCE_06E0656B045393C0 , NATIVE_FC00A3C0BDA61817 , RUST_FC00A3C0BDA61817 , REFERENCE_FC00A3C0BDA61817 , NATIVE_93ABA063B4596C9E , RUST_93ABA063B4596C9E , REFERENCE_93ABA063B4596C9E , NATIVE_61D3A246B4316256 , RUST_61D3A246B4316256 , REFERENCE_61D3A246B4316256 , NATIVE_C6C83044AE99642D , RUST_C6C83044AE99642D , REFERENCE_C6C83044AE99642D , NATIVE_C8724B6B549EFDA7 , RUST_C8724B6B549EFDA7 , REFERENCE_C8724B6B549EFDA7 , NATIVE_690BD3A84A6E73C0 , RUST_690BD3A84A6E73C0 , REFERENCE_690BD3A84A6E73C0] , } , } ,);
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
