//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_alternation_unicode_000";
regexity::regex!(Native0, "(?i)(pass(word|phrase|code)?|pin)", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(?i)(pass(word|phrase|code)?|pin)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(?i)(password|passwd|pwd|secret|token|api[_-]?key|db[_-]?cred)",
    dialect = Go
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "(?i)(password|passwd|pwd|secret|token|api[_-]?key|db[_-]?cred)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(?i)(user(name)?|login)", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(?i)(user(name)?|login)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(?i)(sk-[a-zA-Z0-9]{8,}|sk_live_[a-zA-Z0-9]+|Bearer\\s+[a-zA-Z0-9._\\-]+|(?:key|token)=[a-zA-Z0-9._\\-]+)",
    dialect = Go
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "(?i)(sk-[a-zA-Z0-9]{8,}|sk_live_[a-zA-Z0-9]+|Bearer\\s+[a-zA-Z0-9._\\-]+|(?:key|token)=[a-zA-Z0-9._\\-]+)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "(\\$\\{[a-zA-Z_]\\w*\\}|\\$[a-zA-Z_]\\w*)",
    dialect = Go
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "(\\$\\{[a-zA-Z_]\\w*\\}|\\$[a-zA-Z_]\\w*)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "(?i)(#\\s*Experimental|All APIs in this package are experimental|This API is EXPERIMENTAL|is currently experimental)",
    dialect = Go
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "(?i)(#\\s*Experimental|All APIs in this package are experimental|This API is EXPERIMENTAL|is currently experimental)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "([a-fA-F0-9]{9,}|([^\\/])+\\.([^\\/]){2,}|((n|k|u|L|t|S)[a-zA-Z0-9]{5,}(CNTRL|Djz1H|LV5CY|mxgaY|jNy1b))|(([^\\/])+\\@passkey))",
    dialect = Go
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "([a-fA-F0-9]{9,}|([^\\/])+\\.([^\\/]){2,}|((n|k|u|L|t|S)[a-zA-Z0-9]{5,}(CNTRL|Djz1H|LV5CY|mxgaY|jNy1b))|(([^\\/])+\\@passkey))",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(\\d+|\\D+)", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(\\d+|\\D+)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(__|[-./]|[^a-zA-Z0-9-./_])", dialect = Go);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(__|[-./]|[^a-zA-Z0-9-./_])", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "( fetch | pull | push | clone | remote add.+-f | submodule )",
    dialect = Go
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "( fetch | pull | push | clone | remote add.+-f | submodule )",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "(?i)([?&](?:key|client_secret|access_token|refresh_token)=)[^&\"\\s]+",
    dialect = Go
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "(?i)([?&](?:key|client_secret|access_token|refresh_token)=)[^&\"\\s]+",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "(\\d\\.\\d+)(?:\\.\\d+|[a-z]+\\d)", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "(\\d\\.\\d+)(?:\\.\\d+|[a-z]+\\d)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "(?s)(<D:(response|lockroot)>)<D:href>/?([^<]*)/?</D:href>",
    dialect = Go
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "(?s)(<D:(response|lockroot)>)<D:href>/?([^<]*)/?</D:href>",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "([A-UW-Z)])( LICENSE)?\\s*[,(-]?\\s*(V|V\\.|VER|VER\\.|VERSION|VERSION-|-)?\\s*([1-9](\\.\\d)*)[)]?",
    dialect = Go
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "([A-UW-Z)])( LICENSE)?\\s*[,(-]?\\s*(V|V\\.|VER|VER\\.|VERSION|VERSION-|-)?\\s*([1-9](\\.\\d)*)[)]?",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "(.+)\\s+(.+)\\s+\\((push|fetch)\\)", dialect = Go);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "(.+)\\s+(.+)\\s+\\((push|fetch)\\)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "(\\w+)\\.forEach\\s*\\{\\s*(?:\\$0|it)\\s*\\(",
    dialect = Go
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "(\\w+)\\.forEach\\s*\\{\\s*(?:\\$0|it)\\s*\\(",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "(\\w+)\\.(?:append|add|push|insert)\\s*\\(",
    dialect = Go
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "(\\w+)\\.(?:append|add|push|insert)\\s*\\(",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "(?i)(password|passwd|pwd|secret|token|api_key|apikey|access_token|client_secret|auth_token|private_key)=[^&\\s]+",
    dialect = Go
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "(?i)(password|passwd|pwd|secret|token|api_key|apikey|access_token|client_secret|auth_token|private_key)=[^&\\s]+",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "(?i)(password|secret|token)\\s*[:=]\\s*\\S+",
    dialect = Go
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "(?i)(password|secret|token)\\s*[:=]\\s*\\S+",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "(?i)([A-Z]:\\\\Users\\\\|/(?:home|Users)/)[^/\\\\:\\s\"']+",
    dialect = Go
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "(?i)([A-Z]:\\\\Users\\\\|/(?:home|Users)/)[^/\\\\:\\s\"']+",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "(([=><%!])+|)( |)((\\d|_)+)", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "(([=><%!])+|)( |)((\\d|_)+)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "(ttl|hlim)=(\\d+)", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "(ttl|hlim)=(\\d+)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "(--username|--password) [^ ]*", dialect = Go);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "(--username|--password) [^ ]*", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "(open|write|read) .+[\\\\/].+[\\\\/]index[^\\\\/]+[\\\\/][^\\\\/]+: ",
    dialect = Go
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "(open|write|read) .+[\\\\/].+[\\\\/]index[^\\\\/]+[\\\\/][^\\\\/]+: ",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "(uid|gid|groups)=\\d+\\([\\w\\-]+\\)",
    dialect = Go
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "(uid|gid|groups)=\\d+\\([\\w\\-]+\\)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "(--|#|\\\\|mysqldump|SHOW CREATE)[^\\n]*\\n",
    dialect = Go
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "(--|#|\\\\|mysqldump|SHOW CREATE)[^\\n]*\\n",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "[/\\\\]((?:\\.\\.|node_modules)[/\\\\][\\w@][\\w@./\\\\-]*)",
    dialect = Go
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "[/\\\\]((?:\\.\\.|node_modules)[/\\\\][\\w@][\\w@./\\\\-]*)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "(?si)[:+](become|execute(?:-multi|-silent)?|reload(?:-sync)?|preview|(?:change|bg-transform|transform)-(?:query|prompt|(?:border|list|preview|input|header|footer)-label|header-lines|header|footer|search|with-nth|nth|pointer|ghost)|bg-transform|transform|change-(?:preview-window|preview|multi)|(?:re|un|toggle-)bind|pos|put|print|search|trigger)",
    dialect = Go
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "(?si)[:+](become|execute(?:-multi|-silent)?|reload(?:-sync)?|preview|(?:change|bg-transform|transform)-(?:query|prompt|(?:border|list|preview|input|header|footer)-label|header-lines|header|footer|search|with-nth|nth|pointer|ghost)|bg-transform|transform|change-(?:preview-window|preview|multi)|(?:re|un|toggle-)bind|pos|put|print|search|trigger)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "(?i)exit (?:code|status) (\\d+)", dialect = Go);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "(?i)exit (?:code|status) (\\d+)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "(?i)must be set|missing required", dialect = Go);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "(?i)must be set|missing required", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "(?im)\\s+(where|group\\s+by|having|order|limit|with)\\s+?",
    dialect = Go
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "(?im)\\s+(where|group\\s+by|having|order|limit|with)\\s+?",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "(?im)\\s+(full\\s+outer\\s+join|left\\s+outer\\s+join|right\\s+outer\\s+join|full\\s+join|cross\\s+join|inner\\s+join|outer\\s+join|left\\s+join|right\\s+join|join)\\s+?",
    dialect = Go
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "(?im)\\s+(full\\s+outer\\s+join|left\\s+outer\\s+join|right\\s+outer\\s+join|full\\s+join|cross\\s+join|inner\\s+join|outer\\s+join|left\\s+join|right\\s+join|join)\\s+?",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 1468usize,
        id: "c1ec70e12bcb845b",
        pattern: "(?i)(pass(word|phrase|code)?|pin)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/projectdiscovery/nuclei/blob/84b464e6bdc2e9e964d4be19b1a603b2483f79fb/pkg/js/libs/ssh/ssh.go",
        dialect: "go",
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
        index: 16093usize,
        id: "9ffd7124a5450da5",
        pattern: "(?i)(password|passwd|pwd|secret|token|api[_-]?key|db[_-]?cred)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Armur-Ai/Pentest-Swarm-AI/blob/1a0a42a6f6088e0ff9007a25d93db8f8a396cbd4/internal/tools/sqlmap.go#L199",
        dialect: "go",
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
        index: 1471usize,
        id: "7056ba48cf174518",
        pattern: "(?i)(user(name)?|login)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/projectdiscovery/nuclei/blob/84b464e6bdc2e9e964d4be19b1a603b2483f79fb/pkg/js/libs/ssh/ssh.go",
        dialect: "go",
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
        index: 15797usize,
        id: "bae33f2877b4e2f1",
        pattern: "(?i)(sk-[a-zA-Z0-9]{8,}|sk_live_[a-zA-Z0-9]+|Bearer\\s+[a-zA-Z0-9._\\-]+|(?:key|token)=[a-zA-Z0-9._\\-]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mvanhorn/printing-press-library/blob/1af8d703aa36f1da832b5146e0948acfaa7620b9/library/social-and-messaging/respondio/internal/cliutil/text.go#L109",
        dialect: "go",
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
        index: 2583usize,
        id: "801ac2c08cbcc15a",
        pattern: "(\\$\\{[a-zA-Z_]\\w*\\}|\\$[a-zA-Z_]\\w*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/templates/vars/vars.go",
        dialect: "go",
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
        index: 1429usize,
        id: "42523a0a1544d670",
        pattern: "(?i)(#\\s*Experimental|All APIs in this package are experimental|This API is EXPERIMENTAL|is currently experimental)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/etcd-io/etcd/blob/23a4e406a2e70a807486b4c40a9e24da493886bf/tools/check-grpc-experimental/main.go",
        dialect: "go",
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
        index: 2539usize,
        id: "36f82b26127026e4",
        pattern: "([a-fA-F0-9]{9,}|([^\\/])+\\.([^\\/]){2,}|((n|k|u|L|t|S)[a-zA-Z0-9]{5,}(CNTRL|Djz1H|LV5CY|mxgaY|jNy1b))|(([^\\/])+\\@passkey))",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tailscale/tailscale/blob/af4b7b03633a5fe06e6fc274e27fc369007a0e66/tsweb/tsweb.go",
        dialect: "go",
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
        index: 16651usize,
        id: "8b268b56b4f386c8",
        pattern: "(\\d+|\\D+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ethancroissants/mostlymatter/blob/6ff741afba38c894532ddbc644a28fc9ffe36360/server/public/plugin/checker/internal/version/version.go#L63",
        dialect: "go",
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
        index: 2983usize,
        id: "f8900e81a9f71249",
        pattern: "(__|[-./]|[^a-zA-Z0-9-./_])",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/staging/src/k8s.io/apiserver/pkg/cel/escaping.go",
        dialect: "go",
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
        index: 495usize,
        id: "d86aecce5c376d59",
        pattern: "( fetch | pull | push | clone | remote add.+-f | submodule )",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cli/cli/blob/cc831722b71c3fc1603e6473bd1d9da27c0605e5/internal/run/stub.go",
        dialect: "go",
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
        index: 15946usize,
        id: "bfd0663f6008814b",
        pattern: "(?i)([?&](?:key|client_secret|access_token|refresh_token)=)[^&\"\\s]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/BingChanCN/BC2api/blob/6247c3c4add3697d0efc779829e34aedbac66962/backend/internal/service/gemini_messages_compat_service.go#L1748",
        dialect: "go",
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
        index: 2773usize,
        id: "b81d50d9f705c7c7",
        pattern: "(\\d\\.\\d+)(?:\\.\\d+|[a-z]+\\d)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golangci/golangci-lint/blob/f34e0bb6c3f4a48513018de81894f5bca1e186c1/pkg/goutil/version.go",
        dialect: "go",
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
        index: 1709usize,
        id: "8b99093739f32e88",
        pattern: "(?s)(<D:(response|lockroot)>)<D:href>/?([^<]*)/?</D:href>",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tailscale/tailscale/blob/af4b7b03633a5fe06e6fc274e27fc369007a0e66/drive/driveimpl/compositedav/rewriting.go",
        dialect: "go",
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
        index: 2356usize,
        id: "d84a1d759f5274b3",
        pattern: "([A-UW-Z)])( LICENSE)?\\s*[,(-]?\\s*(V|V\\.|VER|VER\\.|VERSION|VERSION-|-)?\\s*([1-9](\\.\\d)*)[)]?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/licensing/normalize.go",
        dialect: "go",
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
        index: 717usize,
        id: "62353e86dd3bb421",
        pattern: "(.+)\\s+(.+)\\s+\\((push|fetch)\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cli/cli/blob/cc831722b71c3fc1603e6473bd1d9da27c0605e5/git/client.go",
        dialect: "go",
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
        index: 16188usize,
        id: "466b64c1fdd203bd",
        pattern: "(\\w+)\\.forEach\\s*\\{\\s*(?:\\$0|it)\\s*\\(",
        engine: "Go regexp (RE2)",
        url: "https://github.com/zzet/gortex/blob/f9e3f442f49b3ebeca85869a45ba41e1abaa24a7/internal/parser/languages/swift_closures.go#L15",
        dialect: "go",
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
        index: 16189usize,
        id: "77152856e20e69f3",
        pattern: "(\\w+)\\.(?:append|add|push|insert)\\s*\\(",
        engine: "Go regexp (RE2)",
        url: "https://github.com/zzet/gortex/blob/f9e3f442f49b3ebeca85869a45ba41e1abaa24a7/internal/parser/languages/swift_closures.go#L19",
        dialect: "go",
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
        index: 1469usize,
        id: "95add066dde89123",
        pattern: "(?i)(password|passwd|pwd|secret|token|api_key|apikey|access_token|client_secret|auth_token|private_key)=[^&\\s]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/x/http/trace.go",
        dialect: "go",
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
        index: 16110usize,
        id: "4c3b2e61d351a44a",
        pattern: "(?i)(password|secret|token)\\s*[:=]\\s*\\S+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kdlbs/kandev/blob/4d8763e4de852701f22345c7ac115ffdfac30664/apps/backend/internal/agent/runtime/routingerr/sanitize.go#L34",
        dialect: "go",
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
        index: 16384usize,
        id: "a1a0f26de44628b0",
        pattern: "(?i)([A-Z]:\\\\Users\\\\|/(?:home|Users)/)[^/\\\\:\\s\"']+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/esengine/DeepSeek-Reasonix/blob/eac151f2c04bfe4b6dbec86401652c4a74b61731/desktop/crash_app.go#L31",
        dialect: "go",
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
        index: 585usize,
        id: "123192f4293be808",
        pattern: "(([=><%!])+|)( |)((\\d|_)+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-delve/delve/blob/3b77598674c20a03bdfa41a5d0e3f42943d532ac/pkg/proc/target_group.go",
        dialect: "go",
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
        index: 3221usize,
        id: "1dad0241bc6bd229",
        pattern: "(ttl|hlim)=(\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/ping/ping_notwindows.go",
        dialect: "go",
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
        index: 621usize,
        id: "23f9efdbbb7feef7",
        pattern: "(--username|--password) [^ ]*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/util/helm/cmd.go",
        dialect: "go",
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
        index: 3160usize,
        id: "fee8e10c9e5afc00",
        pattern: "(open|write|read) .+[\\\\/].+[\\\\/]index[^\\\\/]+[\\\\/][^\\\\/]+: ",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/cmd/infra/stcrashreceiver/sentry.go",
        dialect: "go",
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
        index: 16482usize,
        id: "58c9daca1210a490",
        pattern: "(uid|gid|groups)=\\d+\\([\\w\\-]+\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/SecH0us3/swazz/blob/00bf0daeecc7aa597eec0d128f015a234611250b/packages/container/internal/analyzer/cmdi.go#L18",
        dialect: "go",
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
        index: 622usize,
        id: "e6f57c9bfa93daa8",
        pattern: "(--|#|\\\\|mysqldump|SHOW CREATE)[^\\n]*\\n",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ory/kratos/blob/b86338da04a040247a07f46100a86dcfb3875909/oryx/sqlcon/dockertest/test_helper.go",
        dialect: "go",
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
        index: 5474usize,
        id: "2b6c5bc828fa1a3a",
        pattern: "[/\\\\]((?:\\.\\.|node_modules)[/\\\\][\\w@][\\w@./\\\\-]*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/common/hexec/exec.go",
        dialect: "go",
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
        index: 1746usize,
        id: "5f5af61cf9334b2f",
        pattern: "(?si)[:+](become|execute(?:-multi|-silent)?|reload(?:-sync)?|preview|(?:change|bg-transform|transform)-(?:query|prompt|(?:border|list|preview|input|header|footer)-label|header-lines|header|footer|search|with-nth|nth|pointer|ghost)|bg-transform|transform|change-(?:preview-window|preview|multi)|(?:re|un|toggle-)bind|pos|put|print|search|trigger)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/junegunn/fzf/blob/f7ae439ff5b2f8298716d39783a546db793b0625/src/options.go",
        dialect: "go",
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
        index: 15672usize,
        id: "396561aa2ca4454f",
        pattern: "(?i)exit (?:code|status) (\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/JuliusBrussee/caveman/blob/17f9f2ec2377b0bfe16b52ee03a462e7f0a02bc8/rewriter/gate.go#L49",
        dialect: "go",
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
        index: 16623usize,
        id: "02c2ed5fdc146ef9",
        pattern: "(?i)must be set|missing required",
        engine: "Go regexp (RE2)",
        url: "https://github.com/coolify-terraform/terraform-provider-coolify/blob/ce331a7e2f856e4c7490828b50d8077370fcb917/internal/service/service/resource_test.go#L849",
        dialect: "go",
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
        index: 1617usize,
        id: "3de74207e45bbd8a",
        pattern: "(?im)\\s+(where|group\\s+by|having|order|limit|with)\\s+?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pocketbase/pocketbase/blob/bc8ffed4e7265a70a6e8de76c0b0b48b945e19ef/core/view.go",
        dialect: "go",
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
        index: 1616usize,
        id: "b369c225a432204b",
        pattern: "(?im)\\s+(full\\s+outer\\s+join|left\\s+outer\\s+join|right\\s+outer\\s+join|full\\s+join|cross\\s+join|inner\\s+join|outer\\s+join|left\\s+join|right\\s+join|join)\\s+?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pocketbase/pocketbase/blob/bc8ffed4e7265a70a6e8de76c0b0b48b945e19ef/core/view.go",
        dialect: "go",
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
    fn setup_rust_c1ec70e12bcb845b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C1EC70E12BCB845B,
        GROUP_NAME,
        "count_rust_i_pass_word_phrase_c1ec70e12bcb845b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c1ec70e12bcb845b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c1ec70e12bcb845b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c1ec70e12bcb845b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c1ec70e12bcb845b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c1ec70e12bcb845b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c1ec70e12bcb845b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c1ec70e12bcb845b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c1ec70e12bcb845b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c1ec70e12bcb845b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c1ec70e12bcb845b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c1ec70e12bcb845b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c1ec70e12bcb845b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c1ec70e12bcb845b)]
    fn rust_c1ec70e12bcb845b(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c1ec70e12bcb845b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c1ec70e12bcb845b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C1EC70E12BCB845B,
        GROUP_NAME,
        "count_rust_i_pass_word_phrase_c1ec70e12bcb845b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c1ec70e12bcb845b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c1ec70e12bcb845b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c1ec70e12bcb845b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c1ec70e12bcb845b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c1ec70e12bcb845b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c1ec70e12bcb845b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c1ec70e12bcb845b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c1ec70e12bcb845b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c1ec70e12bcb845b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c1ec70e12bcb845b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c1ec70e12bcb845b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c1ec70e12bcb845b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c1ec70e12bcb845b)]
    fn reference_c1ec70e12bcb845b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c1ec70e12bcb845b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9ffd7124a5450da5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9FFD7124A5450DA5,
        GROUP_NAME,
        "count_rust_i_password_passwd_pwd_9ffd7124a5450da5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9ffd7124a5450da5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9ffd7124a5450da5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9ffd7124a5450da5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9ffd7124a5450da5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9ffd7124a5450da5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9ffd7124a5450da5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9ffd7124a5450da5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9ffd7124a5450da5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9ffd7124a5450da5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9ffd7124a5450da5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9ffd7124a5450da5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9ffd7124a5450da5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9ffd7124a5450da5)]
    fn rust_9ffd7124a5450da5(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9ffd7124a5450da5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9ffd7124a5450da5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9FFD7124A5450DA5,
        GROUP_NAME,
        "count_rust_i_password_passwd_pwd_9ffd7124a5450da5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9ffd7124a5450da5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9ffd7124a5450da5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9ffd7124a5450da5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9ffd7124a5450da5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9ffd7124a5450da5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9ffd7124a5450da5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9ffd7124a5450da5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9ffd7124a5450da5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9ffd7124a5450da5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9ffd7124a5450da5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9ffd7124a5450da5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9ffd7124a5450da5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9ffd7124a5450da5)]
    fn reference_9ffd7124a5450da5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9ffd7124a5450da5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7056ba48cf174518(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7056BA48CF174518,
        GROUP_NAME,
        "count_rust_i_user_name_login_7056ba48cf174518"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7056ba48cf174518)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7056ba48cf174518)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7056ba48cf174518)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7056ba48cf174518)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7056ba48cf174518)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7056ba48cf174518)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7056ba48cf174518)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7056ba48cf174518)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7056ba48cf174518)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7056ba48cf174518)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7056ba48cf174518)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7056ba48cf174518)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7056ba48cf174518)]
    fn rust_7056ba48cf174518(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7056ba48cf174518"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7056ba48cf174518(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7056BA48CF174518,
        GROUP_NAME,
        "count_rust_i_user_name_login_7056ba48cf174518"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7056ba48cf174518)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7056ba48cf174518)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7056ba48cf174518)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7056ba48cf174518)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7056ba48cf174518)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7056ba48cf174518)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7056ba48cf174518)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7056ba48cf174518)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7056ba48cf174518)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7056ba48cf174518)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7056ba48cf174518)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7056ba48cf174518)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7056ba48cf174518)]
    fn reference_7056ba48cf174518(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7056ba48cf174518"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bae33f2877b4e2f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BAE33F2877B4E2F1,
        GROUP_NAME,
        "count_rust_i_sk_a_za_bae33f2877b4e2f1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bae33f2877b4e2f1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bae33f2877b4e2f1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bae33f2877b4e2f1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bae33f2877b4e2f1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bae33f2877b4e2f1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bae33f2877b4e2f1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bae33f2877b4e2f1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bae33f2877b4e2f1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bae33f2877b4e2f1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bae33f2877b4e2f1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bae33f2877b4e2f1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bae33f2877b4e2f1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bae33f2877b4e2f1)]
    fn rust_bae33f2877b4e2f1(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bae33f2877b4e2f1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bae33f2877b4e2f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BAE33F2877B4E2F1,
        GROUP_NAME,
        "count_rust_i_sk_a_za_bae33f2877b4e2f1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bae33f2877b4e2f1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bae33f2877b4e2f1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bae33f2877b4e2f1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bae33f2877b4e2f1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bae33f2877b4e2f1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bae33f2877b4e2f1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bae33f2877b4e2f1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bae33f2877b4e2f1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bae33f2877b4e2f1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bae33f2877b4e2f1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bae33f2877b4e2f1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bae33f2877b4e2f1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bae33f2877b4e2f1)]
    fn reference_bae33f2877b4e2f1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bae33f2877b4e2f1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_801ac2c08cbcc15a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_801AC2C08CBCC15A,
        GROUP_NAME,
        "count_rust_a_za_z_w_801ac2c08cbcc15a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_801ac2c08cbcc15a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_801ac2c08cbcc15a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_801ac2c08cbcc15a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_801ac2c08cbcc15a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_801ac2c08cbcc15a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_801ac2c08cbcc15a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_801ac2c08cbcc15a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_801ac2c08cbcc15a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_801ac2c08cbcc15a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_801ac2c08cbcc15a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_801ac2c08cbcc15a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_801ac2c08cbcc15a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_801ac2c08cbcc15a)]
    fn rust_801ac2c08cbcc15a(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_801ac2c08cbcc15a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_801ac2c08cbcc15a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_801AC2C08CBCC15A,
        GROUP_NAME,
        "count_rust_a_za_z_w_801ac2c08cbcc15a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_801ac2c08cbcc15a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_801ac2c08cbcc15a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_801ac2c08cbcc15a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_801ac2c08cbcc15a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_801ac2c08cbcc15a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_801ac2c08cbcc15a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_801ac2c08cbcc15a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_801ac2c08cbcc15a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_801ac2c08cbcc15a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_801ac2c08cbcc15a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_801ac2c08cbcc15a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_801ac2c08cbcc15a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_801ac2c08cbcc15a)]
    fn reference_801ac2c08cbcc15a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_801ac2c08cbcc15a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_42523a0a1544d670(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_42523A0A1544D670,
        GROUP_NAME,
        "count_rust_i_s_experimental_all_42523a0a1544d670"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_42523a0a1544d670)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_42523a0a1544d670)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_42523a0a1544d670)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_42523a0a1544d670)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_42523a0a1544d670)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_42523a0a1544d670)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_42523a0a1544d670)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_42523a0a1544d670)]
    #[bench::space_run(args = (8usize), setup = setup_rust_42523a0a1544d670)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_42523a0a1544d670)]
    #[bench::alternating(args = (10usize), setup = setup_rust_42523a0a1544d670)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_42523a0a1544d670)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_42523a0a1544d670)]
    fn rust_42523a0a1544d670(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_42523a0a1544d670"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_42523a0a1544d670(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_42523A0A1544D670,
        GROUP_NAME,
        "count_rust_i_s_experimental_all_42523a0a1544d670"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_42523a0a1544d670)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_42523a0a1544d670)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_42523a0a1544d670)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_42523a0a1544d670)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_42523a0a1544d670)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_42523a0a1544d670)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_42523a0a1544d670)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_42523a0a1544d670)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_42523a0a1544d670)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_42523a0a1544d670)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_42523a0a1544d670)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_42523a0a1544d670)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_42523a0a1544d670)]
    fn reference_42523a0a1544d670(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_42523a0a1544d670"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_36f82b26127026e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_36F82B26127026E4,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_36f82b26127026e4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_36f82b26127026e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_36f82b26127026e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_36f82b26127026e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_36f82b26127026e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_36f82b26127026e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_36f82b26127026e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_36f82b26127026e4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_36f82b26127026e4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_36f82b26127026e4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_36f82b26127026e4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_36f82b26127026e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_36f82b26127026e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_36f82b26127026e4)]
    fn rust_36f82b26127026e4(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_36f82b26127026e4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_36f82b26127026e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_36F82B26127026E4,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_36f82b26127026e4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_36f82b26127026e4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_36f82b26127026e4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_36f82b26127026e4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_36f82b26127026e4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_36f82b26127026e4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_36f82b26127026e4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_36f82b26127026e4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_36f82b26127026e4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_36f82b26127026e4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_36f82b26127026e4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_36f82b26127026e4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_36f82b26127026e4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_36f82b26127026e4)]
    fn reference_36f82b26127026e4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_36f82b26127026e4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8b268b56b4f386c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8B268B56B4F386C8, GROUP_NAME, "count_rust_d_d_8b268b56b4f386c8")]
    #[bench::empty(args = (0usize), setup = setup_rust_8b268b56b4f386c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8b268b56b4f386c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8b268b56b4f386c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8b268b56b4f386c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8b268b56b4f386c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8b268b56b4f386c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8b268b56b4f386c8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8b268b56b4f386c8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8b268b56b4f386c8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8b268b56b4f386c8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8b268b56b4f386c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8b268b56b4f386c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8b268b56b4f386c8)]
    fn rust_8b268b56b4f386c8(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8b268b56b4f386c8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8b268b56b4f386c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8B268B56B4F386C8,
        GROUP_NAME,
        "count_rust_d_d_8b268b56b4f386c8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8b268b56b4f386c8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8b268b56b4f386c8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8b268b56b4f386c8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8b268b56b4f386c8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8b268b56b4f386c8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8b268b56b4f386c8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8b268b56b4f386c8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8b268b56b4f386c8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8b268b56b4f386c8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8b268b56b4f386c8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8b268b56b4f386c8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8b268b56b4f386c8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8b268b56b4f386c8)]
    fn reference_8b268b56b4f386c8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8b268b56b4f386c8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f8900e81a9f71249(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F8900E81A9F71249,
        GROUP_NAME,
        "count_rust_a_za_z0_9_f8900e81a9f71249"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f8900e81a9f71249)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f8900e81a9f71249)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f8900e81a9f71249)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f8900e81a9f71249)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f8900e81a9f71249)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f8900e81a9f71249)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f8900e81a9f71249)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f8900e81a9f71249)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f8900e81a9f71249)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f8900e81a9f71249)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f8900e81a9f71249)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f8900e81a9f71249)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f8900e81a9f71249)]
    fn rust_f8900e81a9f71249(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f8900e81a9f71249"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f8900e81a9f71249(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F8900E81A9F71249,
        GROUP_NAME,
        "count_rust_a_za_z0_9_f8900e81a9f71249"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f8900e81a9f71249)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f8900e81a9f71249)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f8900e81a9f71249)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f8900e81a9f71249)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f8900e81a9f71249)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f8900e81a9f71249)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f8900e81a9f71249)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f8900e81a9f71249)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f8900e81a9f71249)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f8900e81a9f71249)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f8900e81a9f71249)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f8900e81a9f71249)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f8900e81a9f71249)]
    fn reference_f8900e81a9f71249(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f8900e81a9f71249"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d86aecce5c376d59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D86AECCE5C376D59,
        GROUP_NAME,
        "count_rust_fetch_pull_push_clone_d86aecce5c376d59"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d86aecce5c376d59)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d86aecce5c376d59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d86aecce5c376d59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d86aecce5c376d59)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d86aecce5c376d59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d86aecce5c376d59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d86aecce5c376d59)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d86aecce5c376d59)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d86aecce5c376d59)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d86aecce5c376d59)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d86aecce5c376d59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d86aecce5c376d59)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d86aecce5c376d59)]
    fn rust_d86aecce5c376d59(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d86aecce5c376d59"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d86aecce5c376d59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D86AECCE5C376D59,
        GROUP_NAME,
        "count_rust_fetch_pull_push_clone_d86aecce5c376d59"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d86aecce5c376d59)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d86aecce5c376d59)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d86aecce5c376d59)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d86aecce5c376d59)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d86aecce5c376d59)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d86aecce5c376d59)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d86aecce5c376d59)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d86aecce5c376d59)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d86aecce5c376d59)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d86aecce5c376d59)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d86aecce5c376d59)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d86aecce5c376d59)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d86aecce5c376d59)]
    fn reference_d86aecce5c376d59(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d86aecce5c376d59"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bfd0663f6008814b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BFD0663F6008814B,
        GROUP_NAME,
        "count_rust_i_key_client_secret_bfd0663f6008814b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bfd0663f6008814b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bfd0663f6008814b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bfd0663f6008814b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bfd0663f6008814b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bfd0663f6008814b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bfd0663f6008814b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bfd0663f6008814b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bfd0663f6008814b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bfd0663f6008814b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bfd0663f6008814b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bfd0663f6008814b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bfd0663f6008814b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bfd0663f6008814b)]
    fn rust_bfd0663f6008814b(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bfd0663f6008814b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bfd0663f6008814b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BFD0663F6008814B,
        GROUP_NAME,
        "count_rust_i_key_client_secret_bfd0663f6008814b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bfd0663f6008814b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bfd0663f6008814b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bfd0663f6008814b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bfd0663f6008814b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bfd0663f6008814b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bfd0663f6008814b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bfd0663f6008814b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bfd0663f6008814b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bfd0663f6008814b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bfd0663f6008814b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bfd0663f6008814b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bfd0663f6008814b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bfd0663f6008814b)]
    fn reference_bfd0663f6008814b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bfd0663f6008814b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b81d50d9f705c7c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B81D50D9F705C7C7,
        GROUP_NAME,
        "count_rust_d_d_d_a_b81d50d9f705c7c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b81d50d9f705c7c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b81d50d9f705c7c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b81d50d9f705c7c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b81d50d9f705c7c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b81d50d9f705c7c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b81d50d9f705c7c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b81d50d9f705c7c7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b81d50d9f705c7c7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b81d50d9f705c7c7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b81d50d9f705c7c7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b81d50d9f705c7c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b81d50d9f705c7c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b81d50d9f705c7c7)]
    fn rust_b81d50d9f705c7c7(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b81d50d9f705c7c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b81d50d9f705c7c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B81D50D9F705C7C7,
        GROUP_NAME,
        "count_rust_d_d_d_a_b81d50d9f705c7c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b81d50d9f705c7c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b81d50d9f705c7c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b81d50d9f705c7c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b81d50d9f705c7c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b81d50d9f705c7c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b81d50d9f705c7c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b81d50d9f705c7c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b81d50d9f705c7c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b81d50d9f705c7c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b81d50d9f705c7c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b81d50d9f705c7c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b81d50d9f705c7c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b81d50d9f705c7c7)]
    fn reference_b81d50d9f705c7c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b81d50d9f705c7c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8b99093739f32e88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8B99093739F32E88,
        GROUP_NAME,
        "count_rust_s_d_response_lockroot_8b99093739f32e88"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8b99093739f32e88)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8b99093739f32e88)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8b99093739f32e88)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8b99093739f32e88)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8b99093739f32e88)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8b99093739f32e88)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8b99093739f32e88)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8b99093739f32e88)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8b99093739f32e88)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8b99093739f32e88)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8b99093739f32e88)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8b99093739f32e88)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8b99093739f32e88)]
    fn rust_8b99093739f32e88(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8b99093739f32e88"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8b99093739f32e88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8B99093739F32E88,
        GROUP_NAME,
        "count_rust_s_d_response_lockroot_8b99093739f32e88"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8b99093739f32e88)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8b99093739f32e88)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8b99093739f32e88)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8b99093739f32e88)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8b99093739f32e88)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8b99093739f32e88)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8b99093739f32e88)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8b99093739f32e88)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8b99093739f32e88)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8b99093739f32e88)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8b99093739f32e88)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8b99093739f32e88)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8b99093739f32e88)]
    fn reference_8b99093739f32e88(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8b99093739f32e88"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d84a1d759f5274b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D84A1D759F5274B3,
        GROUP_NAME,
        "count_rust_a_uw_z_license_d84a1d759f5274b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d84a1d759f5274b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d84a1d759f5274b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d84a1d759f5274b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d84a1d759f5274b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d84a1d759f5274b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d84a1d759f5274b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d84a1d759f5274b3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d84a1d759f5274b3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d84a1d759f5274b3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d84a1d759f5274b3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d84a1d759f5274b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d84a1d759f5274b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d84a1d759f5274b3)]
    fn rust_d84a1d759f5274b3(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d84a1d759f5274b3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d84a1d759f5274b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D84A1D759F5274B3,
        GROUP_NAME,
        "count_rust_a_uw_z_license_d84a1d759f5274b3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d84a1d759f5274b3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d84a1d759f5274b3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d84a1d759f5274b3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d84a1d759f5274b3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d84a1d759f5274b3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d84a1d759f5274b3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d84a1d759f5274b3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d84a1d759f5274b3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d84a1d759f5274b3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d84a1d759f5274b3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d84a1d759f5274b3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d84a1d759f5274b3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d84a1d759f5274b3)]
    fn reference_d84a1d759f5274b3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d84a1d759f5274b3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_62353e86dd3bb421(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_62353E86DD3BB421,
        GROUP_NAME,
        "count_rust_s_s_push_fetch_62353e86dd3bb421"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_62353e86dd3bb421)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_62353e86dd3bb421)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_62353e86dd3bb421)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_62353e86dd3bb421)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_62353e86dd3bb421)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_62353e86dd3bb421)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_62353e86dd3bb421)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_62353e86dd3bb421)]
    #[bench::space_run(args = (8usize), setup = setup_rust_62353e86dd3bb421)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_62353e86dd3bb421)]
    #[bench::alternating(args = (10usize), setup = setup_rust_62353e86dd3bb421)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_62353e86dd3bb421)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_62353e86dd3bb421)]
    fn rust_62353e86dd3bb421(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_62353e86dd3bb421"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_62353e86dd3bb421(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_62353E86DD3BB421,
        GROUP_NAME,
        "count_rust_s_s_push_fetch_62353e86dd3bb421"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_62353e86dd3bb421)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_62353e86dd3bb421)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_62353e86dd3bb421)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_62353e86dd3bb421)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_62353e86dd3bb421)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_62353e86dd3bb421)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_62353e86dd3bb421)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_62353e86dd3bb421)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_62353e86dd3bb421)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_62353e86dd3bb421)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_62353e86dd3bb421)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_62353e86dd3bb421)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_62353e86dd3bb421)]
    fn reference_62353e86dd3bb421(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_62353e86dd3bb421"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_466b64c1fdd203bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_466B64C1FDD203BD,
        GROUP_NAME,
        "count_rust_w_foreach_s_s_466b64c1fdd203bd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_466b64c1fdd203bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_466b64c1fdd203bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_466b64c1fdd203bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_466b64c1fdd203bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_466b64c1fdd203bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_466b64c1fdd203bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_466b64c1fdd203bd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_466b64c1fdd203bd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_466b64c1fdd203bd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_466b64c1fdd203bd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_466b64c1fdd203bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_466b64c1fdd203bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_466b64c1fdd203bd)]
    fn rust_466b64c1fdd203bd(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_466b64c1fdd203bd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_466b64c1fdd203bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_466B64C1FDD203BD,
        GROUP_NAME,
        "count_rust_w_foreach_s_s_466b64c1fdd203bd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_466b64c1fdd203bd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_466b64c1fdd203bd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_466b64c1fdd203bd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_466b64c1fdd203bd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_466b64c1fdd203bd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_466b64c1fdd203bd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_466b64c1fdd203bd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_466b64c1fdd203bd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_466b64c1fdd203bd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_466b64c1fdd203bd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_466b64c1fdd203bd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_466b64c1fdd203bd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_466b64c1fdd203bd)]
    fn reference_466b64c1fdd203bd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_466b64c1fdd203bd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_77152856e20e69f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_77152856E20E69F3,
        GROUP_NAME,
        "count_rust_w_append_add_push_77152856e20e69f3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_77152856e20e69f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_77152856e20e69f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_77152856e20e69f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_77152856e20e69f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_77152856e20e69f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_77152856e20e69f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_77152856e20e69f3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_77152856e20e69f3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_77152856e20e69f3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_77152856e20e69f3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_77152856e20e69f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_77152856e20e69f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_77152856e20e69f3)]
    fn rust_77152856e20e69f3(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_77152856e20e69f3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_77152856e20e69f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_77152856E20E69F3,
        GROUP_NAME,
        "count_rust_w_append_add_push_77152856e20e69f3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_77152856e20e69f3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_77152856e20e69f3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_77152856e20e69f3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_77152856e20e69f3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_77152856e20e69f3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_77152856e20e69f3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_77152856e20e69f3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_77152856e20e69f3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_77152856e20e69f3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_77152856e20e69f3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_77152856e20e69f3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_77152856e20e69f3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_77152856e20e69f3)]
    fn reference_77152856e20e69f3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_77152856e20e69f3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_95add066dde89123(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_95ADD066DDE89123,
        GROUP_NAME,
        "count_rust_i_password_passwd_pwd_95add066dde89123"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_95add066dde89123)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_95add066dde89123)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_95add066dde89123)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_95add066dde89123)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_95add066dde89123)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_95add066dde89123)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_95add066dde89123)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_95add066dde89123)]
    #[bench::space_run(args = (8usize), setup = setup_rust_95add066dde89123)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_95add066dde89123)]
    #[bench::alternating(args = (10usize), setup = setup_rust_95add066dde89123)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_95add066dde89123)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_95add066dde89123)]
    fn rust_95add066dde89123(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_95add066dde89123"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_95add066dde89123(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_95ADD066DDE89123,
        GROUP_NAME,
        "count_rust_i_password_passwd_pwd_95add066dde89123"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_95add066dde89123)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_95add066dde89123)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_95add066dde89123)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_95add066dde89123)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_95add066dde89123)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_95add066dde89123)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_95add066dde89123)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_95add066dde89123)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_95add066dde89123)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_95add066dde89123)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_95add066dde89123)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_95add066dde89123)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_95add066dde89123)]
    fn reference_95add066dde89123(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_95add066dde89123"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4c3b2e61d351a44a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4C3B2E61D351A44A,
        GROUP_NAME,
        "count_rust_i_password_secret_token_4c3b2e61d351a44a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4c3b2e61d351a44a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4c3b2e61d351a44a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4c3b2e61d351a44a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4c3b2e61d351a44a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4c3b2e61d351a44a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4c3b2e61d351a44a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4c3b2e61d351a44a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4c3b2e61d351a44a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4c3b2e61d351a44a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4c3b2e61d351a44a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4c3b2e61d351a44a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4c3b2e61d351a44a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4c3b2e61d351a44a)]
    fn rust_4c3b2e61d351a44a(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4c3b2e61d351a44a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4c3b2e61d351a44a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4C3B2E61D351A44A,
        GROUP_NAME,
        "count_rust_i_password_secret_token_4c3b2e61d351a44a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4c3b2e61d351a44a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4c3b2e61d351a44a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4c3b2e61d351a44a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4c3b2e61d351a44a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4c3b2e61d351a44a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4c3b2e61d351a44a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4c3b2e61d351a44a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4c3b2e61d351a44a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4c3b2e61d351a44a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4c3b2e61d351a44a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4c3b2e61d351a44a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4c3b2e61d351a44a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4c3b2e61d351a44a)]
    fn reference_4c3b2e61d351a44a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4c3b2e61d351a44a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a1a0f26de44628b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A1A0F26DE44628B0,
        GROUP_NAME,
        "count_rust_i_a_z_users_a1a0f26de44628b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a1a0f26de44628b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a1a0f26de44628b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a1a0f26de44628b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a1a0f26de44628b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a1a0f26de44628b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a1a0f26de44628b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a1a0f26de44628b0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a1a0f26de44628b0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a1a0f26de44628b0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a1a0f26de44628b0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a1a0f26de44628b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a1a0f26de44628b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a1a0f26de44628b0)]
    fn rust_a1a0f26de44628b0(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a1a0f26de44628b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a1a0f26de44628b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A1A0F26DE44628B0,
        GROUP_NAME,
        "count_rust_i_a_z_users_a1a0f26de44628b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a1a0f26de44628b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a1a0f26de44628b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a1a0f26de44628b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a1a0f26de44628b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a1a0f26de44628b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a1a0f26de44628b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a1a0f26de44628b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a1a0f26de44628b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a1a0f26de44628b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a1a0f26de44628b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a1a0f26de44628b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a1a0f26de44628b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a1a0f26de44628b0)]
    fn reference_a1a0f26de44628b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a1a0f26de44628b0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_123192f4293be808(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_123192F4293BE808, GROUP_NAME, "count_rust_d_123192f4293be808")]
    #[bench::empty(args = (0usize), setup = setup_rust_123192f4293be808)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_123192f4293be808)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_123192f4293be808)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_123192f4293be808)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_123192f4293be808)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_123192f4293be808)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_123192f4293be808)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_123192f4293be808)]
    #[bench::space_run(args = (8usize), setup = setup_rust_123192f4293be808)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_123192f4293be808)]
    #[bench::alternating(args = (10usize), setup = setup_rust_123192f4293be808)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_123192f4293be808)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_123192f4293be808)]
    fn rust_123192f4293be808(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_123192f4293be808"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_123192f4293be808(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_123192F4293BE808,
        GROUP_NAME,
        "count_rust_d_123192f4293be808"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_123192f4293be808)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_123192f4293be808)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_123192f4293be808)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_123192f4293be808)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_123192f4293be808)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_123192f4293be808)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_123192f4293be808)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_123192f4293be808)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_123192f4293be808)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_123192f4293be808)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_123192f4293be808)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_123192f4293be808)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_123192f4293be808)]
    fn reference_123192f4293be808(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_123192f4293be808"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1dad0241bc6bd229(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1DAD0241BC6BD229,
        GROUP_NAME,
        "count_rust_ttl_hlim_d_1dad0241bc6bd229"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1dad0241bc6bd229)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1dad0241bc6bd229)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1dad0241bc6bd229)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1dad0241bc6bd229)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1dad0241bc6bd229)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1dad0241bc6bd229)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1dad0241bc6bd229)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1dad0241bc6bd229)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1dad0241bc6bd229)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1dad0241bc6bd229)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1dad0241bc6bd229)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1dad0241bc6bd229)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1dad0241bc6bd229)]
    fn rust_1dad0241bc6bd229(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1dad0241bc6bd229"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1dad0241bc6bd229(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1DAD0241BC6BD229,
        GROUP_NAME,
        "count_rust_ttl_hlim_d_1dad0241bc6bd229"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1dad0241bc6bd229)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1dad0241bc6bd229)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1dad0241bc6bd229)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1dad0241bc6bd229)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1dad0241bc6bd229)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1dad0241bc6bd229)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1dad0241bc6bd229)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1dad0241bc6bd229)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1dad0241bc6bd229)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1dad0241bc6bd229)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1dad0241bc6bd229)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1dad0241bc6bd229)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1dad0241bc6bd229)]
    fn reference_1dad0241bc6bd229(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1dad0241bc6bd229"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_23f9efdbbb7feef7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_23F9EFDBBB7FEEF7,
        GROUP_NAME,
        "count_rust_username_password_23f9efdbbb7feef7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_23f9efdbbb7feef7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_23f9efdbbb7feef7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_23f9efdbbb7feef7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_23f9efdbbb7feef7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_23f9efdbbb7feef7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_23f9efdbbb7feef7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_23f9efdbbb7feef7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_23f9efdbbb7feef7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_23f9efdbbb7feef7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_23f9efdbbb7feef7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_23f9efdbbb7feef7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_23f9efdbbb7feef7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_23f9efdbbb7feef7)]
    fn rust_23f9efdbbb7feef7(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_23f9efdbbb7feef7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_23f9efdbbb7feef7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_23F9EFDBBB7FEEF7,
        GROUP_NAME,
        "count_rust_username_password_23f9efdbbb7feef7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_23f9efdbbb7feef7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_23f9efdbbb7feef7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_23f9efdbbb7feef7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_23f9efdbbb7feef7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_23f9efdbbb7feef7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_23f9efdbbb7feef7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_23f9efdbbb7feef7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_23f9efdbbb7feef7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_23f9efdbbb7feef7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_23f9efdbbb7feef7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_23f9efdbbb7feef7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_23f9efdbbb7feef7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_23f9efdbbb7feef7)]
    fn reference_23f9efdbbb7feef7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_23f9efdbbb7feef7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fee8e10c9e5afc00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FEE8E10C9E5AFC00,
        GROUP_NAME,
        "count_rust_open_write_read_index_fee8e10c9e5afc00"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fee8e10c9e5afc00)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fee8e10c9e5afc00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fee8e10c9e5afc00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fee8e10c9e5afc00)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fee8e10c9e5afc00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fee8e10c9e5afc00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fee8e10c9e5afc00)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fee8e10c9e5afc00)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fee8e10c9e5afc00)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fee8e10c9e5afc00)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fee8e10c9e5afc00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fee8e10c9e5afc00)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fee8e10c9e5afc00)]
    fn rust_fee8e10c9e5afc00(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fee8e10c9e5afc00"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fee8e10c9e5afc00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FEE8E10C9E5AFC00,
        GROUP_NAME,
        "count_rust_open_write_read_index_fee8e10c9e5afc00"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fee8e10c9e5afc00)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fee8e10c9e5afc00)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fee8e10c9e5afc00)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fee8e10c9e5afc00)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fee8e10c9e5afc00)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fee8e10c9e5afc00)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fee8e10c9e5afc00)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fee8e10c9e5afc00)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fee8e10c9e5afc00)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fee8e10c9e5afc00)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fee8e10c9e5afc00)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fee8e10c9e5afc00)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fee8e10c9e5afc00)]
    fn reference_fee8e10c9e5afc00(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fee8e10c9e5afc00"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_58c9daca1210a490(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_58C9DACA1210A490,
        GROUP_NAME,
        "count_rust_uid_gid_groups_d_58c9daca1210a490"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_58c9daca1210a490)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_58c9daca1210a490)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_58c9daca1210a490)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_58c9daca1210a490)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_58c9daca1210a490)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_58c9daca1210a490)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_58c9daca1210a490)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_58c9daca1210a490)]
    #[bench::space_run(args = (8usize), setup = setup_rust_58c9daca1210a490)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_58c9daca1210a490)]
    #[bench::alternating(args = (10usize), setup = setup_rust_58c9daca1210a490)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_58c9daca1210a490)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_58c9daca1210a490)]
    fn rust_58c9daca1210a490(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_58c9daca1210a490"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_58c9daca1210a490(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_58C9DACA1210A490,
        GROUP_NAME,
        "count_rust_uid_gid_groups_d_58c9daca1210a490"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_58c9daca1210a490)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_58c9daca1210a490)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_58c9daca1210a490)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_58c9daca1210a490)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_58c9daca1210a490)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_58c9daca1210a490)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_58c9daca1210a490)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_58c9daca1210a490)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_58c9daca1210a490)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_58c9daca1210a490)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_58c9daca1210a490)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_58c9daca1210a490)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_58c9daca1210a490)]
    fn reference_58c9daca1210a490(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_58c9daca1210a490"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e6f57c9bfa93daa8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E6F57C9BFA93DAA8,
        GROUP_NAME,
        "count_rust_mysqldump_show_create_n_e6f57c9bfa93daa8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e6f57c9bfa93daa8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e6f57c9bfa93daa8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e6f57c9bfa93daa8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e6f57c9bfa93daa8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e6f57c9bfa93daa8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e6f57c9bfa93daa8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e6f57c9bfa93daa8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e6f57c9bfa93daa8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e6f57c9bfa93daa8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e6f57c9bfa93daa8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e6f57c9bfa93daa8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e6f57c9bfa93daa8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e6f57c9bfa93daa8)]
    fn rust_e6f57c9bfa93daa8(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e6f57c9bfa93daa8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e6f57c9bfa93daa8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E6F57C9BFA93DAA8,
        GROUP_NAME,
        "count_rust_mysqldump_show_create_n_e6f57c9bfa93daa8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e6f57c9bfa93daa8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e6f57c9bfa93daa8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e6f57c9bfa93daa8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e6f57c9bfa93daa8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e6f57c9bfa93daa8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e6f57c9bfa93daa8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e6f57c9bfa93daa8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e6f57c9bfa93daa8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e6f57c9bfa93daa8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e6f57c9bfa93daa8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e6f57c9bfa93daa8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e6f57c9bfa93daa8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e6f57c9bfa93daa8)]
    fn reference_e6f57c9bfa93daa8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e6f57c9bfa93daa8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2b6c5bc828fa1a3a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2B6C5BC828FA1A3A,
        GROUP_NAME,
        "count_rust_node_modules_w_w_2b6c5bc828fa1a3a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2b6c5bc828fa1a3a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2b6c5bc828fa1a3a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2b6c5bc828fa1a3a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2b6c5bc828fa1a3a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2b6c5bc828fa1a3a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2b6c5bc828fa1a3a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2b6c5bc828fa1a3a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2b6c5bc828fa1a3a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2b6c5bc828fa1a3a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2b6c5bc828fa1a3a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2b6c5bc828fa1a3a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2b6c5bc828fa1a3a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2b6c5bc828fa1a3a)]
    fn rust_2b6c5bc828fa1a3a(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2b6c5bc828fa1a3a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2b6c5bc828fa1a3a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2B6C5BC828FA1A3A,
        GROUP_NAME,
        "count_rust_node_modules_w_w_2b6c5bc828fa1a3a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2b6c5bc828fa1a3a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2b6c5bc828fa1a3a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2b6c5bc828fa1a3a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2b6c5bc828fa1a3a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2b6c5bc828fa1a3a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2b6c5bc828fa1a3a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2b6c5bc828fa1a3a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2b6c5bc828fa1a3a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2b6c5bc828fa1a3a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2b6c5bc828fa1a3a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2b6c5bc828fa1a3a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2b6c5bc828fa1a3a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2b6c5bc828fa1a3a)]
    fn reference_2b6c5bc828fa1a3a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2b6c5bc828fa1a3a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5f5af61cf9334b2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5F5AF61CF9334B2F,
        GROUP_NAME,
        "count_rust_si_become_execute_multi_5f5af61cf9334b2f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5f5af61cf9334b2f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5f5af61cf9334b2f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5f5af61cf9334b2f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5f5af61cf9334b2f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5f5af61cf9334b2f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5f5af61cf9334b2f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5f5af61cf9334b2f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5f5af61cf9334b2f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5f5af61cf9334b2f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5f5af61cf9334b2f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5f5af61cf9334b2f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5f5af61cf9334b2f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5f5af61cf9334b2f)]
    fn rust_5f5af61cf9334b2f(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5f5af61cf9334b2f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5f5af61cf9334b2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5F5AF61CF9334B2F,
        GROUP_NAME,
        "count_rust_si_become_execute_multi_5f5af61cf9334b2f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5f5af61cf9334b2f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5f5af61cf9334b2f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5f5af61cf9334b2f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5f5af61cf9334b2f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5f5af61cf9334b2f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5f5af61cf9334b2f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5f5af61cf9334b2f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5f5af61cf9334b2f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5f5af61cf9334b2f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5f5af61cf9334b2f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5f5af61cf9334b2f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5f5af61cf9334b2f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5f5af61cf9334b2f)]
    fn reference_5f5af61cf9334b2f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5f5af61cf9334b2f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_396561aa2ca4454f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_396561AA2CA4454F,
        GROUP_NAME,
        "count_rust_i_exit_code_status_396561aa2ca4454f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_396561aa2ca4454f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_396561aa2ca4454f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_396561aa2ca4454f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_396561aa2ca4454f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_396561aa2ca4454f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_396561aa2ca4454f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_396561aa2ca4454f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_396561aa2ca4454f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_396561aa2ca4454f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_396561aa2ca4454f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_396561aa2ca4454f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_396561aa2ca4454f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_396561aa2ca4454f)]
    fn rust_396561aa2ca4454f(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_396561aa2ca4454f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_396561aa2ca4454f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_396561AA2CA4454F,
        GROUP_NAME,
        "count_rust_i_exit_code_status_396561aa2ca4454f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_396561aa2ca4454f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_396561aa2ca4454f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_396561aa2ca4454f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_396561aa2ca4454f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_396561aa2ca4454f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_396561aa2ca4454f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_396561aa2ca4454f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_396561aa2ca4454f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_396561aa2ca4454f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_396561aa2ca4454f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_396561aa2ca4454f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_396561aa2ca4454f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_396561aa2ca4454f)]
    fn reference_396561aa2ca4454f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_396561aa2ca4454f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_02c2ed5fdc146ef9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_02C2ED5FDC146EF9,
        GROUP_NAME,
        "count_rust_i_must_be_set_02c2ed5fdc146ef9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_02c2ed5fdc146ef9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_02c2ed5fdc146ef9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_02c2ed5fdc146ef9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_02c2ed5fdc146ef9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_02c2ed5fdc146ef9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_02c2ed5fdc146ef9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_02c2ed5fdc146ef9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_02c2ed5fdc146ef9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_02c2ed5fdc146ef9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_02c2ed5fdc146ef9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_02c2ed5fdc146ef9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_02c2ed5fdc146ef9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_02c2ed5fdc146ef9)]
    fn rust_02c2ed5fdc146ef9(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_02c2ed5fdc146ef9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_02c2ed5fdc146ef9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_02C2ED5FDC146EF9,
        GROUP_NAME,
        "count_rust_i_must_be_set_02c2ed5fdc146ef9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_02c2ed5fdc146ef9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_02c2ed5fdc146ef9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_02c2ed5fdc146ef9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_02c2ed5fdc146ef9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_02c2ed5fdc146ef9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_02c2ed5fdc146ef9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_02c2ed5fdc146ef9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_02c2ed5fdc146ef9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_02c2ed5fdc146ef9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_02c2ed5fdc146ef9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_02c2ed5fdc146ef9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_02c2ed5fdc146ef9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_02c2ed5fdc146ef9)]
    fn reference_02c2ed5fdc146ef9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_02c2ed5fdc146ef9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3de74207e45bbd8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3DE74207E45BBD8A,
        GROUP_NAME,
        "count_rust_im_s_where_group_3de74207e45bbd8a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3de74207e45bbd8a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3de74207e45bbd8a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3de74207e45bbd8a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3de74207e45bbd8a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3de74207e45bbd8a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3de74207e45bbd8a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3de74207e45bbd8a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3de74207e45bbd8a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3de74207e45bbd8a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3de74207e45bbd8a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3de74207e45bbd8a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3de74207e45bbd8a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3de74207e45bbd8a)]
    fn rust_3de74207e45bbd8a(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3de74207e45bbd8a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3de74207e45bbd8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3DE74207E45BBD8A,
        GROUP_NAME,
        "count_rust_im_s_where_group_3de74207e45bbd8a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3de74207e45bbd8a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3de74207e45bbd8a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3de74207e45bbd8a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3de74207e45bbd8a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3de74207e45bbd8a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3de74207e45bbd8a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3de74207e45bbd8a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3de74207e45bbd8a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3de74207e45bbd8a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3de74207e45bbd8a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3de74207e45bbd8a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3de74207e45bbd8a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3de74207e45bbd8a)]
    fn reference_3de74207e45bbd8a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3de74207e45bbd8a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b369c225a432204b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B369C225A432204B,
        GROUP_NAME,
        "count_rust_im_s_full_s_b369c225a432204b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b369c225a432204b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b369c225a432204b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b369c225a432204b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b369c225a432204b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b369c225a432204b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b369c225a432204b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b369c225a432204b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b369c225a432204b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b369c225a432204b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b369c225a432204b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b369c225a432204b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b369c225a432204b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b369c225a432204b)]
    fn rust_b369c225a432204b(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b369c225a432204b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b369c225a432204b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B369C225A432204B,
        GROUP_NAME,
        "count_rust_im_s_full_s_b369c225a432204b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b369c225a432204b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b369c225a432204b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b369c225a432204b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b369c225a432204b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b369c225a432204b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b369c225a432204b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b369c225a432204b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b369c225a432204b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b369c225a432204b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b369c225a432204b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b369c225a432204b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b369c225a432204b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b369c225a432204b)]
    fn reference_b369c225a432204b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b369c225a432204b"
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
                criterion::BenchmarkId::new(RUST_C1EC70E12BCB845B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c1ec70e12bcb845b(regime);
                    bencher.iter(|| rust_c1ec70e12bcb845b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C1EC70E12BCB845B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c1ec70e12bcb845b(regime);
                    bencher.iter(|| reference_c1ec70e12bcb845b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9FFD7124A5450DA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9ffd7124a5450da5(regime);
                    bencher.iter(|| rust_9ffd7124a5450da5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9FFD7124A5450DA5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9ffd7124a5450da5(regime);
                    bencher.iter(|| reference_9ffd7124a5450da5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7056BA48CF174518.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7056ba48cf174518(regime);
                    bencher.iter(|| rust_7056ba48cf174518(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7056BA48CF174518.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7056ba48cf174518(regime);
                    bencher.iter(|| reference_7056ba48cf174518(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BAE33F2877B4E2F1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bae33f2877b4e2f1(regime);
                    bencher.iter(|| rust_bae33f2877b4e2f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BAE33F2877B4E2F1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bae33f2877b4e2f1(regime);
                    bencher.iter(|| reference_bae33f2877b4e2f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_801AC2C08CBCC15A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_801ac2c08cbcc15a(regime);
                    bencher.iter(|| rust_801ac2c08cbcc15a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_801AC2C08CBCC15A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_801ac2c08cbcc15a(regime);
                    bencher.iter(|| reference_801ac2c08cbcc15a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_42523A0A1544D670.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_42523a0a1544d670(regime);
                    bencher.iter(|| rust_42523a0a1544d670(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_42523A0A1544D670.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_42523a0a1544d670(regime);
                    bencher.iter(|| reference_42523a0a1544d670(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_36F82B26127026E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_36f82b26127026e4(regime);
                    bencher.iter(|| rust_36f82b26127026e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_36F82B26127026E4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_36f82b26127026e4(regime);
                    bencher.iter(|| reference_36f82b26127026e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8B268B56B4F386C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8b268b56b4f386c8(regime);
                    bencher.iter(|| rust_8b268b56b4f386c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8B268B56B4F386C8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8b268b56b4f386c8(regime);
                    bencher.iter(|| reference_8b268b56b4f386c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F8900E81A9F71249.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f8900e81a9f71249(regime);
                    bencher.iter(|| rust_f8900e81a9f71249(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F8900E81A9F71249.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f8900e81a9f71249(regime);
                    bencher.iter(|| reference_f8900e81a9f71249(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D86AECCE5C376D59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d86aecce5c376d59(regime);
                    bencher.iter(|| rust_d86aecce5c376d59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D86AECCE5C376D59.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d86aecce5c376d59(regime);
                    bencher.iter(|| reference_d86aecce5c376d59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BFD0663F6008814B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bfd0663f6008814b(regime);
                    bencher.iter(|| rust_bfd0663f6008814b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BFD0663F6008814B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bfd0663f6008814b(regime);
                    bencher.iter(|| reference_bfd0663f6008814b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B81D50D9F705C7C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b81d50d9f705c7c7(regime);
                    bencher.iter(|| rust_b81d50d9f705c7c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B81D50D9F705C7C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b81d50d9f705c7c7(regime);
                    bencher.iter(|| reference_b81d50d9f705c7c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8B99093739F32E88.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8b99093739f32e88(regime);
                    bencher.iter(|| rust_8b99093739f32e88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8B99093739F32E88.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8b99093739f32e88(regime);
                    bencher.iter(|| reference_8b99093739f32e88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D84A1D759F5274B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d84a1d759f5274b3(regime);
                    bencher.iter(|| rust_d84a1d759f5274b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D84A1D759F5274B3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d84a1d759f5274b3(regime);
                    bencher.iter(|| reference_d84a1d759f5274b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_62353E86DD3BB421.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_62353e86dd3bb421(regime);
                    bencher.iter(|| rust_62353e86dd3bb421(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_62353E86DD3BB421.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_62353e86dd3bb421(regime);
                    bencher.iter(|| reference_62353e86dd3bb421(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_466B64C1FDD203BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_466b64c1fdd203bd(regime);
                    bencher.iter(|| rust_466b64c1fdd203bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_466B64C1FDD203BD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_466b64c1fdd203bd(regime);
                    bencher.iter(|| reference_466b64c1fdd203bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_77152856E20E69F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_77152856e20e69f3(regime);
                    bencher.iter(|| rust_77152856e20e69f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_77152856E20E69F3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_77152856e20e69f3(regime);
                    bencher.iter(|| reference_77152856e20e69f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_95ADD066DDE89123.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_95add066dde89123(regime);
                    bencher.iter(|| rust_95add066dde89123(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_95ADD066DDE89123.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_95add066dde89123(regime);
                    bencher.iter(|| reference_95add066dde89123(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4C3B2E61D351A44A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4c3b2e61d351a44a(regime);
                    bencher.iter(|| rust_4c3b2e61d351a44a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4C3B2E61D351A44A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4c3b2e61d351a44a(regime);
                    bencher.iter(|| reference_4c3b2e61d351a44a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A1A0F26DE44628B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a1a0f26de44628b0(regime);
                    bencher.iter(|| rust_a1a0f26de44628b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A1A0F26DE44628B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a1a0f26de44628b0(regime);
                    bencher.iter(|| reference_a1a0f26de44628b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_123192F4293BE808.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_123192f4293be808(regime);
                    bencher.iter(|| rust_123192f4293be808(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_123192F4293BE808.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_123192f4293be808(regime);
                    bencher.iter(|| reference_123192f4293be808(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1DAD0241BC6BD229.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1dad0241bc6bd229(regime);
                    bencher.iter(|| rust_1dad0241bc6bd229(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1DAD0241BC6BD229.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1dad0241bc6bd229(regime);
                    bencher.iter(|| reference_1dad0241bc6bd229(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_23F9EFDBBB7FEEF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_23f9efdbbb7feef7(regime);
                    bencher.iter(|| rust_23f9efdbbb7feef7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_23F9EFDBBB7FEEF7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_23f9efdbbb7feef7(regime);
                    bencher.iter(|| reference_23f9efdbbb7feef7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FEE8E10C9E5AFC00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fee8e10c9e5afc00(regime);
                    bencher.iter(|| rust_fee8e10c9e5afc00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FEE8E10C9E5AFC00.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fee8e10c9e5afc00(regime);
                    bencher.iter(|| reference_fee8e10c9e5afc00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_58C9DACA1210A490.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_58c9daca1210a490(regime);
                    bencher.iter(|| rust_58c9daca1210a490(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_58C9DACA1210A490.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_58c9daca1210a490(regime);
                    bencher.iter(|| reference_58c9daca1210a490(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E6F57C9BFA93DAA8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e6f57c9bfa93daa8(regime);
                    bencher.iter(|| rust_e6f57c9bfa93daa8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E6F57C9BFA93DAA8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e6f57c9bfa93daa8(regime);
                    bencher.iter(|| reference_e6f57c9bfa93daa8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2B6C5BC828FA1A3A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2b6c5bc828fa1a3a(regime);
                    bencher.iter(|| rust_2b6c5bc828fa1a3a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2B6C5BC828FA1A3A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2b6c5bc828fa1a3a(regime);
                    bencher.iter(|| reference_2b6c5bc828fa1a3a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5F5AF61CF9334B2F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5f5af61cf9334b2f(regime);
                    bencher.iter(|| rust_5f5af61cf9334b2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5F5AF61CF9334B2F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5f5af61cf9334b2f(regime);
                    bencher.iter(|| reference_5f5af61cf9334b2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_396561AA2CA4454F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_396561aa2ca4454f(regime);
                    bencher.iter(|| rust_396561aa2ca4454f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_396561AA2CA4454F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_396561aa2ca4454f(regime);
                    bencher.iter(|| reference_396561aa2ca4454f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_02C2ED5FDC146EF9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_02c2ed5fdc146ef9(regime);
                    bencher.iter(|| rust_02c2ed5fdc146ef9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_02C2ED5FDC146EF9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_02c2ed5fdc146ef9(regime);
                    bencher.iter(|| reference_02c2ed5fdc146ef9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3DE74207E45BBD8A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3de74207e45bbd8a(regime);
                    bencher.iter(|| rust_3de74207e45bbd8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3DE74207E45BBD8A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3de74207e45bbd8a(regime);
                    bencher.iter(|| reference_3de74207e45bbd8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B369C225A432204B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b369c225a432204b(regime);
                    bencher.iter(|| rust_b369c225a432204b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B369C225A432204B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b369c225a432204b(regime);
                    bencher.iter(|| reference_b369c225a432204b(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_C1EC70E12BCB845B , REFERENCE_C1EC70E12BCB845B , RUST_9FFD7124A5450DA5 , REFERENCE_9FFD7124A5450DA5 , RUST_7056BA48CF174518 , REFERENCE_7056BA48CF174518 , RUST_BAE33F2877B4E2F1 , REFERENCE_BAE33F2877B4E2F1 , RUST_801AC2C08CBCC15A , REFERENCE_801AC2C08CBCC15A , RUST_42523A0A1544D670 , REFERENCE_42523A0A1544D670 , RUST_36F82B26127026E4 , REFERENCE_36F82B26127026E4 , RUST_8B268B56B4F386C8 , REFERENCE_8B268B56B4F386C8 , RUST_F8900E81A9F71249 , REFERENCE_F8900E81A9F71249 , RUST_D86AECCE5C376D59 , REFERENCE_D86AECCE5C376D59 , RUST_BFD0663F6008814B , REFERENCE_BFD0663F6008814B , RUST_B81D50D9F705C7C7 , REFERENCE_B81D50D9F705C7C7 , RUST_8B99093739F32E88 , REFERENCE_8B99093739F32E88 , RUST_D84A1D759F5274B3 , REFERENCE_D84A1D759F5274B3 , RUST_62353E86DD3BB421 , REFERENCE_62353E86DD3BB421 , RUST_466B64C1FDD203BD , REFERENCE_466B64C1FDD203BD , RUST_77152856E20E69F3 , REFERENCE_77152856E20E69F3 , RUST_95ADD066DDE89123 , REFERENCE_95ADD066DDE89123 , RUST_4C3B2E61D351A44A , REFERENCE_4C3B2E61D351A44A , RUST_A1A0F26DE44628B0 , REFERENCE_A1A0F26DE44628B0 , RUST_123192F4293BE808 , REFERENCE_123192F4293BE808 , RUST_1DAD0241BC6BD229 , REFERENCE_1DAD0241BC6BD229 , RUST_23F9EFDBBB7FEEF7 , REFERENCE_23F9EFDBBB7FEEF7 , RUST_FEE8E10C9E5AFC00 , REFERENCE_FEE8E10C9E5AFC00 , RUST_58C9DACA1210A490 , REFERENCE_58C9DACA1210A490 , RUST_E6F57C9BFA93DAA8 , REFERENCE_E6F57C9BFA93DAA8 , RUST_2B6C5BC828FA1A3A , REFERENCE_2B6C5BC828FA1A3A , RUST_5F5AF61CF9334B2F , REFERENCE_5F5AF61CF9334B2F , RUST_396561AA2CA4454F , REFERENCE_396561AA2CA4454F , RUST_02C2ED5FDC146EF9 , REFERENCE_02C2ED5FDC146EF9 , RUST_3DE74207E45BBD8A , REFERENCE_3DE74207E45BBD8A , RUST_B369C225A432204B , REFERENCE_B369C225A432204B] , } , } ,);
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
