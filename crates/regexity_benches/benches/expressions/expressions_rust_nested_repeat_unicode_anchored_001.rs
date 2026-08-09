//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_nested_repeat_unicode_anchored_001";
regexity::regex!(
    Native0,
    "(?s)^\\s*@(callback|template|typeparam|typeParam|event|fires|emits|listens)\\s+([a-zA-Z_$]\\S*)(?:\\s+(?:-\\s+)?(.+))?",
    dialect = Rust
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "(?s)^\\s*@(?:param|arg(?:ument)?)(?:\\s+\\{(?P<type>[^}]+)\\})?\\s+(?:(?:\\[(?P<nameWithDefault>[a-zA-Z_$]\\S*?)(?:\\s*=\\s*(?P<default>[^]]+))?\\])|(?P<name>[a-zA-Z_$]\\S*))(?:\\s+(?:-\\s+)?(?P<doc>.+))?",
    dialect = Rust
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native2, "^(([^=,]+)=)?(?P<val>[^=,]+)", dialect = Rust);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "(?i)^(/\\* ApplicationName=.*)?SHOW WARNINGS",
    dialect = Rust
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "^(pub\\s+)?(async\\s+)?(fn|def|function|func|class|struct|enum|trait|interface|type)\\s+\\w+",
    dialect = Rust
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "^(?P<Pred>@!?U?P\\w+\\s+)?\\s*(?P<Op>[\\w.\\?]+)(?P<Operands>.*)$",
    dialect = Rust
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "(?i)^#?[a-f\\d]{6}([a-f\\d]{2})?$", dialect = Rust);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native7, "^/?([\\w\\.-]+/)*(bash|zsh|fish)$", dialect = Rust);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "(?x)\n        ^\n        (?:https://|[^@]+@)? # Support both HTTPS and SSH URLs\n        github\\.com\n        [:/]              # This separator differs between SSH and HTTPS URLs\n        ([^/]+)           # Capture the user/org name\n        /\n        (.+?)             # Capture the repo name (lazy to avoid consuming '.git' if present)\n        (?:\\.git)?        # Non-capturing group to consume '.git' if present\n        $\n        ",
    dialect = Rust
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "(?x)\n        ^\n        (?:https://|git@)? # Support both HTTPS and SSH URLs, SSH URLs optionally omitting the git@\n        gitlab\\.com\n        [:/]              # This separator differs between SSH and HTTPS URLs\n        ([^/]+)           # Capture the user/org name\n        (/.*)?            # Capture group(s), if any\n        /\n        (.+?)             # Capture the repo name (lazy to avoid consuming '.git' if present)\n        (?:\\.git)?        # Non-capturing group to consume '.git' if present\n        $\n        ",
    dialect = Rust
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "^[○●◐λ✓]\\s+([\\w/\\-\\.]+)\\s+(\\d+(?:\\.\\d+)?)\\s*(kB|B)\\s+(\\d+(?:\\.\\d+)?)\\s*(kB|B)",
    dialect = Rust
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "^git::(?P<url>ssh://((?P<user>[^@]+)@)?(?P<host>[^/]+)/(?P<repo>.+)\\.git)//(?P<path>[^?]+)(\\?ref=(?P<ref>[^?&]+)(&.*)?)?$",
    dialect = Rust
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "^git::(?P<url>https?://(?P<host>[^/]+)/(?P<org>[^/]+)/(?P<project>[^/]+)/_git/(?P<repo>[^/]+))//(?P<path>[^?]+)(\\?ref=(?P<ref>[^?&]+)(&.*)?)?$",
    dialect = Rust
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "^git::(?P<url>https?://(?P<host>[^/]+)/(?P<repo>.+)\\.git)//(?P<path>[^?]+)(\\?ref=(?P<ref>[^?&]+)(&.*)?)?$",
    dialect = Rust
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "(?s)^duration: ([\\d.]+) ms(?:  (statement|execute [^:]*|bind [^:]*|parse [^:]*|plan): ?(.*))?$",
    dialect = Rust
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "^git::(?P<url>(ssh://((?P<user>[^@]+)@)?(?P<host>[^/]+)/(?P<org>[^/]+)/(?P<project>[^/]+)/_git/(?P<repo>[^/]+))|git@ssh.dev.azure.com:v3/(?P<cloud_org>[^/]+)/(?P<cloud_project>[^/]+)/(?P<cloud_repo>[^/]+))//(?P<path>[^?]+)(\\?ref=(?P<ref>[^?&]+)(&.*)?)?$",
    dialect = Rust
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, "^flox\\s+(-\\S+\\s+)*activate\\b", dialect = Rust);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Native17,
    "^L\\d+(?:C\\d+)?(?:-L\\d+(?:C\\d+)?)?$",
    dialect = Rust
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Native18,
    "(?u)^/([^\\\\\\[]|\\\\.|\\[([^\\\\\\]]|\\\\.)+\\])*/[dgimsuvy]*$",
    dialect = Rust
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Native19, "^@@.*\\+(\\d+)(,(\\d+))?", dialect = Rust);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Native20,
    "^/Users/x/\\.claude(\\.[^/]*|/.*)?$",
    dialect = Rust
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Native21,
    "(?i)^(?:(?:\\d{1,3}\\.){3}\\d{1,3}|\\[[0-9a-f:]+\\]|[a-z0-9.-]+)(?::\\d+)?$",
    dialect = Rust
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Native22,
    "^(?:0|[1-9]\\d*)-(?:0(?:\\.\\d+)?|1(?:\\.0+)?|[1-9](?:\\d*(?:\\.\\d+)?)?|\\.\\d+)$",
    dialect = Rust
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "(?m)^( {0,3}#{1,6} .*?)\\{#([^\\s{}#](?:[^{}\\n]*[^#{}\\n])?)}([^\\n]*)$",
    dialect = Rust
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Native24, "(?m)^.+?v((?:\\d+?\\.?)+).*$", dialect = Rust);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Native25,
    "(?m)^(.*/)*\\s*version\\s*:=\\s*.(?P<version>[\\d\\.]+)",
    dialect = Rust
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Native26,
    "(?m)^\\s*(?:(?:public|private|protected|static)\\s+)*\\w[\\w<>\\[\\],]*\\s+(\\w+)\\s*\\(",
    dialect = Rust
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Native27,
    "(?im)^\\s*(?:RuntimeError:\\s*)?No LLM provider configured[^\\r\\n]*",
    dialect = Rust
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Native28,
    "(?m)^\\s*(?:export\\s+)?(?:abstract\\s+)?class\\s+(\\w+)",
    dialect = Rust
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Native29,
    "(?m)^\\s*(?:export\\s+)?(?:async\\s+)?function\\s+(\\w+)\\s*[\\(<]",
    dialect = Rust
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Native30,
    "(?m)^\\s*(?:pub\\s+)?(?:async\\s+)?fn\\s+(\\w+)\\s*[\\(<]",
    dialect = Rust
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Native31,
    "(?m)^\\s*(?:pub\\s+)?mod\\s+(\\w+)",
    dialect = Rust
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 1735usize,
        id: "f7f350a152a2891c",
        pattern: "(?s)^\\s*@(callback|template|typeparam|typeParam|event|fires|emits|listens)\\s+([a-zA-Z_$]\\S*)(?:\\s+(?:-\\s+)?(.+))?",
        engine: "Rust regex",
        url: "https://github.com/denoland/deno_doc/blob/3f60f02414ba3e4087fd4d36e110c6fa1ee5bf41/src/js_doc.rs#L24",
        dialect: "rust",
        native: Some(native_count_0),
        rust: Some(native_count_0),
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
        index: 1733usize,
        id: "518ca72864c0e51a",
        pattern: "(?s)^\\s*@(?:param|arg(?:ument)?)(?:\\s+\\{(?P<type>[^}]+)\\})?\\s+(?:(?:\\[(?P<nameWithDefault>[a-zA-Z_$]\\S*?)(?:\\s*=\\s*(?P<default>[^]]+))?\\])|(?P<name>[a-zA-Z_$]\\S*))(?:\\s+(?:-\\s+)?(?P<doc>.+))?",
        engine: "Rust regex",
        url: "https://github.com/denoland/deno_doc/blob/3f60f02414ba3e4087fd4d36e110c6fa1ee5bf41/src/js_doc.rs#L31",
        dialect: "rust",
        native: Some(native_count_1),
        rust: Some(native_count_1),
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
        index: 14300usize,
        id: "966faa273d62230c",
        pattern: "^(([^=,]+)=)?(?P<val>[^=,]+)",
        engine: "Rust regex",
        url: "https://github.com/kanidm/kanidm/blob/6666b8f692d3c176d8854d44e8af7236409aa65d/server/lib/src/value.rs#L82",
        dialect: "rust",
        native: Some(native_count_2),
        rust: Some(native_count_2),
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
        index: 1513usize,
        id: "97c4423873e878b1",
        pattern: "(?i)^(/\\* ApplicationName=.*)?SHOW WARNINGS",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/servers/src/mysql/federated.rs#L42",
        dialect: "rust",
        native: Some(native_count_3),
        rust: Some(native_count_3),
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
        index: 14255usize,
        id: "9423e393214bc611",
        pattern: "^(pub\\s+)?(async\\s+)?(fn|def|function|func|class|struct|enum|trait|interface|type)\\s+\\w+",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/core/filter.rs#L235",
        dialect: "rust",
        native: Some(native_count_4),
        rust: Some(native_count_4),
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
        index: 14743usize,
        id: "ebb5b07801233244",
        pattern: "^(?P<Pred>@!?U?P\\w+\\s+)?\\s*(?P<Op>[\\w.\\?]+)(?P<Operands>.*)$",
        engine: "Rust regex",
        url: "https://github.com/kacper-daftcode/cubit/blob/1eb8dc68d977c323fb6a24a60b8b76cc0813bc59/src/parser.rs#L18",
        dialect: "rust",
        native: Some(native_count_5),
        rust: Some(native_count_5),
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
        index: 1504usize,
        id: "34929e0faff54ff2",
        pattern: "(?i)^#?[a-f\\d]{6}([a-f\\d]{2})?$",
        engine: "Rust regex",
        url: "https://github.com/raphamorim/rio/blob/9f03e682abac2bd17504bed0973dd1801310d3c4/rio-vt/src/config/colors/mod.rs#L522",
        dialect: "rust",
        native: Some(native_count_6),
        rust: Some(native_count_6),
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
        index: 14198usize,
        id: "956d5f9d3964a548",
        pattern: "^/?([\\w\\.-]+/)*(bash|zsh|fish)$",
        engine: "Rust regex",
        url: "https://github.com/warpdotdev/warp/blob/066ec71b736fc3755e29f58f733deadbdac3d1af/app/src/terminal/warpify/settings.rs#L249",
        dialect: "rust",
        native: Some(native_count_7),
        rust: Some(native_count_7),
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
        index: 14270usize,
        id: "c4fb46e691c45495",
        pattern: "(?x)\n        ^\n        (?:https://|[^@]+@)? # Support both HTTPS and SSH URLs\n        github\\.com\n        [:/]              # This separator differs between SSH and HTTPS URLs\n        ([^/]+)           # Capture the user/org name\n        /\n        (.+?)             # Capture the repo name (lazy to avoid consuming '.git' if present)\n        (?:\\.git)?        # Non-capturing group to consume '.git' if present\n        $\n        ",
        engine: "Rust regex",
        url: "https://github.com/dandavison/delta/blob/95a0e224f55ccfdf3a7d1278fdea98a3edb9fbf4/src/git_config/remote.rs#L44",
        dialect: "rust",
        native: Some(native_count_8),
        rust: Some(native_count_8),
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
        index: 14271usize,
        id: "f611b88008546d8d",
        pattern: "(?x)\n        ^\n        (?:https://|git@)? # Support both HTTPS and SSH URLs, SSH URLs optionally omitting the git@\n        gitlab\\.com\n        [:/]              # This separator differs between SSH and HTTPS URLs\n        ([^/]+)           # Capture the user/org name\n        (/.*)?            # Capture group(s), if any\n        /\n        (.+?)             # Capture the repo name (lazy to avoid consuming '.git' if present)\n        (?:\\.git)?        # Non-capturing group to consume '.git' if present\n        $\n        ",
        engine: "Rust regex",
        url: "https://github.com/dandavison/delta/blob/95a0e224f55ccfdf3a7d1278fdea98a3edb9fbf4/src/git_config/remote.rs#L58",
        dialect: "rust",
        native: Some(native_count_9),
        rust: Some(native_count_9),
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
        index: 14150usize,
        id: "2a87e800d8368195",
        pattern: "^[○●◐λ✓]\\s+([\\w/\\-\\.]+)\\s+(\\d+(?:\\.\\d+)?)\\s*(kB|B)\\s+(\\d+(?:\\.\\d+)?)\\s*(kB|B)",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/js/next_cmd.rs#L46",
        dialect: "rust",
        native: Some(native_count_10),
        rust: Some(native_count_10),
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
        index: 12541usize,
        id: "719141772dc843a5",
        pattern: "^git::(?P<url>ssh://((?P<user>[^@]+)@)?(?P<host>[^/]+)/(?P<repo>.+)\\.git)//(?P<path>[^?]+)(\\?ref=(?P<ref>[^?&]+)(&.*)?)?$",
        engine: "Rust regex",
        url: "https://github.com/jdx/mise/blob/1b78447a2850cd245dcf1636ebd699fc09cdc989/src/remote_source.rs#L5",
        dialect: "rust",
        native: Some(native_count_11),
        rust: Some(native_count_11),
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
        index: 12539usize,
        id: "91317359a57db21b",
        pattern: "^git::(?P<url>https?://(?P<host>[^/]+)/(?P<org>[^/]+)/(?P<project>[^/]+)/_git/(?P<repo>[^/]+))//(?P<path>[^?]+)(\\?ref=(?P<ref>[^?&]+)(&.*)?)?$",
        engine: "Rust regex",
        url: "https://github.com/jdx/mise/blob/1b78447a2850cd245dcf1636ebd699fc09cdc989/src/remote_source.rs#L17",
        dialect: "rust",
        native: Some(native_count_12),
        rust: Some(native_count_12),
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
        index: 12540usize,
        id: "7a6a470d0cc376f3",
        pattern: "^git::(?P<url>https?://(?P<host>[^/]+)/(?P<repo>.+)\\.git)//(?P<path>[^?]+)(\\?ref=(?P<ref>[^?&]+)(&.*)?)?$",
        engine: "Rust regex",
        url: "https://github.com/jdx/mise/blob/1b78447a2850cd245dcf1636ebd699fc09cdc989/src/remote_source.rs#L13",
        dialect: "rust",
        native: Some(native_count_13),
        rust: Some(native_count_13),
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
        index: 14227usize,
        id: "926049286c8a0f61",
        pattern: "(?s)^duration: ([\\d.]+) ms(?:  (statement|execute [^:]*|bind [^:]*|parse [^:]*|plan): ?(.*))?$",
        engine: "Rust regex",
        url: "https://github.com/PostHog/posthog/blob/bb9b07e671770c3fca26b2f1cc52a7a9000be94d/rust/pgcollector/src/logs/parse.rs#L249",
        dialect: "rust",
        native: Some(native_count_14),
        rust: Some(native_count_14),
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
        index: 12538usize,
        id: "2328bcc640709ef8",
        pattern: "^git::(?P<url>(ssh://((?P<user>[^@]+)@)?(?P<host>[^/]+)/(?P<org>[^/]+)/(?P<project>[^/]+)/_git/(?P<repo>[^/]+))|git@ssh.dev.azure.com:v3/(?P<cloud_org>[^/]+)/(?P<cloud_project>[^/]+)/(?P<cloud_repo>[^/]+))//(?P<path>[^?]+)(\\?ref=(?P<ref>[^?&]+)(&.*)?)?$",
        engine: "Rust regex",
        url: "https://github.com/jdx/mise/blob/1b78447a2850cd245dcf1636ebd699fc09cdc989/src/remote_source.rs#L9",
        dialect: "rust",
        native: Some(native_count_15),
        rust: Some(native_count_15),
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
        index: 14202usize,
        id: "006252dd82ba11fd",
        pattern: "^flox\\s+(-\\S+\\s+)*activate\\b",
        engine: "Rust regex",
        url: "https://github.com/warpdotdev/warp/blob/066ec71b736fc3755e29f58f733deadbdac3d1af/app/src/terminal/warpify/settings.rs#L270",
        dialect: "rust",
        native: Some(native_count_16),
        rust: Some(native_count_16),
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
        index: 14467usize,
        id: "fe4750e4dbb99f2f",
        pattern: "^L\\d+(?:C\\d+)?(?:-L\\d+(?:C\\d+)?)?$",
        engine: "Rust regex",
        url: "https://github.com/openinterpreter/openinterpreter/blob/5b07159c477920c159d8892d112b480e7307f257/codex-rs/tui/src/markdown_render.rs#L379",
        dialect: "rust",
        native: Some(native_count_17),
        rust: Some(native_count_17),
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
        index: 1755usize,
        id: "9305c484474df45b",
        pattern: "(?u)^/([^\\\\\\[]|\\\\.|\\[([^\\\\\\]]|\\\\.)+\\])*/[dgimsuvy]*$",
        engine: "Rust regex",
        url: "https://github.com/denoland/deno_lint/blob/2dd8ec6b3796d4ae3a455456fa63b22f123e5cab/src/rules/no_empty_character_class.rs#L56",
        dialect: "rust",
        native: Some(native_count_18),
        rust: Some(native_count_18),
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
        index: 10649usize,
        id: "7adf587cba8bc900",
        pattern: "^@@.*\\+(\\d+)(,(\\d+))?",
        engine: "Rust regex",
        url: "https://github.com/rust-lang/rustfmt/blob/138684c5526224e58f8850d7995b2214ec3440e0/src/format-diff/main.rs#L133",
        dialect: "rust",
        native: Some(native_count_19),
        rust: Some(native_count_19),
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
        index: 14732usize,
        id: "76d5f0f4d90c6e48",
        pattern: "^/Users/x/\\.claude(\\.[^/]*|/.*)?$",
        engine: "Rust regex",
        url: "https://github.com/simion/termic/blob/dca11574504e37fe917c28cbcdba28490b36f043/src-tauri/src/sandbox.rs#L2157",
        dialect: "rust",
        native: Some(native_count_20),
        rust: Some(native_count_20),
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
        index: 14344usize,
        id: "64fee52b1259d2f0",
        pattern: "(?i)^(?:(?:\\d{1,3}\\.){3}\\d{1,3}|\\[[0-9a-f:]+\\]|[a-z0-9.-]+)(?::\\d+)?$",
        engine: "Rust regex",
        url: "https://github.com/sxhxliang/mcp-access-point/blob/75cea43defc26e8e5d83d8a06bfb6348e4dffdbb/src/config/upstream.rs#L156",
        dialect: "rust",
        native: Some(native_count_21),
        rust: Some(native_count_21),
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
        index: 14627usize,
        id: "80e666bb3198a9af",
        pattern: "^(?:0|[1-9]\\d*)-(?:0(?:\\.\\d+)?|1(?:\\.0+)?|[1-9](?:\\d*(?:\\.\\d+)?)?|\\.\\d+)$",
        engine: "Rust regex",
        url: "https://github.com/verichains/sui-revela/blob/a4b8b2145678e0105a3c5cf85fd8f44126edb2d5/crates/sui-benchmark/src/workloads/adversarial.rs#L140",
        dialect: "rust",
        native: Some(native_count_22),
        rust: Some(native_count_22),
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
        index: 1663usize,
        id: "b0ca35172a68d2aa",
        pattern: "(?m)^( {0,3}#{1,6} .*?)\\{#([^\\s{}#](?:[^{}\\n]*[^#{}\\n])?)}([^\\n]*)$",
        engine: "Rust regex",
        url: "https://github.com/getzola/zola/blob/5835ee8ea605ae7bc6a8dba28f032233a6c00b43/components/site/src/md_render.rs#L25",
        dialect: "rust",
        native: Some(native_count_23),
        rust: Some(native_count_23),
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
        index: 1671usize,
        id: "125f0b11dc070775",
        pattern: "(?m)^.+?v((?:\\d+?\\.?)+).*$",
        engine: "Rust regex",
        url: "https://github.com/trunk-rs/trunk/blob/5f9718b482454ed398ea0778c228e7829c844705/src/tools.rs#L218",
        dialect: "rust",
        native: Some(native_count_24),
        rust: Some(native_count_24),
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
        index: 1665usize,
        id: "7945ac6e5399af4f",
        pattern: "(?m)^(.*/)*\\s*version\\s*:=\\s*.(?P<version>[\\d\\.]+)",
        engine: "Rust regex",
        url: "https://github.com/starship/starship/blob/0b48f454da65c147b360c3d7357d16412d00df4c/src/modules/package.rs#L293",
        dialect: "rust",
        native: Some(native_count_25),
        rust: Some(native_count_25),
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
        index: 14542usize,
        id: "6c6cf9168b4bf6df",
        pattern: "(?m)^\\s*(?:(?:public|private|protected|static)\\s+)*\\w[\\w<>\\[\\],]*\\s+(\\w+)\\s*\\(",
        engine: "Rust regex",
        url: "https://github.com/nikolay-e/diffctx/blob/d9af5925a3a57b2c2104b1ab3ac61e38e2669a0d/crates/diffctx-native/src/render.rs#L186",
        dialect: "rust",
        native: Some(native_count_26),
        rust: Some(native_count_26),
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
        index: 14874usize,
        id: "009a699c4ffa185f",
        pattern: "(?im)^\\s*(?:RuntimeError:\\s*)?No LLM provider configured[^\\r\\n]*",
        engine: "Rust regex",
        url: "https://github.com/alexj11324/Cordy/blob/9759f6284d713a1e68b83e6f71571376a4b8cd93/server-rs/crates/patchbay-agent/src/qoder.rs#L156",
        dialect: "rust",
        native: Some(native_count_27),
        rust: Some(native_count_27),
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
        index: 14544usize,
        id: "4af0125c5dbd26c0",
        pattern: "(?m)^\\s*(?:export\\s+)?(?:abstract\\s+)?class\\s+(\\w+)",
        engine: "Rust regex",
        url: "https://github.com/nikolay-e/diffctx/blob/d9af5925a3a57b2c2104b1ab3ac61e38e2669a0d/crates/diffctx-native/src/render.rs#L190",
        dialect: "rust",
        native: Some(native_count_28),
        rust: Some(native_count_28),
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
        index: 14538usize,
        id: "dca1762fbac182c3",
        pattern: "(?m)^\\s*(?:export\\s+)?(?:async\\s+)?function\\s+(\\w+)\\s*[\\(<]",
        engine: "Rust regex",
        url: "https://github.com/nikolay-e/diffctx/blob/d9af5925a3a57b2c2104b1ab3ac61e38e2669a0d/crates/diffctx-native/src/render.rs#L182",
        dialect: "rust",
        native: Some(native_count_29),
        rust: Some(native_count_29),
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
        index: 14541usize,
        id: "df587dd12788cc86",
        pattern: "(?m)^\\s*(?:pub\\s+)?(?:async\\s+)?fn\\s+(\\w+)\\s*[\\(<]",
        engine: "Rust regex",
        url: "https://github.com/nikolay-e/diffctx/blob/d9af5925a3a57b2c2104b1ab3ac61e38e2669a0d/crates/diffctx-native/src/render.rs#L185",
        dialect: "rust",
        native: Some(native_count_30),
        rust: Some(native_count_30),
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
        index: 14555usize,
        id: "0b06d500f81c13bc",
        pattern: "(?m)^\\s*(?:pub\\s+)?mod\\s+(\\w+)",
        engine: "Rust regex",
        url: "https://github.com/nikolay-e/diffctx/blob/d9af5925a3a57b2c2104b1ab3ac61e38e2669a0d/crates/diffctx-native/src/render.rs#L213",
        dialect: "rust",
        native: Some(native_count_31),
        rust: Some(native_count_31),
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
    fn setup_native_f7f350a152a2891c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F7F350A152A2891C,
        GROUP_NAME,
        "count_rust_s_s_callback_template_f7f350a152a2891c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f7f350a152a2891c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f7f350a152a2891c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f7f350a152a2891c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f7f350a152a2891c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f7f350a152a2891c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f7f350a152a2891c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f7f350a152a2891c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f7f350a152a2891c)]
    #[bench::space_run(args = (8usize), setup = setup_native_f7f350a152a2891c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f7f350a152a2891c)]
    #[bench::alternating(args = (10usize), setup = setup_native_f7f350a152a2891c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f7f350a152a2891c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f7f350a152a2891c)]
    fn native_f7f350a152a2891c(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f7f350a152a2891c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f7f350a152a2891c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F7F350A152A2891C,
        GROUP_NAME,
        "count_rust_s_s_callback_template_f7f350a152a2891c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f7f350a152a2891c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f7f350a152a2891c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f7f350a152a2891c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f7f350a152a2891c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f7f350a152a2891c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f7f350a152a2891c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f7f350a152a2891c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f7f350a152a2891c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f7f350a152a2891c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f7f350a152a2891c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f7f350a152a2891c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f7f350a152a2891c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f7f350a152a2891c)]
    fn reference_f7f350a152a2891c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f7f350a152a2891c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_518ca72864c0e51a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_518CA72864C0E51A,
        GROUP_NAME,
        "count_rust_s_s_param_arg_518ca72864c0e51a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_518ca72864c0e51a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_518ca72864c0e51a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_518ca72864c0e51a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_518ca72864c0e51a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_518ca72864c0e51a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_518ca72864c0e51a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_518ca72864c0e51a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_518ca72864c0e51a)]
    #[bench::space_run(args = (8usize), setup = setup_native_518ca72864c0e51a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_518ca72864c0e51a)]
    #[bench::alternating(args = (10usize), setup = setup_native_518ca72864c0e51a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_518ca72864c0e51a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_518ca72864c0e51a)]
    fn native_518ca72864c0e51a(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_518ca72864c0e51a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_518ca72864c0e51a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_518CA72864C0E51A,
        GROUP_NAME,
        "count_rust_s_s_param_arg_518ca72864c0e51a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_518ca72864c0e51a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_518ca72864c0e51a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_518ca72864c0e51a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_518ca72864c0e51a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_518ca72864c0e51a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_518ca72864c0e51a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_518ca72864c0e51a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_518ca72864c0e51a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_518ca72864c0e51a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_518ca72864c0e51a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_518ca72864c0e51a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_518ca72864c0e51a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_518ca72864c0e51a)]
    fn reference_518ca72864c0e51a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_518ca72864c0e51a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_966faa273d62230c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_966FAA273D62230C,
        GROUP_NAME,
        "count_rust_p_val_966faa273d62230c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_966faa273d62230c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_966faa273d62230c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_966faa273d62230c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_966faa273d62230c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_966faa273d62230c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_966faa273d62230c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_966faa273d62230c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_966faa273d62230c)]
    #[bench::space_run(args = (8usize), setup = setup_native_966faa273d62230c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_966faa273d62230c)]
    #[bench::alternating(args = (10usize), setup = setup_native_966faa273d62230c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_966faa273d62230c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_966faa273d62230c)]
    fn native_966faa273d62230c(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_966faa273d62230c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_966faa273d62230c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_966FAA273D62230C,
        GROUP_NAME,
        "count_rust_p_val_966faa273d62230c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_966faa273d62230c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_966faa273d62230c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_966faa273d62230c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_966faa273d62230c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_966faa273d62230c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_966faa273d62230c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_966faa273d62230c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_966faa273d62230c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_966faa273d62230c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_966faa273d62230c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_966faa273d62230c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_966faa273d62230c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_966faa273d62230c)]
    fn reference_966faa273d62230c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_966faa273d62230c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_97c4423873e878b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_97C4423873E878B1,
        GROUP_NAME,
        "count_rust_i_applicationname_show_warni_97c4423873e878b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_97c4423873e878b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_97c4423873e878b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_97c4423873e878b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_97c4423873e878b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_97c4423873e878b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_97c4423873e878b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_97c4423873e878b1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_97c4423873e878b1)]
    #[bench::space_run(args = (8usize), setup = setup_native_97c4423873e878b1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_97c4423873e878b1)]
    #[bench::alternating(args = (10usize), setup = setup_native_97c4423873e878b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_97c4423873e878b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_97c4423873e878b1)]
    fn native_97c4423873e878b1(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_97c4423873e878b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_97c4423873e878b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_97C4423873E878B1,
        GROUP_NAME,
        "count_rust_i_applicationname_show_warni_97c4423873e878b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_97c4423873e878b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_97c4423873e878b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_97c4423873e878b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_97c4423873e878b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_97c4423873e878b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_97c4423873e878b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_97c4423873e878b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_97c4423873e878b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_97c4423873e878b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_97c4423873e878b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_97c4423873e878b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_97c4423873e878b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_97c4423873e878b1)]
    fn reference_97c4423873e878b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_97c4423873e878b1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9423e393214bc611(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9423E393214BC611,
        GROUP_NAME,
        "count_rust_pub_s_async_s_9423e393214bc611"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9423e393214bc611)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9423e393214bc611)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9423e393214bc611)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9423e393214bc611)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9423e393214bc611)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9423e393214bc611)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9423e393214bc611)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9423e393214bc611)]
    #[bench::space_run(args = (8usize), setup = setup_native_9423e393214bc611)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9423e393214bc611)]
    #[bench::alternating(args = (10usize), setup = setup_native_9423e393214bc611)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9423e393214bc611)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9423e393214bc611)]
    fn native_9423e393214bc611(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9423e393214bc611"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9423e393214bc611(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9423E393214BC611,
        GROUP_NAME,
        "count_rust_pub_s_async_s_9423e393214bc611"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9423e393214bc611)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9423e393214bc611)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9423e393214bc611)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9423e393214bc611)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9423e393214bc611)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9423e393214bc611)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9423e393214bc611)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9423e393214bc611)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9423e393214bc611)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9423e393214bc611)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9423e393214bc611)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9423e393214bc611)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9423e393214bc611)]
    fn reference_9423e393214bc611(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9423e393214bc611"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ebb5b07801233244(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EBB5B07801233244,
        GROUP_NAME,
        "count_rust_p_pred_u_p_ebb5b07801233244"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ebb5b07801233244)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ebb5b07801233244)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ebb5b07801233244)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ebb5b07801233244)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ebb5b07801233244)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ebb5b07801233244)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ebb5b07801233244)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ebb5b07801233244)]
    #[bench::space_run(args = (8usize), setup = setup_native_ebb5b07801233244)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ebb5b07801233244)]
    #[bench::alternating(args = (10usize), setup = setup_native_ebb5b07801233244)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ebb5b07801233244)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ebb5b07801233244)]
    fn native_ebb5b07801233244(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ebb5b07801233244"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ebb5b07801233244(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EBB5B07801233244,
        GROUP_NAME,
        "count_rust_p_pred_u_p_ebb5b07801233244"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ebb5b07801233244)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ebb5b07801233244)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ebb5b07801233244)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ebb5b07801233244)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ebb5b07801233244)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ebb5b07801233244)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ebb5b07801233244)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ebb5b07801233244)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ebb5b07801233244)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ebb5b07801233244)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ebb5b07801233244)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ebb5b07801233244)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ebb5b07801233244)]
    fn reference_ebb5b07801233244(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ebb5b07801233244"
        );
        std::hint::black_box(result)
    }
    fn setup_native_34929e0faff54ff2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_34929E0FAFF54FF2,
        GROUP_NAME,
        "count_rust_i_a_f_d_34929e0faff54ff2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_34929e0faff54ff2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_34929e0faff54ff2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_34929e0faff54ff2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_34929e0faff54ff2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_34929e0faff54ff2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_34929e0faff54ff2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_34929e0faff54ff2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_34929e0faff54ff2)]
    #[bench::space_run(args = (8usize), setup = setup_native_34929e0faff54ff2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_34929e0faff54ff2)]
    #[bench::alternating(args = (10usize), setup = setup_native_34929e0faff54ff2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_34929e0faff54ff2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_34929e0faff54ff2)]
    fn native_34929e0faff54ff2(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_34929e0faff54ff2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_34929e0faff54ff2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_34929E0FAFF54FF2,
        GROUP_NAME,
        "count_rust_i_a_f_d_34929e0faff54ff2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_34929e0faff54ff2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_34929e0faff54ff2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_34929e0faff54ff2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_34929e0faff54ff2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_34929e0faff54ff2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_34929e0faff54ff2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_34929e0faff54ff2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_34929e0faff54ff2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_34929e0faff54ff2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_34929e0faff54ff2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_34929e0faff54ff2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_34929e0faff54ff2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_34929e0faff54ff2)]
    fn reference_34929e0faff54ff2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_34929e0faff54ff2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_956d5f9d3964a548(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_956D5F9D3964A548,
        GROUP_NAME,
        "count_rust_w_bash_zsh_fish_956d5f9d3964a548"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_956d5f9d3964a548)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_956d5f9d3964a548)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_956d5f9d3964a548)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_956d5f9d3964a548)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_956d5f9d3964a548)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_956d5f9d3964a548)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_956d5f9d3964a548)]
    #[bench::zero_run(args = (7usize), setup = setup_native_956d5f9d3964a548)]
    #[bench::space_run(args = (8usize), setup = setup_native_956d5f9d3964a548)]
    #[bench::newline_run(args = (9usize), setup = setup_native_956d5f9d3964a548)]
    #[bench::alternating(args = (10usize), setup = setup_native_956d5f9d3964a548)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_956d5f9d3964a548)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_956d5f9d3964a548)]
    fn native_956d5f9d3964a548(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_956d5f9d3964a548"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_956d5f9d3964a548(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_956D5F9D3964A548,
        GROUP_NAME,
        "count_rust_w_bash_zsh_fish_956d5f9d3964a548"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_956d5f9d3964a548)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_956d5f9d3964a548)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_956d5f9d3964a548)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_956d5f9d3964a548)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_956d5f9d3964a548)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_956d5f9d3964a548)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_956d5f9d3964a548)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_956d5f9d3964a548)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_956d5f9d3964a548)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_956d5f9d3964a548)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_956d5f9d3964a548)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_956d5f9d3964a548)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_956d5f9d3964a548)]
    fn reference_956d5f9d3964a548(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_956d5f9d3964a548"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c4fb46e691c45495(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C4FB46E691C45495,
        GROUP_NAME,
        "count_rust_x_https_support_both_c4fb46e691c45495"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c4fb46e691c45495)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c4fb46e691c45495)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c4fb46e691c45495)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c4fb46e691c45495)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c4fb46e691c45495)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c4fb46e691c45495)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c4fb46e691c45495)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c4fb46e691c45495)]
    #[bench::space_run(args = (8usize), setup = setup_native_c4fb46e691c45495)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c4fb46e691c45495)]
    #[bench::alternating(args = (10usize), setup = setup_native_c4fb46e691c45495)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c4fb46e691c45495)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c4fb46e691c45495)]
    fn native_c4fb46e691c45495(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c4fb46e691c45495"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c4fb46e691c45495(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C4FB46E691C45495,
        GROUP_NAME,
        "count_rust_x_https_support_both_c4fb46e691c45495"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c4fb46e691c45495)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c4fb46e691c45495)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c4fb46e691c45495)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c4fb46e691c45495)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c4fb46e691c45495)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c4fb46e691c45495)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c4fb46e691c45495)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c4fb46e691c45495)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c4fb46e691c45495)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c4fb46e691c45495)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c4fb46e691c45495)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c4fb46e691c45495)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c4fb46e691c45495)]
    fn reference_c4fb46e691c45495(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c4fb46e691c45495"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f611b88008546d8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F611B88008546D8D,
        GROUP_NAME,
        "count_rust_x_https_git_support_f611b88008546d8d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f611b88008546d8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f611b88008546d8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f611b88008546d8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f611b88008546d8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f611b88008546d8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f611b88008546d8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f611b88008546d8d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f611b88008546d8d)]
    #[bench::space_run(args = (8usize), setup = setup_native_f611b88008546d8d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f611b88008546d8d)]
    #[bench::alternating(args = (10usize), setup = setup_native_f611b88008546d8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f611b88008546d8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f611b88008546d8d)]
    fn native_f611b88008546d8d(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f611b88008546d8d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f611b88008546d8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F611B88008546D8D,
        GROUP_NAME,
        "count_rust_x_https_git_support_f611b88008546d8d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f611b88008546d8d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f611b88008546d8d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f611b88008546d8d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f611b88008546d8d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f611b88008546d8d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f611b88008546d8d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f611b88008546d8d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f611b88008546d8d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f611b88008546d8d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f611b88008546d8d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f611b88008546d8d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f611b88008546d8d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f611b88008546d8d)]
    fn reference_f611b88008546d8d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f611b88008546d8d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2a87e800d8368195(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2A87E800D8368195,
        GROUP_NAME,
        "count_rust_s_w_s_d_2a87e800d8368195"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2a87e800d8368195)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2a87e800d8368195)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2a87e800d8368195)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2a87e800d8368195)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2a87e800d8368195)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2a87e800d8368195)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2a87e800d8368195)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2a87e800d8368195)]
    #[bench::space_run(args = (8usize), setup = setup_native_2a87e800d8368195)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2a87e800d8368195)]
    #[bench::alternating(args = (10usize), setup = setup_native_2a87e800d8368195)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2a87e800d8368195)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2a87e800d8368195)]
    fn native_2a87e800d8368195(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2a87e800d8368195"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2a87e800d8368195(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2A87E800D8368195,
        GROUP_NAME,
        "count_rust_s_w_s_d_2a87e800d8368195"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2a87e800d8368195)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2a87e800d8368195)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2a87e800d8368195)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2a87e800d8368195)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2a87e800d8368195)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2a87e800d8368195)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2a87e800d8368195)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2a87e800d8368195)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2a87e800d8368195)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2a87e800d8368195)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2a87e800d8368195)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2a87e800d8368195)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2a87e800d8368195)]
    fn reference_2a87e800d8368195(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2a87e800d8368195"
        );
        std::hint::black_box(result)
    }
    fn setup_native_719141772dc843a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_719141772DC843A5,
        GROUP_NAME,
        "count_rust_git_p_url_ssh_719141772dc843a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_719141772dc843a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_719141772dc843a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_719141772dc843a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_719141772dc843a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_719141772dc843a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_719141772dc843a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_719141772dc843a5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_719141772dc843a5)]
    #[bench::space_run(args = (8usize), setup = setup_native_719141772dc843a5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_719141772dc843a5)]
    #[bench::alternating(args = (10usize), setup = setup_native_719141772dc843a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_719141772dc843a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_719141772dc843a5)]
    fn native_719141772dc843a5(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_719141772dc843a5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_719141772dc843a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_719141772DC843A5,
        GROUP_NAME,
        "count_rust_git_p_url_ssh_719141772dc843a5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_719141772dc843a5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_719141772dc843a5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_719141772dc843a5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_719141772dc843a5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_719141772dc843a5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_719141772dc843a5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_719141772dc843a5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_719141772dc843a5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_719141772dc843a5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_719141772dc843a5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_719141772dc843a5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_719141772dc843a5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_719141772dc843a5)]
    fn reference_719141772dc843a5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_719141772dc843a5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_91317359a57db21b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_91317359A57DB21B,
        GROUP_NAME,
        "count_rust_git_p_url_https_91317359a57db21b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_91317359a57db21b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_91317359a57db21b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_91317359a57db21b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_91317359a57db21b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_91317359a57db21b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_91317359a57db21b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_91317359a57db21b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_91317359a57db21b)]
    #[bench::space_run(args = (8usize), setup = setup_native_91317359a57db21b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_91317359a57db21b)]
    #[bench::alternating(args = (10usize), setup = setup_native_91317359a57db21b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_91317359a57db21b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_91317359a57db21b)]
    fn native_91317359a57db21b(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_91317359a57db21b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_91317359a57db21b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_91317359A57DB21B,
        GROUP_NAME,
        "count_rust_git_p_url_https_91317359a57db21b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_91317359a57db21b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_91317359a57db21b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_91317359a57db21b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_91317359a57db21b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_91317359a57db21b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_91317359a57db21b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_91317359a57db21b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_91317359a57db21b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_91317359a57db21b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_91317359a57db21b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_91317359a57db21b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_91317359a57db21b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_91317359a57db21b)]
    fn reference_91317359a57db21b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_91317359a57db21b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7a6a470d0cc376f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7A6A470D0CC376F3,
        GROUP_NAME,
        "count_rust_git_p_url_https_7a6a470d0cc376f3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7a6a470d0cc376f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7a6a470d0cc376f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7a6a470d0cc376f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7a6a470d0cc376f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7a6a470d0cc376f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7a6a470d0cc376f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7a6a470d0cc376f3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7a6a470d0cc376f3)]
    #[bench::space_run(args = (8usize), setup = setup_native_7a6a470d0cc376f3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7a6a470d0cc376f3)]
    #[bench::alternating(args = (10usize), setup = setup_native_7a6a470d0cc376f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7a6a470d0cc376f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7a6a470d0cc376f3)]
    fn native_7a6a470d0cc376f3(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7a6a470d0cc376f3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a6a470d0cc376f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A6A470D0CC376F3,
        GROUP_NAME,
        "count_rust_git_p_url_https_7a6a470d0cc376f3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a6a470d0cc376f3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a6a470d0cc376f3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a6a470d0cc376f3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a6a470d0cc376f3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a6a470d0cc376f3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a6a470d0cc376f3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a6a470d0cc376f3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a6a470d0cc376f3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a6a470d0cc376f3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a6a470d0cc376f3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a6a470d0cc376f3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a6a470d0cc376f3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a6a470d0cc376f3)]
    fn reference_7a6a470d0cc376f3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a6a470d0cc376f3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_926049286c8a0f61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_926049286C8A0F61,
        GROUP_NAME,
        "count_rust_s_duration_d_ms_926049286c8a0f61"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_926049286c8a0f61)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_926049286c8a0f61)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_926049286c8a0f61)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_926049286c8a0f61)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_926049286c8a0f61)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_926049286c8a0f61)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_926049286c8a0f61)]
    #[bench::zero_run(args = (7usize), setup = setup_native_926049286c8a0f61)]
    #[bench::space_run(args = (8usize), setup = setup_native_926049286c8a0f61)]
    #[bench::newline_run(args = (9usize), setup = setup_native_926049286c8a0f61)]
    #[bench::alternating(args = (10usize), setup = setup_native_926049286c8a0f61)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_926049286c8a0f61)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_926049286c8a0f61)]
    fn native_926049286c8a0f61(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_926049286c8a0f61"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_926049286c8a0f61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_926049286C8A0F61,
        GROUP_NAME,
        "count_rust_s_duration_d_ms_926049286c8a0f61"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_926049286c8a0f61)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_926049286c8a0f61)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_926049286c8a0f61)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_926049286c8a0f61)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_926049286c8a0f61)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_926049286c8a0f61)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_926049286c8a0f61)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_926049286c8a0f61)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_926049286c8a0f61)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_926049286c8a0f61)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_926049286c8a0f61)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_926049286c8a0f61)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_926049286c8a0f61)]
    fn reference_926049286c8a0f61(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_926049286c8a0f61"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2328bcc640709ef8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2328BCC640709EF8,
        GROUP_NAME,
        "count_rust_git_p_url_ssh_2328bcc640709ef8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2328bcc640709ef8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2328bcc640709ef8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2328bcc640709ef8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2328bcc640709ef8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2328bcc640709ef8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2328bcc640709ef8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2328bcc640709ef8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2328bcc640709ef8)]
    #[bench::space_run(args = (8usize), setup = setup_native_2328bcc640709ef8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2328bcc640709ef8)]
    #[bench::alternating(args = (10usize), setup = setup_native_2328bcc640709ef8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2328bcc640709ef8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2328bcc640709ef8)]
    fn native_2328bcc640709ef8(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2328bcc640709ef8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2328bcc640709ef8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2328BCC640709EF8,
        GROUP_NAME,
        "count_rust_git_p_url_ssh_2328bcc640709ef8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2328bcc640709ef8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2328bcc640709ef8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2328bcc640709ef8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2328bcc640709ef8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2328bcc640709ef8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2328bcc640709ef8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2328bcc640709ef8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2328bcc640709ef8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2328bcc640709ef8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2328bcc640709ef8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2328bcc640709ef8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2328bcc640709ef8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2328bcc640709ef8)]
    fn reference_2328bcc640709ef8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2328bcc640709ef8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_006252dd82ba11fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_006252DD82BA11FD,
        GROUP_NAME,
        "count_rust_flox_s_s_s_006252dd82ba11fd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_006252dd82ba11fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_006252dd82ba11fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_006252dd82ba11fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_006252dd82ba11fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_006252dd82ba11fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_006252dd82ba11fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_006252dd82ba11fd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_006252dd82ba11fd)]
    #[bench::space_run(args = (8usize), setup = setup_native_006252dd82ba11fd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_006252dd82ba11fd)]
    #[bench::alternating(args = (10usize), setup = setup_native_006252dd82ba11fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_006252dd82ba11fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_006252dd82ba11fd)]
    fn native_006252dd82ba11fd(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_006252dd82ba11fd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_006252dd82ba11fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_006252DD82BA11FD,
        GROUP_NAME,
        "count_rust_flox_s_s_s_006252dd82ba11fd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_006252dd82ba11fd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_006252dd82ba11fd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_006252dd82ba11fd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_006252dd82ba11fd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_006252dd82ba11fd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_006252dd82ba11fd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_006252dd82ba11fd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_006252dd82ba11fd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_006252dd82ba11fd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_006252dd82ba11fd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_006252dd82ba11fd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_006252dd82ba11fd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_006252dd82ba11fd)]
    fn reference_006252dd82ba11fd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_006252dd82ba11fd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fe4750e4dbb99f2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FE4750E4DBB99F2F,
        GROUP_NAME,
        "count_rust_l_d_c_d_fe4750e4dbb99f2f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fe4750e4dbb99f2f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fe4750e4dbb99f2f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fe4750e4dbb99f2f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fe4750e4dbb99f2f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fe4750e4dbb99f2f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fe4750e4dbb99f2f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fe4750e4dbb99f2f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fe4750e4dbb99f2f)]
    #[bench::space_run(args = (8usize), setup = setup_native_fe4750e4dbb99f2f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fe4750e4dbb99f2f)]
    #[bench::alternating(args = (10usize), setup = setup_native_fe4750e4dbb99f2f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fe4750e4dbb99f2f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fe4750e4dbb99f2f)]
    fn native_fe4750e4dbb99f2f(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fe4750e4dbb99f2f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fe4750e4dbb99f2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FE4750E4DBB99F2F,
        GROUP_NAME,
        "count_rust_l_d_c_d_fe4750e4dbb99f2f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fe4750e4dbb99f2f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fe4750e4dbb99f2f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fe4750e4dbb99f2f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fe4750e4dbb99f2f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fe4750e4dbb99f2f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fe4750e4dbb99f2f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fe4750e4dbb99f2f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fe4750e4dbb99f2f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fe4750e4dbb99f2f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fe4750e4dbb99f2f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fe4750e4dbb99f2f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fe4750e4dbb99f2f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fe4750e4dbb99f2f)]
    fn reference_fe4750e4dbb99f2f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fe4750e4dbb99f2f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9305c484474df45b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9305C484474DF45B,
        GROUP_NAME,
        "count_rust_u_dgimsuvy_9305c484474df45b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9305c484474df45b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9305c484474df45b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9305c484474df45b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9305c484474df45b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9305c484474df45b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9305c484474df45b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9305c484474df45b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9305c484474df45b)]
    #[bench::space_run(args = (8usize), setup = setup_native_9305c484474df45b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9305c484474df45b)]
    #[bench::alternating(args = (10usize), setup = setup_native_9305c484474df45b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9305c484474df45b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9305c484474df45b)]
    fn native_9305c484474df45b(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9305c484474df45b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9305c484474df45b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9305C484474DF45B,
        GROUP_NAME,
        "count_rust_u_dgimsuvy_9305c484474df45b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9305c484474df45b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9305c484474df45b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9305c484474df45b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9305c484474df45b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9305c484474df45b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9305c484474df45b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9305c484474df45b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9305c484474df45b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9305c484474df45b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9305c484474df45b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9305c484474df45b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9305c484474df45b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9305c484474df45b)]
    fn reference_9305c484474df45b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9305c484474df45b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7adf587cba8bc900(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_7ADF587CBA8BC900, GROUP_NAME, "count_rust_d_d_7adf587cba8bc900")]
    #[bench::empty(args = (0usize), setup = setup_native_7adf587cba8bc900)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7adf587cba8bc900)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7adf587cba8bc900)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7adf587cba8bc900)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7adf587cba8bc900)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7adf587cba8bc900)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7adf587cba8bc900)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7adf587cba8bc900)]
    #[bench::space_run(args = (8usize), setup = setup_native_7adf587cba8bc900)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7adf587cba8bc900)]
    #[bench::alternating(args = (10usize), setup = setup_native_7adf587cba8bc900)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7adf587cba8bc900)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7adf587cba8bc900)]
    fn native_7adf587cba8bc900(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7adf587cba8bc900"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7adf587cba8bc900(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7ADF587CBA8BC900,
        GROUP_NAME,
        "count_rust_d_d_7adf587cba8bc900"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7adf587cba8bc900)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7adf587cba8bc900)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7adf587cba8bc900)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7adf587cba8bc900)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7adf587cba8bc900)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7adf587cba8bc900)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7adf587cba8bc900)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7adf587cba8bc900)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7adf587cba8bc900)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7adf587cba8bc900)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7adf587cba8bc900)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7adf587cba8bc900)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7adf587cba8bc900)]
    fn reference_7adf587cba8bc900(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7adf587cba8bc900"
        );
        std::hint::black_box(result)
    }
    fn setup_native_76d5f0f4d90c6e48(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_76D5F0F4D90C6E48,
        GROUP_NAME,
        "count_rust_users_x_claude_76d5f0f4d90c6e48"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_76d5f0f4d90c6e48)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_76d5f0f4d90c6e48)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_76d5f0f4d90c6e48)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_76d5f0f4d90c6e48)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_76d5f0f4d90c6e48)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_76d5f0f4d90c6e48)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_76d5f0f4d90c6e48)]
    #[bench::zero_run(args = (7usize), setup = setup_native_76d5f0f4d90c6e48)]
    #[bench::space_run(args = (8usize), setup = setup_native_76d5f0f4d90c6e48)]
    #[bench::newline_run(args = (9usize), setup = setup_native_76d5f0f4d90c6e48)]
    #[bench::alternating(args = (10usize), setup = setup_native_76d5f0f4d90c6e48)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_76d5f0f4d90c6e48)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_76d5f0f4d90c6e48)]
    fn native_76d5f0f4d90c6e48(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_76d5f0f4d90c6e48"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_76d5f0f4d90c6e48(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_76D5F0F4D90C6E48,
        GROUP_NAME,
        "count_rust_users_x_claude_76d5f0f4d90c6e48"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_76d5f0f4d90c6e48)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_76d5f0f4d90c6e48)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_76d5f0f4d90c6e48)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_76d5f0f4d90c6e48)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_76d5f0f4d90c6e48)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_76d5f0f4d90c6e48)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_76d5f0f4d90c6e48)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_76d5f0f4d90c6e48)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_76d5f0f4d90c6e48)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_76d5f0f4d90c6e48)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_76d5f0f4d90c6e48)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_76d5f0f4d90c6e48)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_76d5f0f4d90c6e48)]
    fn reference_76d5f0f4d90c6e48(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_76d5f0f4d90c6e48"
        );
        std::hint::black_box(result)
    }
    fn setup_native_64fee52b1259d2f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_64FEE52B1259D2F0,
        GROUP_NAME,
        "count_rust_i_d_1_3_64fee52b1259d2f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_64fee52b1259d2f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_64fee52b1259d2f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_64fee52b1259d2f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_64fee52b1259d2f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_64fee52b1259d2f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_64fee52b1259d2f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_64fee52b1259d2f0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_64fee52b1259d2f0)]
    #[bench::space_run(args = (8usize), setup = setup_native_64fee52b1259d2f0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_64fee52b1259d2f0)]
    #[bench::alternating(args = (10usize), setup = setup_native_64fee52b1259d2f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_64fee52b1259d2f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_64fee52b1259d2f0)]
    fn native_64fee52b1259d2f0(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_64fee52b1259d2f0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_64fee52b1259d2f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_64FEE52B1259D2F0,
        GROUP_NAME,
        "count_rust_i_d_1_3_64fee52b1259d2f0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_64fee52b1259d2f0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_64fee52b1259d2f0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_64fee52b1259d2f0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_64fee52b1259d2f0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_64fee52b1259d2f0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_64fee52b1259d2f0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_64fee52b1259d2f0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_64fee52b1259d2f0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_64fee52b1259d2f0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_64fee52b1259d2f0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_64fee52b1259d2f0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_64fee52b1259d2f0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_64fee52b1259d2f0)]
    fn reference_64fee52b1259d2f0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_64fee52b1259d2f0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_80e666bb3198a9af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_80E666BB3198A9AF,
        GROUP_NAME,
        "count_rust_0_1_9_d_80e666bb3198a9af"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_80e666bb3198a9af)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_80e666bb3198a9af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_80e666bb3198a9af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_80e666bb3198a9af)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_80e666bb3198a9af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_80e666bb3198a9af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_80e666bb3198a9af)]
    #[bench::zero_run(args = (7usize), setup = setup_native_80e666bb3198a9af)]
    #[bench::space_run(args = (8usize), setup = setup_native_80e666bb3198a9af)]
    #[bench::newline_run(args = (9usize), setup = setup_native_80e666bb3198a9af)]
    #[bench::alternating(args = (10usize), setup = setup_native_80e666bb3198a9af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_80e666bb3198a9af)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_80e666bb3198a9af)]
    fn native_80e666bb3198a9af(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_80e666bb3198a9af"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_80e666bb3198a9af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_80E666BB3198A9AF,
        GROUP_NAME,
        "count_rust_0_1_9_d_80e666bb3198a9af"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_80e666bb3198a9af)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_80e666bb3198a9af)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_80e666bb3198a9af)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_80e666bb3198a9af)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_80e666bb3198a9af)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_80e666bb3198a9af)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_80e666bb3198a9af)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_80e666bb3198a9af)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_80e666bb3198a9af)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_80e666bb3198a9af)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_80e666bb3198a9af)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_80e666bb3198a9af)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_80e666bb3198a9af)]
    fn reference_80e666bb3198a9af(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_80e666bb3198a9af"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b0ca35172a68d2aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B0CA35172A68D2AA,
        GROUP_NAME,
        "count_rust_m_0_3_1_b0ca35172a68d2aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b0ca35172a68d2aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b0ca35172a68d2aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b0ca35172a68d2aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b0ca35172a68d2aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b0ca35172a68d2aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b0ca35172a68d2aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b0ca35172a68d2aa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b0ca35172a68d2aa)]
    #[bench::space_run(args = (8usize), setup = setup_native_b0ca35172a68d2aa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b0ca35172a68d2aa)]
    #[bench::alternating(args = (10usize), setup = setup_native_b0ca35172a68d2aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b0ca35172a68d2aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b0ca35172a68d2aa)]
    fn native_b0ca35172a68d2aa(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b0ca35172a68d2aa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b0ca35172a68d2aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B0CA35172A68D2AA,
        GROUP_NAME,
        "count_rust_m_0_3_1_b0ca35172a68d2aa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b0ca35172a68d2aa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b0ca35172a68d2aa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b0ca35172a68d2aa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b0ca35172a68d2aa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b0ca35172a68d2aa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b0ca35172a68d2aa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b0ca35172a68d2aa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b0ca35172a68d2aa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b0ca35172a68d2aa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b0ca35172a68d2aa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b0ca35172a68d2aa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b0ca35172a68d2aa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b0ca35172a68d2aa)]
    fn reference_b0ca35172a68d2aa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b0ca35172a68d2aa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_125f0b11dc070775(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_125F0B11DC070775,
        GROUP_NAME,
        "count_rust_m_v_d_125f0b11dc070775"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_125f0b11dc070775)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_125f0b11dc070775)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_125f0b11dc070775)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_125f0b11dc070775)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_125f0b11dc070775)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_125f0b11dc070775)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_125f0b11dc070775)]
    #[bench::zero_run(args = (7usize), setup = setup_native_125f0b11dc070775)]
    #[bench::space_run(args = (8usize), setup = setup_native_125f0b11dc070775)]
    #[bench::newline_run(args = (9usize), setup = setup_native_125f0b11dc070775)]
    #[bench::alternating(args = (10usize), setup = setup_native_125f0b11dc070775)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_125f0b11dc070775)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_125f0b11dc070775)]
    fn native_125f0b11dc070775(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_125f0b11dc070775"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_125f0b11dc070775(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_125F0B11DC070775,
        GROUP_NAME,
        "count_rust_m_v_d_125f0b11dc070775"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_125f0b11dc070775)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_125f0b11dc070775)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_125f0b11dc070775)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_125f0b11dc070775)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_125f0b11dc070775)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_125f0b11dc070775)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_125f0b11dc070775)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_125f0b11dc070775)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_125f0b11dc070775)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_125f0b11dc070775)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_125f0b11dc070775)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_125f0b11dc070775)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_125f0b11dc070775)]
    fn reference_125f0b11dc070775(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_125f0b11dc070775"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7945ac6e5399af4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7945AC6E5399AF4F,
        GROUP_NAME,
        "count_rust_m_s_version_s_7945ac6e5399af4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7945ac6e5399af4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7945ac6e5399af4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7945ac6e5399af4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7945ac6e5399af4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7945ac6e5399af4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7945ac6e5399af4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7945ac6e5399af4f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7945ac6e5399af4f)]
    #[bench::space_run(args = (8usize), setup = setup_native_7945ac6e5399af4f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7945ac6e5399af4f)]
    #[bench::alternating(args = (10usize), setup = setup_native_7945ac6e5399af4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7945ac6e5399af4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7945ac6e5399af4f)]
    fn native_7945ac6e5399af4f(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7945ac6e5399af4f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7945ac6e5399af4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7945AC6E5399AF4F,
        GROUP_NAME,
        "count_rust_m_s_version_s_7945ac6e5399af4f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7945ac6e5399af4f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7945ac6e5399af4f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7945ac6e5399af4f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7945ac6e5399af4f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7945ac6e5399af4f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7945ac6e5399af4f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7945ac6e5399af4f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7945ac6e5399af4f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7945ac6e5399af4f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7945ac6e5399af4f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7945ac6e5399af4f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7945ac6e5399af4f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7945ac6e5399af4f)]
    fn reference_7945ac6e5399af4f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7945ac6e5399af4f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6c6cf9168b4bf6df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6C6CF9168B4BF6DF,
        GROUP_NAME,
        "count_rust_m_s_public_private_6c6cf9168b4bf6df"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6c6cf9168b4bf6df)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6c6cf9168b4bf6df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6c6cf9168b4bf6df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6c6cf9168b4bf6df)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6c6cf9168b4bf6df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6c6cf9168b4bf6df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6c6cf9168b4bf6df)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6c6cf9168b4bf6df)]
    #[bench::space_run(args = (8usize), setup = setup_native_6c6cf9168b4bf6df)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6c6cf9168b4bf6df)]
    #[bench::alternating(args = (10usize), setup = setup_native_6c6cf9168b4bf6df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6c6cf9168b4bf6df)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6c6cf9168b4bf6df)]
    fn native_6c6cf9168b4bf6df(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6c6cf9168b4bf6df"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c6cf9168b4bf6df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C6CF9168B4BF6DF,
        GROUP_NAME,
        "count_rust_m_s_public_private_6c6cf9168b4bf6df"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c6cf9168b4bf6df)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c6cf9168b4bf6df)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c6cf9168b4bf6df)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c6cf9168b4bf6df)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c6cf9168b4bf6df)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c6cf9168b4bf6df)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c6cf9168b4bf6df)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c6cf9168b4bf6df)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c6cf9168b4bf6df)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c6cf9168b4bf6df)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c6cf9168b4bf6df)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c6cf9168b4bf6df)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c6cf9168b4bf6df)]
    fn reference_6c6cf9168b4bf6df(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c6cf9168b4bf6df"
        );
        std::hint::black_box(result)
    }
    fn setup_native_009a699c4ffa185f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_009A699C4FFA185F,
        GROUP_NAME,
        "count_rust_im_s_runtimeerror_s_009a699c4ffa185f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_009a699c4ffa185f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_009a699c4ffa185f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_009a699c4ffa185f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_009a699c4ffa185f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_009a699c4ffa185f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_009a699c4ffa185f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_009a699c4ffa185f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_009a699c4ffa185f)]
    #[bench::space_run(args = (8usize), setup = setup_native_009a699c4ffa185f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_009a699c4ffa185f)]
    #[bench::alternating(args = (10usize), setup = setup_native_009a699c4ffa185f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_009a699c4ffa185f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_009a699c4ffa185f)]
    fn native_009a699c4ffa185f(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_009a699c4ffa185f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_009a699c4ffa185f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_009A699C4FFA185F,
        GROUP_NAME,
        "count_rust_im_s_runtimeerror_s_009a699c4ffa185f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_009a699c4ffa185f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_009a699c4ffa185f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_009a699c4ffa185f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_009a699c4ffa185f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_009a699c4ffa185f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_009a699c4ffa185f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_009a699c4ffa185f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_009a699c4ffa185f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_009a699c4ffa185f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_009a699c4ffa185f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_009a699c4ffa185f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_009a699c4ffa185f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_009a699c4ffa185f)]
    fn reference_009a699c4ffa185f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_009a699c4ffa185f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4af0125c5dbd26c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4AF0125C5DBD26C0,
        GROUP_NAME,
        "count_rust_m_s_export_s_4af0125c5dbd26c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4af0125c5dbd26c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4af0125c5dbd26c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4af0125c5dbd26c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4af0125c5dbd26c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4af0125c5dbd26c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4af0125c5dbd26c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4af0125c5dbd26c0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4af0125c5dbd26c0)]
    #[bench::space_run(args = (8usize), setup = setup_native_4af0125c5dbd26c0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4af0125c5dbd26c0)]
    #[bench::alternating(args = (10usize), setup = setup_native_4af0125c5dbd26c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4af0125c5dbd26c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4af0125c5dbd26c0)]
    fn native_4af0125c5dbd26c0(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4af0125c5dbd26c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4af0125c5dbd26c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4AF0125C5DBD26C0,
        GROUP_NAME,
        "count_rust_m_s_export_s_4af0125c5dbd26c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4af0125c5dbd26c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4af0125c5dbd26c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4af0125c5dbd26c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4af0125c5dbd26c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4af0125c5dbd26c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4af0125c5dbd26c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4af0125c5dbd26c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4af0125c5dbd26c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4af0125c5dbd26c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4af0125c5dbd26c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4af0125c5dbd26c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4af0125c5dbd26c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4af0125c5dbd26c0)]
    fn reference_4af0125c5dbd26c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4af0125c5dbd26c0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dca1762fbac182c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DCA1762FBAC182C3,
        GROUP_NAME,
        "count_rust_m_s_export_s_dca1762fbac182c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dca1762fbac182c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dca1762fbac182c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dca1762fbac182c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dca1762fbac182c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dca1762fbac182c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dca1762fbac182c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dca1762fbac182c3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dca1762fbac182c3)]
    #[bench::space_run(args = (8usize), setup = setup_native_dca1762fbac182c3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dca1762fbac182c3)]
    #[bench::alternating(args = (10usize), setup = setup_native_dca1762fbac182c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dca1762fbac182c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dca1762fbac182c3)]
    fn native_dca1762fbac182c3(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dca1762fbac182c3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dca1762fbac182c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DCA1762FBAC182C3,
        GROUP_NAME,
        "count_rust_m_s_export_s_dca1762fbac182c3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dca1762fbac182c3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dca1762fbac182c3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dca1762fbac182c3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dca1762fbac182c3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dca1762fbac182c3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dca1762fbac182c3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dca1762fbac182c3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dca1762fbac182c3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dca1762fbac182c3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dca1762fbac182c3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dca1762fbac182c3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dca1762fbac182c3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dca1762fbac182c3)]
    fn reference_dca1762fbac182c3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dca1762fbac182c3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_df587dd12788cc86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DF587DD12788CC86,
        GROUP_NAME,
        "count_rust_m_s_pub_s_df587dd12788cc86"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_df587dd12788cc86)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_df587dd12788cc86)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_df587dd12788cc86)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_df587dd12788cc86)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_df587dd12788cc86)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_df587dd12788cc86)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_df587dd12788cc86)]
    #[bench::zero_run(args = (7usize), setup = setup_native_df587dd12788cc86)]
    #[bench::space_run(args = (8usize), setup = setup_native_df587dd12788cc86)]
    #[bench::newline_run(args = (9usize), setup = setup_native_df587dd12788cc86)]
    #[bench::alternating(args = (10usize), setup = setup_native_df587dd12788cc86)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_df587dd12788cc86)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_df587dd12788cc86)]
    fn native_df587dd12788cc86(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_df587dd12788cc86"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df587dd12788cc86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF587DD12788CC86,
        GROUP_NAME,
        "count_rust_m_s_pub_s_df587dd12788cc86"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df587dd12788cc86)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df587dd12788cc86)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df587dd12788cc86)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df587dd12788cc86)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df587dd12788cc86)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df587dd12788cc86)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df587dd12788cc86)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df587dd12788cc86)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df587dd12788cc86)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df587dd12788cc86)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df587dd12788cc86)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df587dd12788cc86)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df587dd12788cc86)]
    fn reference_df587dd12788cc86(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df587dd12788cc86"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0b06d500f81c13bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0B06D500F81C13BC,
        GROUP_NAME,
        "count_rust_m_s_pub_s_0b06d500f81c13bc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0b06d500f81c13bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0b06d500f81c13bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0b06d500f81c13bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0b06d500f81c13bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0b06d500f81c13bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0b06d500f81c13bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0b06d500f81c13bc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0b06d500f81c13bc)]
    #[bench::space_run(args = (8usize), setup = setup_native_0b06d500f81c13bc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0b06d500f81c13bc)]
    #[bench::alternating(args = (10usize), setup = setup_native_0b06d500f81c13bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0b06d500f81c13bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0b06d500f81c13bc)]
    fn native_0b06d500f81c13bc(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0b06d500f81c13bc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0b06d500f81c13bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0B06D500F81C13BC,
        GROUP_NAME,
        "count_rust_m_s_pub_s_0b06d500f81c13bc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0b06d500f81c13bc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0b06d500f81c13bc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0b06d500f81c13bc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0b06d500f81c13bc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0b06d500f81c13bc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0b06d500f81c13bc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0b06d500f81c13bc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0b06d500f81c13bc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0b06d500f81c13bc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0b06d500f81c13bc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0b06d500f81c13bc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0b06d500f81c13bc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0b06d500f81c13bc)]
    fn reference_0b06d500f81c13bc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0b06d500f81c13bc"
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
                criterion::BenchmarkId::new(NATIVE_F7F350A152A2891C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f7f350a152a2891c(regime);
                    bencher.iter(|| native_f7f350a152a2891c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F7F350A152A2891C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f7f350a152a2891c(regime);
                    bencher.iter(|| reference_f7f350a152a2891c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_518CA72864C0E51A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_518ca72864c0e51a(regime);
                    bencher.iter(|| native_518ca72864c0e51a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_518CA72864C0E51A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_518ca72864c0e51a(regime);
                    bencher.iter(|| reference_518ca72864c0e51a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_966FAA273D62230C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_966faa273d62230c(regime);
                    bencher.iter(|| native_966faa273d62230c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_966FAA273D62230C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_966faa273d62230c(regime);
                    bencher.iter(|| reference_966faa273d62230c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_97C4423873E878B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_97c4423873e878b1(regime);
                    bencher.iter(|| native_97c4423873e878b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_97C4423873E878B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_97c4423873e878b1(regime);
                    bencher.iter(|| reference_97c4423873e878b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9423E393214BC611.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9423e393214bc611(regime);
                    bencher.iter(|| native_9423e393214bc611(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9423E393214BC611.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9423e393214bc611(regime);
                    bencher.iter(|| reference_9423e393214bc611(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EBB5B07801233244.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ebb5b07801233244(regime);
                    bencher.iter(|| native_ebb5b07801233244(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EBB5B07801233244.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ebb5b07801233244(regime);
                    bencher.iter(|| reference_ebb5b07801233244(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_34929E0FAFF54FF2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_34929e0faff54ff2(regime);
                    bencher.iter(|| native_34929e0faff54ff2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_34929E0FAFF54FF2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_34929e0faff54ff2(regime);
                    bencher.iter(|| reference_34929e0faff54ff2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_956D5F9D3964A548.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_956d5f9d3964a548(regime);
                    bencher.iter(|| native_956d5f9d3964a548(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_956D5F9D3964A548.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_956d5f9d3964a548(regime);
                    bencher.iter(|| reference_956d5f9d3964a548(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C4FB46E691C45495.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c4fb46e691c45495(regime);
                    bencher.iter(|| native_c4fb46e691c45495(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C4FB46E691C45495.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c4fb46e691c45495(regime);
                    bencher.iter(|| reference_c4fb46e691c45495(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F611B88008546D8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f611b88008546d8d(regime);
                    bencher.iter(|| native_f611b88008546d8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F611B88008546D8D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f611b88008546d8d(regime);
                    bencher.iter(|| reference_f611b88008546d8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2A87E800D8368195.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2a87e800d8368195(regime);
                    bencher.iter(|| native_2a87e800d8368195(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2A87E800D8368195.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2a87e800d8368195(regime);
                    bencher.iter(|| reference_2a87e800d8368195(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_719141772DC843A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_719141772dc843a5(regime);
                    bencher.iter(|| native_719141772dc843a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_719141772DC843A5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_719141772dc843a5(regime);
                    bencher.iter(|| reference_719141772dc843a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_91317359A57DB21B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_91317359a57db21b(regime);
                    bencher.iter(|| native_91317359a57db21b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_91317359A57DB21B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_91317359a57db21b(regime);
                    bencher.iter(|| reference_91317359a57db21b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7A6A470D0CC376F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7a6a470d0cc376f3(regime);
                    bencher.iter(|| native_7a6a470d0cc376f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A6A470D0CC376F3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a6a470d0cc376f3(regime);
                    bencher.iter(|| reference_7a6a470d0cc376f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_926049286C8A0F61.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_926049286c8a0f61(regime);
                    bencher.iter(|| native_926049286c8a0f61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_926049286C8A0F61.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_926049286c8a0f61(regime);
                    bencher.iter(|| reference_926049286c8a0f61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2328BCC640709EF8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2328bcc640709ef8(regime);
                    bencher.iter(|| native_2328bcc640709ef8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2328BCC640709EF8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2328bcc640709ef8(regime);
                    bencher.iter(|| reference_2328bcc640709ef8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_006252DD82BA11FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_006252dd82ba11fd(regime);
                    bencher.iter(|| native_006252dd82ba11fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_006252DD82BA11FD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_006252dd82ba11fd(regime);
                    bencher.iter(|| reference_006252dd82ba11fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FE4750E4DBB99F2F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fe4750e4dbb99f2f(regime);
                    bencher.iter(|| native_fe4750e4dbb99f2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FE4750E4DBB99F2F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fe4750e4dbb99f2f(regime);
                    bencher.iter(|| reference_fe4750e4dbb99f2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9305C484474DF45B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9305c484474df45b(regime);
                    bencher.iter(|| native_9305c484474df45b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9305C484474DF45B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9305c484474df45b(regime);
                    bencher.iter(|| reference_9305c484474df45b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7ADF587CBA8BC900.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7adf587cba8bc900(regime);
                    bencher.iter(|| native_7adf587cba8bc900(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7ADF587CBA8BC900.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7adf587cba8bc900(regime);
                    bencher.iter(|| reference_7adf587cba8bc900(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_76D5F0F4D90C6E48.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_76d5f0f4d90c6e48(regime);
                    bencher.iter(|| native_76d5f0f4d90c6e48(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_76D5F0F4D90C6E48.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_76d5f0f4d90c6e48(regime);
                    bencher.iter(|| reference_76d5f0f4d90c6e48(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_64FEE52B1259D2F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_64fee52b1259d2f0(regime);
                    bencher.iter(|| native_64fee52b1259d2f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_64FEE52B1259D2F0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_64fee52b1259d2f0(regime);
                    bencher.iter(|| reference_64fee52b1259d2f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_80E666BB3198A9AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_80e666bb3198a9af(regime);
                    bencher.iter(|| native_80e666bb3198a9af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_80E666BB3198A9AF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_80e666bb3198a9af(regime);
                    bencher.iter(|| reference_80e666bb3198a9af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B0CA35172A68D2AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b0ca35172a68d2aa(regime);
                    bencher.iter(|| native_b0ca35172a68d2aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B0CA35172A68D2AA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b0ca35172a68d2aa(regime);
                    bencher.iter(|| reference_b0ca35172a68d2aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_125F0B11DC070775.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_125f0b11dc070775(regime);
                    bencher.iter(|| native_125f0b11dc070775(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_125F0B11DC070775.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_125f0b11dc070775(regime);
                    bencher.iter(|| reference_125f0b11dc070775(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7945AC6E5399AF4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7945ac6e5399af4f(regime);
                    bencher.iter(|| native_7945ac6e5399af4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7945AC6E5399AF4F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7945ac6e5399af4f(regime);
                    bencher.iter(|| reference_7945ac6e5399af4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6C6CF9168B4BF6DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6c6cf9168b4bf6df(regime);
                    bencher.iter(|| native_6c6cf9168b4bf6df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C6CF9168B4BF6DF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c6cf9168b4bf6df(regime);
                    bencher.iter(|| reference_6c6cf9168b4bf6df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_009A699C4FFA185F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_009a699c4ffa185f(regime);
                    bencher.iter(|| native_009a699c4ffa185f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_009A699C4FFA185F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_009a699c4ffa185f(regime);
                    bencher.iter(|| reference_009a699c4ffa185f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4AF0125C5DBD26C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4af0125c5dbd26c0(regime);
                    bencher.iter(|| native_4af0125c5dbd26c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4AF0125C5DBD26C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4af0125c5dbd26c0(regime);
                    bencher.iter(|| reference_4af0125c5dbd26c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DCA1762FBAC182C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dca1762fbac182c3(regime);
                    bencher.iter(|| native_dca1762fbac182c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DCA1762FBAC182C3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dca1762fbac182c3(regime);
                    bencher.iter(|| reference_dca1762fbac182c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DF587DD12788CC86.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_df587dd12788cc86(regime);
                    bencher.iter(|| native_df587dd12788cc86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF587DD12788CC86.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df587dd12788cc86(regime);
                    bencher.iter(|| reference_df587dd12788cc86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0B06D500F81C13BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0b06d500f81c13bc(regime);
                    bencher.iter(|| native_0b06d500f81c13bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0B06D500F81C13BC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0b06d500f81c13bc(regime);
                    bencher.iter(|| reference_0b06d500f81c13bc(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_F7F350A152A2891C , REFERENCE_F7F350A152A2891C , NATIVE_518CA72864C0E51A , REFERENCE_518CA72864C0E51A , NATIVE_966FAA273D62230C , REFERENCE_966FAA273D62230C , NATIVE_97C4423873E878B1 , REFERENCE_97C4423873E878B1 , NATIVE_9423E393214BC611 , REFERENCE_9423E393214BC611 , NATIVE_EBB5B07801233244 , REFERENCE_EBB5B07801233244 , NATIVE_34929E0FAFF54FF2 , REFERENCE_34929E0FAFF54FF2 , NATIVE_956D5F9D3964A548 , REFERENCE_956D5F9D3964A548 , NATIVE_C4FB46E691C45495 , REFERENCE_C4FB46E691C45495 , NATIVE_F611B88008546D8D , REFERENCE_F611B88008546D8D , NATIVE_2A87E800D8368195 , REFERENCE_2A87E800D8368195 , NATIVE_719141772DC843A5 , REFERENCE_719141772DC843A5 , NATIVE_91317359A57DB21B , REFERENCE_91317359A57DB21B , NATIVE_7A6A470D0CC376F3 , REFERENCE_7A6A470D0CC376F3 , NATIVE_926049286C8A0F61 , REFERENCE_926049286C8A0F61 , NATIVE_2328BCC640709EF8 , REFERENCE_2328BCC640709EF8 , NATIVE_006252DD82BA11FD , REFERENCE_006252DD82BA11FD , NATIVE_FE4750E4DBB99F2F , REFERENCE_FE4750E4DBB99F2F , NATIVE_9305C484474DF45B , REFERENCE_9305C484474DF45B , NATIVE_7ADF587CBA8BC900 , REFERENCE_7ADF587CBA8BC900 , NATIVE_76D5F0F4D90C6E48 , REFERENCE_76D5F0F4D90C6E48 , NATIVE_64FEE52B1259D2F0 , REFERENCE_64FEE52B1259D2F0 , NATIVE_80E666BB3198A9AF , REFERENCE_80E666BB3198A9AF , NATIVE_B0CA35172A68D2AA , REFERENCE_B0CA35172A68D2AA , NATIVE_125F0B11DC070775 , REFERENCE_125F0B11DC070775 , NATIVE_7945AC6E5399AF4F , REFERENCE_7945AC6E5399AF4F , NATIVE_6C6CF9168B4BF6DF , REFERENCE_6C6CF9168B4BF6DF , NATIVE_009A699C4FFA185F , REFERENCE_009A699C4FFA185F , NATIVE_4AF0125C5DBD26C0 , REFERENCE_4AF0125C5DBD26C0 , NATIVE_DCA1762FBAC182C3 , REFERENCE_DCA1762FBAC182C3 , NATIVE_DF587DD12788CC86 , REFERENCE_DF587DD12788CC86 , NATIVE_0B06D500F81C13BC , REFERENCE_0B06D500F81C13BC] , } , } ,);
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
