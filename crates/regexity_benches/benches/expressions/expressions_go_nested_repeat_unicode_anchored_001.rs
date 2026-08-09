//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_nested_repeat_unicode_anchored_001";
regexity::regex!(
    Native0,
    "^[ *] (\\S+)\\s+([0-9a-f]+)\\s+(?:\\[[^]]+\\] )?(.*)$",
    dialect = Go
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "^[ *] (\\S+)\\s+([0-9a-f]+)\\s+(?:\\[[^]]+\\] )?(.*)$",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^(\\.[-\\w]+)+$", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^(\\.[-\\w]+)+$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^(?:(?:[a-zA-Z_]|\\$(?:\\{\\w+\\}|\\w+))+\\w*)+$",
    dialect = Go
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^(?:(?:[a-zA-Z_]|\\$(?:\\{\\w+\\}|\\w+))+\\w*)+$",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^[A-Za-z]+( \\(\\d+\\))?", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^[A-Za-z]+( \\(\\d+\\))?", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^[^.]+(\\.[^.]+)*$", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^[^.]+(\\.[^.]+)*$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\A\\w+(?:[.-]\\w+)*\\z", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\A\\w+(?:[.-]\\w+)*\\z", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\A\\d+\\.\\d+(?:\\.\\d+)?\\z", dialect = Go);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\A\\d+\\.\\d+(?:\\.\\d+)?\\z", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^\\d+\\.\\d+\\.\\d+([0-9A-Za-z-]+(\\.[0-9A-Za-z-]+)*)?",
    dialect = Go
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^\\d+\\.\\d+\\.\\d+([0-9A-Za-z-]+(\\.[0-9A-Za-z-]+)*)?",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^\\d+\\.\\d+\\.\\d+(?:-[0-9A-Za-z.-]+)?$",
    dialect = Go
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "^\\d+\\.\\d+\\.\\d+(?:-[0-9A-Za-z.-]+)?$",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^(?:description)+\\s\"?([^\"]+)?\"?$",
    dialect = Go
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^(?:description)+\\s\"?([^\"]+)?\"?$",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^\\d{4}-\\d{2}-\\d{2}(?:[T ][0-9:.+-Zz]+)?$",
    dialect = Go
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^\\d{4}-\\d{2}-\\d{2}(?:[T ][0-9:.+-Zz]+)?$",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}:\\d{2}(?:\\.\\d{1,9})?$",
    dialect = Go
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}:\\d{2}(?:\\.\\d{1,9})?$",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^(?U:.*)(?::([[:word:]][[:word:].-]*))?(?:@sha256:[a-fA-F\\d]{64})?$",
    dialect = Go
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^(?U:.*)(?::([[:word:]][[:word:].-]*))?(?:@sha256:[a-fA-F\\d]{64})?$",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^(// (Copyright [^\\n]+|All rights reserved\\.)\\n)*// Copyright \\d{4} (The Gogs Authors|The Gitea Authors|Gitea Authors|Gitea)\\.( All rights reserved\\.)?\\n(// (Copyright [^\\n]+|All rights reserved\\.)\\n)*// SPDX-License-Identifier: [\\w.-]+",
    dialect = Go
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^(// (Copyright [^\\n]+|All rights reserved\\.)\\n)*// Copyright \\d{4} (The Gogs Authors|The Gitea Authors|Gitea Authors|Gitea)\\.( All rights reserved\\.)?\\n(// (Copyright [^\\n]+|All rights reserved\\.)\\n)*// SPDX-License-Identifier: [\\w.-]+",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^(?:(http|https)://)*(\\w+\\.(?:[\\w\\.])*)(?::(\\d{0,5}))*$",
    dialect = Go
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^(?:(http|https)://)*(\\w+\\.(?:[\\w\\.])*)(?::(\\d{0,5}))*$",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "(?i)^\\s*create\\s+(?:temp(?:orary)?\\s+)?table\\b",
    dialect = Go
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "(?i)^\\s*create\\s+(?:temp(?:orary)?\\s+)?table\\b",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "(?si)\\A\\s*(?:(<!DOCTYPE\\s+svg([\\s:]+.*?>|>))\\s*)*<svg\\b",
    dialect = Go
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "(?si)\\A\\s*(?:(<!DOCTYPE\\s+svg([\\s:]+.*?>|>))\\s*)*<svg\\b",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^[\\w\\\\._-]*(@[\\w\\\\._-]+)?$", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^[\\w\\\\._-]*(@[\\w\\\\._-]+)?$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^[^*]*(\\*[^/]*)?$", dialect = Go);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^[^*]*(\\*[^/]*)?$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^[^*]*(\\*[^/]*)?\\.(json|yml|yaml|JSON|YML|YAML)$",
    dialect = Go
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "^[^*]*(\\*[^/]*)?\\.(json|yml|yaml|JSON|YML|YAML)$",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^\\s*v?([0-9]+(?:\\.[0-9]+)*)(.*)*$",
    dialect = Go
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "^\\s*v?([0-9]+(?:\\.[0-9]+)*)(.*)*$",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "^\\s*Kubernetes v((0|[1-9]\\d*)\\.(0|[1-9]\\d*)\\.(0|[1-9]\\d*)([-\\w.+]*)?)\\s*$",
    dialect = Go
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "^\\s*Kubernetes v((0|[1-9]\\d*)\\.(0|[1-9]\\d*)\\.(0|[1-9]\\d*)([-\\w.+]*)?)\\s*$",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^\\s*DNAT\\s+\\S+\\s+(?:--\\s+)?\\S+\\s+(\\S+)\\s+",
    dialect = Go
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^\\s*DNAT\\s+\\S+\\s+(?:--\\s+)?\\S+\\s+(\\S+)\\s+",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^\\s*\\{name:\\s*\"([^\"]+)\",\\s*argLength:\\s*(\\d+)(?:,\\s*commutative:\\s*(true|false))?(?:,\\s*aux:\\s*\"[^\"]+\")?\\s*\\}\\s*,\\s*(?://\\s*ARCH:(\\S+))?",
    dialect = Go
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^\\s*\\{name:\\s*\"([^\"]+)\",\\s*argLength:\\s*(\\d+)(?:,\\s*commutative:\\s*(true|false))?(?:,\\s*aux:\\s*\"[^\"]+\")?\\s*\\}\\s*,\\s*(?://\\s*ARCH:(\\S+))?",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^[^\\/]*\\/(v\\d[\\d\\.]*\\/)?auth.*",
    dialect = Go
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "^[^\\/]*\\/(v\\d[\\d\\.]*\\/)?auth.*",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "(?s)^(?:\\s+|<!--.*?-->|<\\?.*?\\?>)*",
    dialect = Go
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "(?s)^(?:\\s+|<!--.*?-->|<\\?.*?\\?>)*",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^([<=>]+\\s*)?([-\\.\\/\\w]+)(@v[\\d\\.]+)?\\s+([-\\.,\\w]+)$",
    dialect = Go
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^([<=>]+\\s*)?([-\\.\\/\\w]+)(@v[\\d\\.]+)?\\s+([-\\.,\\w]+)$",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^(\\*[\\w\\d-]*\\.)?([\\w\\d-]+\\.)+[\\w\\d-]+$",
    dialect = Go
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^(\\*[\\w\\d-]*\\.)?([\\w\\d-]+\\.)+[\\w\\d-]+$",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "(?i)^(?:(\\d+([\\.,]\\d+)?)(?:mo))?(?:(\\d+([\\.,]\\d+)?)(?:w))?(?:(\\d+([\\.,]\\d+)?)(?:d))?(?:(\\d+([\\.,]\\d+)?)(?:h))?(?:(\\d+([\\.,]\\d+)?)(?:m))?$",
    dialect = Go
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "(?i)^(?:(\\d+([\\.,]\\d+)?)(?:mo))?(?:(\\d+([\\.,]\\d+)?)(?:w))?(?:(\\d+([\\.,]\\d+)?)(?:d))?(?:(\\d+([\\.,]\\d+)?)(?:h))?(?:(\\d+([\\.,]\\d+)?)(?:m))?$",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "\\A(?:\\d:)?[\\w.+~]+(?:-[-\\w.+~]+)?\\z",
    dialect = Go
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "\\A(?:\\d:)?[\\w.+~]+(?:-[-\\w.+~]+)?\\z",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "^(?:-([0-9A-Za-z-]+(?:\\.[0-9A-Za-z-]+)*))?(?:\\+([0-9A-Za-z-]+(?:\\.[0-9A-Za-z-]+)*))?\\s*$",
    dialect = Go
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "^(?:-([0-9A-Za-z-]+(?:\\.[0-9A-Za-z-]+)*))?(?:\\+([0-9A-Za-z-]+(?:\\.[0-9A-Za-z-]+)*))?\\s*$",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^(?:\\[[^\\]]+\\] )?(?:[\\w._-]+: )?(\\d{4}/\\d{2}/\\d{2} \\d{2}:\\d{2}:\\d{2}) ",
    dialect = Go
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "^(?:\\[[^\\]]+\\] )?(?:[\\w._-]+: )?(\\d{4}/\\d{2}/\\d{2} \\d{2}:\\d{2}:\\d{2}) ",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 10909usize,
        id: "0d5a61b34dcc6916",
        pattern: "^[ *] (\\S+)\\s+([0-9a-f]+)\\s+(?:\\[[^]]+\\] )?(.*)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/bin/check-merged.go",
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
        index: 9893usize,
        id: "ee2abe22f7546d98",
        pattern: "^(\\.[-\\w]+)+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/setting/markup.go",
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
        index: 9021usize,
        id: "4213ea10507df0a1",
        pattern: "^(?:(?:[a-zA-Z_]|\\$(?:\\{\\w+\\}|\\w+))+\\w*)+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/prometheus/prometheus/blob/439e705d3585fe6cdb0186ce1fb46130c08c5a1b/model/relabel/relabel.go",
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
        index: 15770usize,
        id: "681d4f7c3d8fbef8",
        pattern: "^[A-Za-z]+( \\(\\d+\\))?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/onyx-dot-app/onyx/blob/3f11d9ef3492f8beb3d8ae9895e8980f6c589712/cli/internal/deploy/install/status.go#L452",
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
        index: 11344usize,
        id: "06bd2782caa3542a",
        pattern: "^[^.]+(\\.[^.]+)*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/helper/funcs.go",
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
        index: 7199usize,
        id: "d3f9b4b29d782789",
        pattern: "\\A\\w+(?:[.-]\\w+)*\\z",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/packages/nuget/metadata.go",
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
        index: 7185usize,
        id: "5be445aeb2384dd4",
        pattern: "\\A\\d+\\.\\d+(?:\\.\\d+)?\\z",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/packages/chef/metadata.go",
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
        index: 15691usize,
        id: "5a7ead08f8257d35",
        pattern: "^\\d+\\.\\d+\\.\\d+([0-9A-Za-z-]+(\\.[0-9A-Za-z-]+)*)?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pingcap/tidb/blob/65ac2fad582510b92d3c4b79999e48217c989737/br/pkg/version/version.go#L392",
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
        index: 16363usize,
        id: "cebfb01dde9a63e8",
        pattern: "^\\d+\\.\\d+\\.\\d+(?:-[0-9A-Za-z.-]+)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/dayvidpham/bestiary/blob/4d66596a14bb9d2a35ff72fc68c07663103764f8/version_test.go#L210",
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
        index: 9257usize,
        id: "f9197a268411e990",
        pattern: "^(?:description)+\\s\"?([^\"]+)?\"?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-delve/delve/blob/3b77598674c20a03bdfa41a5d0e3f42943d532ac/_fixtures/issue406.go",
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
        index: 16115usize,
        id: "71b0f26eda790149",
        pattern: "^\\d{4}-\\d{2}-\\d{2}(?:[T ][0-9:.+-Zz]+)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mvanhorn/printing-press-library/blob/1af8d703aa36f1da832b5146e0948acfaa7620b9/library/travel/peerspace/internal/store/store.go#L29",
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
        index: 16180usize,
        id: "7d36be3f25b69cf2",
        pattern: "^\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}:\\d{2}(?:\\.\\d{1,9})?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/usememos/memos/blob/0e9e94e0e8758052ae8ee6cab4510a8266f1e32f/server/router/api/v1/attachment_media_metadata.go#L23",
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
        index: 9507usize,
        id: "11966be3044b1593",
        pattern: "^(?U:.*)(?::([[:word:]][[:word:].-]*))?(?:@sha256:[a-fA-F\\d]{64})?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/cmd/kubeadm/app/util/image/image.go",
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
        index: 8963usize,
        id: "1ba0fd9f02f4483f",
        pattern: "^(// (Copyright [^\\n]+|All rights reserved\\.)\\n)*// Copyright \\d{4} (The Gogs Authors|The Gitea Authors|Gitea Authors|Gitea)\\.( All rights reserved\\.)?\\n(// (Copyright [^\\n]+|All rights reserved\\.)\\n)*// SPDX-License-Identifier: [\\w.-]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/tools/lint-go-all.go",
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
        index: 9044usize,
        id: "12029c15c3208505",
        pattern: "^(?:(http|https)://)*(\\w+\\.(?:[\\w\\.])*)(?::(\\d{0,5}))*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/backend/qingstor/qingstor.go",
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
        index: 1579usize,
        id: "8382547bb3122d4a",
        pattern: "(?i)^\\s*create\\s+(?:temp(?:orary)?\\s+)?table\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/temporalio/temporal/blob/30e0884ac084ecb923b717c3f3f446f72d615e4d/common/persistence/sql/sqlplugin/sqlite/schema_rewriter.go",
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
        index: 1748usize,
        id: "a208e074d5b83b8a",
        pattern: "(?si)\\A\\s*(?:(<!DOCTYPE\\s+svg([\\s:]+.*?>|>))\\s*)*<svg\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/typesniffer/typesniffer.go",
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
        index: 11300usize,
        id: "7d01f480d13dee5a",
        pattern: "^[\\w\\\\._-]*(@[\\w\\\\._-]+)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/command/agent/monitor/export_monitor.go",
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
        index: 11335usize,
        id: "71cb56d5fcfba19a",
        pattern: "^[^*]*(\\*[^/]*)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/prometheus/prometheus/blob/439e705d3585fe6cdb0186ce1fb46130c08c5a1b/config/config.go",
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
        index: 11336usize,
        id: "7d314cd3b4a73ded",
        pattern: "^[^*]*(\\*[^/]*)?\\.(json|yml|yaml|JSON|YML|YAML)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/prometheus/prometheus/blob/439e705d3585fe6cdb0186ce1fb46130c08c5a1b/discovery/file/file.go",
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
        index: 12249usize,
        id: "5bb6d5a31e815ff7",
        pattern: "^\\s*v?([0-9]+(?:\\.[0-9]+)*)(.*)*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/staging/src/k8s.io/apimachinery/pkg/util/version/version.go",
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
        index: 12158usize,
        id: "8601319055f2674f",
        pattern: "^\\s*Kubernetes v((0|[1-9]\\d*)\\.(0|[1-9]\\d*)\\.(0|[1-9]\\d*)([-\\w.+]*)?)\\s*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/cmd/kubeadm/app/preflight/utils.go",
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
        index: 15835usize,
        id: "ff501a14e9750fab",
        pattern: "^\\s*DNAT\\s+\\S+\\s+(?:--\\s+)?\\S+\\s+(\\S+)\\s+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/urnetwork/warp/blob/1282bc30232582afeb321f3afc9521c7201161f1/warpctl/run.go#L2227",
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
        index: 15754usize,
        id: "d78563538a0c574f",
        pattern: "^\\s*\\{name:\\s*\"([^\"]+)\",\\s*argLength:\\s*(\\d+)(?:,\\s*commutative:\\s*(true|false))?(?:,\\s*aux:\\s*\"[^\"]+\")?\\s*\\}\\s*,\\s*(?://\\s*ARCH:(\\S+))?",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golang/go/blob/603439a1c6f2d37c7f02e246342847056ed04c21/src/simd/archsimd/_gen/sgutil/merge_generic_ops.go#L74",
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
        index: 11380usize,
        id: "437d7580bcb31f10",
        pattern: "^[^\\/]*\\/(v\\d[\\d\\.]*\\/)?auth.*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/moby/moby/blob/dbce273b35867b1559301d5b72dc1d557264ec1b/pkg/authorization/authz.go",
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
        index: 1728usize,
        id: "197ac822bcf5b1c7",
        pattern: "(?s)^(?:\\s+|<!--.*?-->|<\\?.*?\\?>)*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/transform/livereloadinject/livereloadinject.go",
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
        index: 9698usize,
        id: "2cebb7b913055fc8",
        pattern: "^([<=>]+\\s*)?([-\\.\\/\\w]+)(@v[\\d\\.]+)?\\s+([-\\.,\\w]+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/tools/license_checker/whitelist.go",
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
        index: 16499usize,
        id: "1985824720777c05",
        pattern: "^(\\*[\\w\\d-]*\\.)?([\\w\\d-]+\\.)+[\\w\\d-]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tagumasa/vorpalstacks/blob/0cd52f38e8269f9a9c84da0ac2dc06b782f89dce/internal/services/aws/appsync/validators.go#L311",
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
        index: 1523usize,
        id: "9c48aba8c295f4c2",
        pattern: "(?i)^(?:(\\d+([\\.,]\\d+)?)(?:mo))?(?:(\\d+([\\.,]\\d+)?)(?:w))?(?:(\\d+([\\.,]\\d+)?)(?:d))?(?:(\\d+([\\.,]\\d+)?)(?:h))?(?:(\\d+([\\.,]\\d+)?)(?:m))?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/services/issue/commit.go",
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
        index: 6998usize,
        id: "095c42b8350b112e",
        pattern: "\\A(?:\\d:)?[\\w.+~]+(?:-[-\\w.+~]+)?\\z",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/packages/arch/metadata.go",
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
        index: 9046usize,
        id: "13a4fc1915d53544",
        pattern: "^(?:-([0-9A-Za-z-]+(?:\\.[0-9A-Za-z-]+)*))?(?:\\+([0-9A-Za-z-]+(?:\\.[0-9A-Za-z-]+)*))?\\s*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/staging/src/k8s.io/apimachinery/pkg/util/version/version.go",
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
        index: 16341usize,
        id: "279ffc8500e1f3f8",
        pattern: "^(?:\\[[^\\]]+\\] )?(?:[\\w._-]+: )?(\\d{4}/\\d{2}/\\d{2} \\d{2}:\\d{2}:\\d{2}) ",
        engine: "Go regexp (RE2)",
        url: "https://github.com/mend-detection-qa/go_cockroach/blob/98638417ccfb2d72ced99bc89cffe801ba3a1b72/pkg/cmd/roachtest/datadog/datadog.go#L59",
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
    fn setup_rust_0d5a61b34dcc6916(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0D5A61B34DCC6916,
        GROUP_NAME,
        "count_rust_s_s_0_9a_0d5a61b34dcc6916"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0d5a61b34dcc6916)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0d5a61b34dcc6916)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0d5a61b34dcc6916)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0d5a61b34dcc6916)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0d5a61b34dcc6916)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0d5a61b34dcc6916)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0d5a61b34dcc6916)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0d5a61b34dcc6916)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0d5a61b34dcc6916)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0d5a61b34dcc6916)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0d5a61b34dcc6916)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0d5a61b34dcc6916)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0d5a61b34dcc6916)]
    fn rust_0d5a61b34dcc6916(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0d5a61b34dcc6916"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0d5a61b34dcc6916(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0D5A61B34DCC6916,
        GROUP_NAME,
        "count_rust_s_s_0_9a_0d5a61b34dcc6916"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0d5a61b34dcc6916)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0d5a61b34dcc6916)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0d5a61b34dcc6916)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0d5a61b34dcc6916)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0d5a61b34dcc6916)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0d5a61b34dcc6916)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0d5a61b34dcc6916)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0d5a61b34dcc6916)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0d5a61b34dcc6916)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0d5a61b34dcc6916)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0d5a61b34dcc6916)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0d5a61b34dcc6916)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0d5a61b34dcc6916)]
    fn reference_0d5a61b34dcc6916(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0d5a61b34dcc6916"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ee2abe22f7546d98(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EE2ABE22F7546D98, GROUP_NAME, "count_rust_w_ee2abe22f7546d98")]
    #[bench::empty(args = (0usize), setup = setup_rust_ee2abe22f7546d98)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ee2abe22f7546d98)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ee2abe22f7546d98)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ee2abe22f7546d98)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ee2abe22f7546d98)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ee2abe22f7546d98)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ee2abe22f7546d98)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ee2abe22f7546d98)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ee2abe22f7546d98)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ee2abe22f7546d98)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ee2abe22f7546d98)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ee2abe22f7546d98)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ee2abe22f7546d98)]
    fn rust_ee2abe22f7546d98(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ee2abe22f7546d98"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ee2abe22f7546d98(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EE2ABE22F7546D98,
        GROUP_NAME,
        "count_rust_w_ee2abe22f7546d98"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ee2abe22f7546d98)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ee2abe22f7546d98)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ee2abe22f7546d98)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ee2abe22f7546d98)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ee2abe22f7546d98)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ee2abe22f7546d98)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ee2abe22f7546d98)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ee2abe22f7546d98)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ee2abe22f7546d98)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ee2abe22f7546d98)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ee2abe22f7546d98)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ee2abe22f7546d98)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ee2abe22f7546d98)]
    fn reference_ee2abe22f7546d98(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ee2abe22f7546d98"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4213ea10507df0a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4213EA10507DF0A1,
        GROUP_NAME,
        "count_rust_a_za_z_w_4213ea10507df0a1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4213ea10507df0a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4213ea10507df0a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4213ea10507df0a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4213ea10507df0a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4213ea10507df0a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4213ea10507df0a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4213ea10507df0a1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4213ea10507df0a1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4213ea10507df0a1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4213ea10507df0a1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4213ea10507df0a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4213ea10507df0a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4213ea10507df0a1)]
    fn rust_4213ea10507df0a1(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4213ea10507df0a1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4213ea10507df0a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4213EA10507DF0A1,
        GROUP_NAME,
        "count_rust_a_za_z_w_4213ea10507df0a1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4213ea10507df0a1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4213ea10507df0a1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4213ea10507df0a1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4213ea10507df0a1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4213ea10507df0a1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4213ea10507df0a1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4213ea10507df0a1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4213ea10507df0a1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4213ea10507df0a1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4213ea10507df0a1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4213ea10507df0a1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4213ea10507df0a1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4213ea10507df0a1)]
    fn reference_4213ea10507df0a1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4213ea10507df0a1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_681d4f7c3d8fbef8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_681D4F7C3D8FBEF8,
        GROUP_NAME,
        "count_rust_a_za_z_d_681d4f7c3d8fbef8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_681d4f7c3d8fbef8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_681d4f7c3d8fbef8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_681d4f7c3d8fbef8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_681d4f7c3d8fbef8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_681d4f7c3d8fbef8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_681d4f7c3d8fbef8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_681d4f7c3d8fbef8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_681d4f7c3d8fbef8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_681d4f7c3d8fbef8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_681d4f7c3d8fbef8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_681d4f7c3d8fbef8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_681d4f7c3d8fbef8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_681d4f7c3d8fbef8)]
    fn rust_681d4f7c3d8fbef8(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_681d4f7c3d8fbef8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_681d4f7c3d8fbef8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_681D4F7C3D8FBEF8,
        GROUP_NAME,
        "count_rust_a_za_z_d_681d4f7c3d8fbef8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_681d4f7c3d8fbef8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_681d4f7c3d8fbef8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_681d4f7c3d8fbef8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_681d4f7c3d8fbef8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_681d4f7c3d8fbef8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_681d4f7c3d8fbef8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_681d4f7c3d8fbef8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_681d4f7c3d8fbef8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_681d4f7c3d8fbef8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_681d4f7c3d8fbef8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_681d4f7c3d8fbef8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_681d4f7c3d8fbef8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_681d4f7c3d8fbef8)]
    fn reference_681d4f7c3d8fbef8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_681d4f7c3d8fbef8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_06bd2782caa3542a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_06BD2782CAA3542A,
        GROUP_NAME,
        "count_rust_pattern_06bd2782caa3542a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_06bd2782caa3542a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_06bd2782caa3542a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_06bd2782caa3542a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_06bd2782caa3542a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_06bd2782caa3542a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_06bd2782caa3542a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_06bd2782caa3542a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_06bd2782caa3542a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_06bd2782caa3542a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_06bd2782caa3542a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_06bd2782caa3542a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_06bd2782caa3542a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_06bd2782caa3542a)]
    fn rust_06bd2782caa3542a(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_06bd2782caa3542a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_06bd2782caa3542a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_06BD2782CAA3542A,
        GROUP_NAME,
        "count_rust_pattern_06bd2782caa3542a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_06bd2782caa3542a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_06bd2782caa3542a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_06bd2782caa3542a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_06bd2782caa3542a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_06bd2782caa3542a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_06bd2782caa3542a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_06bd2782caa3542a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_06bd2782caa3542a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_06bd2782caa3542a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_06bd2782caa3542a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_06bd2782caa3542a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_06bd2782caa3542a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_06bd2782caa3542a)]
    fn reference_06bd2782caa3542a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_06bd2782caa3542a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d3f9b4b29d782789(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D3F9B4B29D782789,
        GROUP_NAME,
        "count_rust_a_w_w_z_d3f9b4b29d782789"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d3f9b4b29d782789)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d3f9b4b29d782789)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d3f9b4b29d782789)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d3f9b4b29d782789)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d3f9b4b29d782789)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d3f9b4b29d782789)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d3f9b4b29d782789)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d3f9b4b29d782789)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d3f9b4b29d782789)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d3f9b4b29d782789)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d3f9b4b29d782789)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d3f9b4b29d782789)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d3f9b4b29d782789)]
    fn rust_d3f9b4b29d782789(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d3f9b4b29d782789"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d3f9b4b29d782789(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D3F9B4B29D782789,
        GROUP_NAME,
        "count_rust_a_w_w_z_d3f9b4b29d782789"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d3f9b4b29d782789)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d3f9b4b29d782789)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d3f9b4b29d782789)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d3f9b4b29d782789)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d3f9b4b29d782789)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d3f9b4b29d782789)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d3f9b4b29d782789)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d3f9b4b29d782789)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d3f9b4b29d782789)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d3f9b4b29d782789)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d3f9b4b29d782789)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d3f9b4b29d782789)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d3f9b4b29d782789)]
    fn reference_d3f9b4b29d782789(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d3f9b4b29d782789"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5be445aeb2384dd4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5BE445AEB2384DD4,
        GROUP_NAME,
        "count_rust_a_d_d_d_5be445aeb2384dd4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5be445aeb2384dd4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5be445aeb2384dd4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5be445aeb2384dd4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5be445aeb2384dd4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5be445aeb2384dd4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5be445aeb2384dd4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5be445aeb2384dd4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5be445aeb2384dd4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5be445aeb2384dd4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5be445aeb2384dd4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5be445aeb2384dd4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5be445aeb2384dd4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5be445aeb2384dd4)]
    fn rust_5be445aeb2384dd4(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5be445aeb2384dd4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5be445aeb2384dd4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5BE445AEB2384DD4,
        GROUP_NAME,
        "count_rust_a_d_d_d_5be445aeb2384dd4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5be445aeb2384dd4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5be445aeb2384dd4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5be445aeb2384dd4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5be445aeb2384dd4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5be445aeb2384dd4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5be445aeb2384dd4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5be445aeb2384dd4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5be445aeb2384dd4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5be445aeb2384dd4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5be445aeb2384dd4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5be445aeb2384dd4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5be445aeb2384dd4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5be445aeb2384dd4)]
    fn reference_5be445aeb2384dd4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5be445aeb2384dd4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5a7ead08f8257d35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5A7EAD08F8257D35,
        GROUP_NAME,
        "count_rust_d_d_d_0_5a7ead08f8257d35"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5a7ead08f8257d35)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5a7ead08f8257d35)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5a7ead08f8257d35)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5a7ead08f8257d35)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5a7ead08f8257d35)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5a7ead08f8257d35)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5a7ead08f8257d35)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5a7ead08f8257d35)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5a7ead08f8257d35)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5a7ead08f8257d35)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5a7ead08f8257d35)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5a7ead08f8257d35)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5a7ead08f8257d35)]
    fn rust_5a7ead08f8257d35(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5a7ead08f8257d35"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5a7ead08f8257d35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5A7EAD08F8257D35,
        GROUP_NAME,
        "count_rust_d_d_d_0_5a7ead08f8257d35"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5a7ead08f8257d35)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5a7ead08f8257d35)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5a7ead08f8257d35)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5a7ead08f8257d35)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5a7ead08f8257d35)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5a7ead08f8257d35)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5a7ead08f8257d35)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5a7ead08f8257d35)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5a7ead08f8257d35)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5a7ead08f8257d35)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5a7ead08f8257d35)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5a7ead08f8257d35)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5a7ead08f8257d35)]
    fn reference_5a7ead08f8257d35(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5a7ead08f8257d35"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cebfb01dde9a63e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CEBFB01DDE9A63E8,
        GROUP_NAME,
        "count_rust_d_d_d_0_cebfb01dde9a63e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cebfb01dde9a63e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cebfb01dde9a63e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cebfb01dde9a63e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cebfb01dde9a63e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cebfb01dde9a63e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cebfb01dde9a63e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cebfb01dde9a63e8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cebfb01dde9a63e8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cebfb01dde9a63e8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cebfb01dde9a63e8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cebfb01dde9a63e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cebfb01dde9a63e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cebfb01dde9a63e8)]
    fn rust_cebfb01dde9a63e8(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cebfb01dde9a63e8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cebfb01dde9a63e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CEBFB01DDE9A63E8,
        GROUP_NAME,
        "count_rust_d_d_d_0_cebfb01dde9a63e8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cebfb01dde9a63e8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cebfb01dde9a63e8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cebfb01dde9a63e8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cebfb01dde9a63e8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cebfb01dde9a63e8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cebfb01dde9a63e8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cebfb01dde9a63e8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cebfb01dde9a63e8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cebfb01dde9a63e8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cebfb01dde9a63e8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cebfb01dde9a63e8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cebfb01dde9a63e8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cebfb01dde9a63e8)]
    fn reference_cebfb01dde9a63e8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cebfb01dde9a63e8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f9197a268411e990(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F9197A268411E990,
        GROUP_NAME,
        "count_rust_description_s_f9197a268411e990"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f9197a268411e990)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f9197a268411e990)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f9197a268411e990)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f9197a268411e990)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f9197a268411e990)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f9197a268411e990)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f9197a268411e990)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f9197a268411e990)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f9197a268411e990)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f9197a268411e990)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f9197a268411e990)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f9197a268411e990)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f9197a268411e990)]
    fn rust_f9197a268411e990(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f9197a268411e990"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f9197a268411e990(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F9197A268411E990,
        GROUP_NAME,
        "count_rust_description_s_f9197a268411e990"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f9197a268411e990)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f9197a268411e990)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f9197a268411e990)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f9197a268411e990)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f9197a268411e990)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f9197a268411e990)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f9197a268411e990)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f9197a268411e990)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f9197a268411e990)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f9197a268411e990)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f9197a268411e990)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f9197a268411e990)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f9197a268411e990)]
    fn reference_f9197a268411e990(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f9197a268411e990"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_71b0f26eda790149(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_71B0F26EDA790149,
        GROUP_NAME,
        "count_rust_d_4_d_2_71b0f26eda790149"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_71b0f26eda790149)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_71b0f26eda790149)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_71b0f26eda790149)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_71b0f26eda790149)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_71b0f26eda790149)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_71b0f26eda790149)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_71b0f26eda790149)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_71b0f26eda790149)]
    #[bench::space_run(args = (8usize), setup = setup_rust_71b0f26eda790149)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_71b0f26eda790149)]
    #[bench::alternating(args = (10usize), setup = setup_rust_71b0f26eda790149)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_71b0f26eda790149)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_71b0f26eda790149)]
    fn rust_71b0f26eda790149(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_71b0f26eda790149"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_71b0f26eda790149(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_71B0F26EDA790149,
        GROUP_NAME,
        "count_rust_d_4_d_2_71b0f26eda790149"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_71b0f26eda790149)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_71b0f26eda790149)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_71b0f26eda790149)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_71b0f26eda790149)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_71b0f26eda790149)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_71b0f26eda790149)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_71b0f26eda790149)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_71b0f26eda790149)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_71b0f26eda790149)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_71b0f26eda790149)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_71b0f26eda790149)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_71b0f26eda790149)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_71b0f26eda790149)]
    fn reference_71b0f26eda790149(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_71b0f26eda790149"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7d36be3f25b69cf2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7D36BE3F25B69CF2,
        GROUP_NAME,
        "count_rust_d_4_d_2_7d36be3f25b69cf2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7d36be3f25b69cf2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7d36be3f25b69cf2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7d36be3f25b69cf2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7d36be3f25b69cf2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7d36be3f25b69cf2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7d36be3f25b69cf2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7d36be3f25b69cf2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7d36be3f25b69cf2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7d36be3f25b69cf2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7d36be3f25b69cf2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7d36be3f25b69cf2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7d36be3f25b69cf2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7d36be3f25b69cf2)]
    fn rust_7d36be3f25b69cf2(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7d36be3f25b69cf2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7d36be3f25b69cf2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7D36BE3F25B69CF2,
        GROUP_NAME,
        "count_rust_d_4_d_2_7d36be3f25b69cf2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7d36be3f25b69cf2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7d36be3f25b69cf2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7d36be3f25b69cf2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7d36be3f25b69cf2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7d36be3f25b69cf2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7d36be3f25b69cf2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7d36be3f25b69cf2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7d36be3f25b69cf2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7d36be3f25b69cf2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7d36be3f25b69cf2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7d36be3f25b69cf2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7d36be3f25b69cf2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7d36be3f25b69cf2)]
    fn reference_7d36be3f25b69cf2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7d36be3f25b69cf2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_11966be3044b1593(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_11966BE3044B1593,
        GROUP_NAME,
        "count_rust_u_word_word_sha256_11966be3044b1593"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_11966be3044b1593)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_11966be3044b1593)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_11966be3044b1593)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_11966be3044b1593)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_11966be3044b1593)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_11966be3044b1593)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_11966be3044b1593)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_11966be3044b1593)]
    #[bench::space_run(args = (8usize), setup = setup_rust_11966be3044b1593)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_11966be3044b1593)]
    #[bench::alternating(args = (10usize), setup = setup_rust_11966be3044b1593)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_11966be3044b1593)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_11966be3044b1593)]
    fn rust_11966be3044b1593(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_11966be3044b1593"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_11966be3044b1593(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_11966BE3044B1593,
        GROUP_NAME,
        "count_rust_u_word_word_sha256_11966be3044b1593"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_11966be3044b1593)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_11966be3044b1593)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_11966be3044b1593)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_11966be3044b1593)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_11966be3044b1593)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_11966be3044b1593)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_11966be3044b1593)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_11966be3044b1593)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_11966be3044b1593)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_11966be3044b1593)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_11966be3044b1593)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_11966be3044b1593)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_11966be3044b1593)]
    fn reference_11966be3044b1593(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_11966be3044b1593"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1ba0fd9f02f4483f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1BA0FD9F02F4483F,
        GROUP_NAME,
        "count_rust_copyright_n_all_rights_1ba0fd9f02f4483f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1ba0fd9f02f4483f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1ba0fd9f02f4483f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1ba0fd9f02f4483f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1ba0fd9f02f4483f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1ba0fd9f02f4483f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1ba0fd9f02f4483f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1ba0fd9f02f4483f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1ba0fd9f02f4483f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1ba0fd9f02f4483f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1ba0fd9f02f4483f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1ba0fd9f02f4483f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1ba0fd9f02f4483f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1ba0fd9f02f4483f)]
    fn rust_1ba0fd9f02f4483f(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1ba0fd9f02f4483f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1ba0fd9f02f4483f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1BA0FD9F02F4483F,
        GROUP_NAME,
        "count_rust_copyright_n_all_rights_1ba0fd9f02f4483f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1ba0fd9f02f4483f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1ba0fd9f02f4483f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1ba0fd9f02f4483f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1ba0fd9f02f4483f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1ba0fd9f02f4483f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1ba0fd9f02f4483f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1ba0fd9f02f4483f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1ba0fd9f02f4483f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1ba0fd9f02f4483f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1ba0fd9f02f4483f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1ba0fd9f02f4483f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1ba0fd9f02f4483f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1ba0fd9f02f4483f)]
    fn reference_1ba0fd9f02f4483f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1ba0fd9f02f4483f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_12029c15c3208505(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_12029C15C3208505,
        GROUP_NAME,
        "count_rust_http_https_w_w_12029c15c3208505"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_12029c15c3208505)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_12029c15c3208505)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_12029c15c3208505)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_12029c15c3208505)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_12029c15c3208505)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_12029c15c3208505)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_12029c15c3208505)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_12029c15c3208505)]
    #[bench::space_run(args = (8usize), setup = setup_rust_12029c15c3208505)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_12029c15c3208505)]
    #[bench::alternating(args = (10usize), setup = setup_rust_12029c15c3208505)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_12029c15c3208505)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_12029c15c3208505)]
    fn rust_12029c15c3208505(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_12029c15c3208505"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_12029c15c3208505(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_12029C15C3208505,
        GROUP_NAME,
        "count_rust_http_https_w_w_12029c15c3208505"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_12029c15c3208505)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_12029c15c3208505)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_12029c15c3208505)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_12029c15c3208505)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_12029c15c3208505)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_12029c15c3208505)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_12029c15c3208505)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_12029c15c3208505)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_12029c15c3208505)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_12029c15c3208505)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_12029c15c3208505)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_12029c15c3208505)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_12029c15c3208505)]
    fn reference_12029c15c3208505(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_12029c15c3208505"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8382547bb3122d4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8382547BB3122D4A,
        GROUP_NAME,
        "count_rust_i_s_create_s_8382547bb3122d4a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8382547bb3122d4a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8382547bb3122d4a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8382547bb3122d4a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8382547bb3122d4a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8382547bb3122d4a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8382547bb3122d4a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8382547bb3122d4a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8382547bb3122d4a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8382547bb3122d4a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8382547bb3122d4a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8382547bb3122d4a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8382547bb3122d4a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8382547bb3122d4a)]
    fn rust_8382547bb3122d4a(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8382547bb3122d4a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8382547bb3122d4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8382547BB3122D4A,
        GROUP_NAME,
        "count_rust_i_s_create_s_8382547bb3122d4a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8382547bb3122d4a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8382547bb3122d4a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8382547bb3122d4a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8382547bb3122d4a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8382547bb3122d4a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8382547bb3122d4a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8382547bb3122d4a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8382547bb3122d4a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8382547bb3122d4a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8382547bb3122d4a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8382547bb3122d4a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8382547bb3122d4a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8382547bb3122d4a)]
    fn reference_8382547bb3122d4a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8382547bb3122d4a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a208e074d5b83b8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A208E074D5B83B8A,
        GROUP_NAME,
        "count_rust_si_a_s_doctype_a208e074d5b83b8a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a208e074d5b83b8a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a208e074d5b83b8a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a208e074d5b83b8a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a208e074d5b83b8a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a208e074d5b83b8a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a208e074d5b83b8a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a208e074d5b83b8a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a208e074d5b83b8a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a208e074d5b83b8a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a208e074d5b83b8a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a208e074d5b83b8a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a208e074d5b83b8a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a208e074d5b83b8a)]
    fn rust_a208e074d5b83b8a(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a208e074d5b83b8a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a208e074d5b83b8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A208E074D5B83B8A,
        GROUP_NAME,
        "count_rust_si_a_s_doctype_a208e074d5b83b8a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a208e074d5b83b8a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a208e074d5b83b8a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a208e074d5b83b8a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a208e074d5b83b8a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a208e074d5b83b8a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a208e074d5b83b8a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a208e074d5b83b8a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a208e074d5b83b8a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a208e074d5b83b8a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a208e074d5b83b8a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a208e074d5b83b8a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a208e074d5b83b8a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a208e074d5b83b8a)]
    fn reference_a208e074d5b83b8a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a208e074d5b83b8a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7d01f480d13dee5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7D01F480D13DEE5A, GROUP_NAME, "count_rust_w_w_7d01f480d13dee5a")]
    #[bench::empty(args = (0usize), setup = setup_rust_7d01f480d13dee5a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7d01f480d13dee5a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7d01f480d13dee5a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7d01f480d13dee5a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7d01f480d13dee5a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7d01f480d13dee5a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7d01f480d13dee5a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7d01f480d13dee5a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7d01f480d13dee5a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7d01f480d13dee5a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7d01f480d13dee5a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7d01f480d13dee5a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7d01f480d13dee5a)]
    fn rust_7d01f480d13dee5a(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7d01f480d13dee5a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7d01f480d13dee5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7D01F480D13DEE5A,
        GROUP_NAME,
        "count_rust_w_w_7d01f480d13dee5a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7d01f480d13dee5a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7d01f480d13dee5a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7d01f480d13dee5a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7d01f480d13dee5a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7d01f480d13dee5a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7d01f480d13dee5a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7d01f480d13dee5a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7d01f480d13dee5a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7d01f480d13dee5a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7d01f480d13dee5a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7d01f480d13dee5a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7d01f480d13dee5a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7d01f480d13dee5a)]
    fn reference_7d01f480d13dee5a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7d01f480d13dee5a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_71cb56d5fcfba19a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_71CB56D5FCFBA19A,
        GROUP_NAME,
        "count_rust_pattern_71cb56d5fcfba19a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_71cb56d5fcfba19a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_71cb56d5fcfba19a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_71cb56d5fcfba19a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_71cb56d5fcfba19a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_71cb56d5fcfba19a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_71cb56d5fcfba19a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_71cb56d5fcfba19a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_71cb56d5fcfba19a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_71cb56d5fcfba19a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_71cb56d5fcfba19a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_71cb56d5fcfba19a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_71cb56d5fcfba19a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_71cb56d5fcfba19a)]
    fn rust_71cb56d5fcfba19a(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_71cb56d5fcfba19a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_71cb56d5fcfba19a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_71CB56D5FCFBA19A,
        GROUP_NAME,
        "count_rust_pattern_71cb56d5fcfba19a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_71cb56d5fcfba19a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_71cb56d5fcfba19a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_71cb56d5fcfba19a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_71cb56d5fcfba19a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_71cb56d5fcfba19a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_71cb56d5fcfba19a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_71cb56d5fcfba19a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_71cb56d5fcfba19a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_71cb56d5fcfba19a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_71cb56d5fcfba19a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_71cb56d5fcfba19a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_71cb56d5fcfba19a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_71cb56d5fcfba19a)]
    fn reference_71cb56d5fcfba19a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_71cb56d5fcfba19a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7d314cd3b4a73ded(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7D314CD3B4A73DED,
        GROUP_NAME,
        "count_rust_json_yml_yaml_json_7d314cd3b4a73ded"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7d314cd3b4a73ded)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7d314cd3b4a73ded)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7d314cd3b4a73ded)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7d314cd3b4a73ded)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7d314cd3b4a73ded)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7d314cd3b4a73ded)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7d314cd3b4a73ded)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7d314cd3b4a73ded)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7d314cd3b4a73ded)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7d314cd3b4a73ded)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7d314cd3b4a73ded)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7d314cd3b4a73ded)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7d314cd3b4a73ded)]
    fn rust_7d314cd3b4a73ded(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7d314cd3b4a73ded"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7d314cd3b4a73ded(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7D314CD3B4A73DED,
        GROUP_NAME,
        "count_rust_json_yml_yaml_json_7d314cd3b4a73ded"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7d314cd3b4a73ded)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7d314cd3b4a73ded)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7d314cd3b4a73ded)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7d314cd3b4a73ded)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7d314cd3b4a73ded)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7d314cd3b4a73ded)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7d314cd3b4a73ded)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7d314cd3b4a73ded)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7d314cd3b4a73ded)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7d314cd3b4a73ded)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7d314cd3b4a73ded)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7d314cd3b4a73ded)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7d314cd3b4a73ded)]
    fn reference_7d314cd3b4a73ded(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7d314cd3b4a73ded"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5bb6d5a31e815ff7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5BB6D5A31E815FF7,
        GROUP_NAME,
        "count_go_s_v_0_9_5bb6d5a31e815ff7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5bb6d5a31e815ff7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5bb6d5a31e815ff7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5bb6d5a31e815ff7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5bb6d5a31e815ff7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5bb6d5a31e815ff7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5bb6d5a31e815ff7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5bb6d5a31e815ff7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5bb6d5a31e815ff7)]
    #[bench::space_run(args = (8usize), setup = setup_native_5bb6d5a31e815ff7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5bb6d5a31e815ff7)]
    #[bench::alternating(args = (10usize), setup = setup_native_5bb6d5a31e815ff7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5bb6d5a31e815ff7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5bb6d5a31e815ff7)]
    fn native_5bb6d5a31e815ff7(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5bb6d5a31e815ff7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5bb6d5a31e815ff7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5BB6D5A31E815FF7,
        GROUP_NAME,
        "count_rust_s_v_0_9_5bb6d5a31e815ff7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5bb6d5a31e815ff7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5bb6d5a31e815ff7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5bb6d5a31e815ff7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5bb6d5a31e815ff7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5bb6d5a31e815ff7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5bb6d5a31e815ff7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5bb6d5a31e815ff7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5bb6d5a31e815ff7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5bb6d5a31e815ff7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5bb6d5a31e815ff7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5bb6d5a31e815ff7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5bb6d5a31e815ff7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5bb6d5a31e815ff7)]
    fn rust_5bb6d5a31e815ff7(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5bb6d5a31e815ff7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5bb6d5a31e815ff7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5BB6D5A31E815FF7,
        GROUP_NAME,
        "count_rust_s_v_0_9_5bb6d5a31e815ff7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5bb6d5a31e815ff7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5bb6d5a31e815ff7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5bb6d5a31e815ff7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5bb6d5a31e815ff7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5bb6d5a31e815ff7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5bb6d5a31e815ff7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5bb6d5a31e815ff7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5bb6d5a31e815ff7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5bb6d5a31e815ff7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5bb6d5a31e815ff7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5bb6d5a31e815ff7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5bb6d5a31e815ff7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5bb6d5a31e815ff7)]
    fn reference_5bb6d5a31e815ff7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5bb6d5a31e815ff7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8601319055f2674f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8601319055F2674F,
        GROUP_NAME,
        "count_rust_s_kubernetes_v_0_8601319055f2674f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8601319055f2674f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8601319055f2674f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8601319055f2674f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8601319055f2674f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8601319055f2674f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8601319055f2674f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8601319055f2674f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8601319055f2674f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8601319055f2674f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8601319055f2674f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8601319055f2674f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8601319055f2674f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8601319055f2674f)]
    fn rust_8601319055f2674f(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8601319055f2674f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8601319055f2674f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8601319055F2674F,
        GROUP_NAME,
        "count_rust_s_kubernetes_v_0_8601319055f2674f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8601319055f2674f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8601319055f2674f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8601319055f2674f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8601319055f2674f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8601319055f2674f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8601319055f2674f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8601319055f2674f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8601319055f2674f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8601319055f2674f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8601319055f2674f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8601319055f2674f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8601319055f2674f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8601319055f2674f)]
    fn reference_8601319055f2674f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8601319055f2674f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ff501a14e9750fab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FF501A14E9750FAB,
        GROUP_NAME,
        "count_rust_s_dnat_s_s_ff501a14e9750fab"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ff501a14e9750fab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ff501a14e9750fab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ff501a14e9750fab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ff501a14e9750fab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ff501a14e9750fab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ff501a14e9750fab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ff501a14e9750fab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ff501a14e9750fab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ff501a14e9750fab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ff501a14e9750fab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ff501a14e9750fab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ff501a14e9750fab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ff501a14e9750fab)]
    fn rust_ff501a14e9750fab(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ff501a14e9750fab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ff501a14e9750fab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FF501A14E9750FAB,
        GROUP_NAME,
        "count_rust_s_dnat_s_s_ff501a14e9750fab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ff501a14e9750fab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ff501a14e9750fab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ff501a14e9750fab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ff501a14e9750fab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ff501a14e9750fab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ff501a14e9750fab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ff501a14e9750fab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ff501a14e9750fab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ff501a14e9750fab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ff501a14e9750fab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ff501a14e9750fab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ff501a14e9750fab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ff501a14e9750fab)]
    fn reference_ff501a14e9750fab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ff501a14e9750fab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d78563538a0c574f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D78563538A0C574F,
        GROUP_NAME,
        "count_rust_s_name_s_s_d78563538a0c574f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d78563538a0c574f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d78563538a0c574f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d78563538a0c574f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d78563538a0c574f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d78563538a0c574f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d78563538a0c574f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d78563538a0c574f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d78563538a0c574f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d78563538a0c574f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d78563538a0c574f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d78563538a0c574f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d78563538a0c574f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d78563538a0c574f)]
    fn rust_d78563538a0c574f(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d78563538a0c574f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d78563538a0c574f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D78563538A0C574F,
        GROUP_NAME,
        "count_rust_s_name_s_s_d78563538a0c574f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d78563538a0c574f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d78563538a0c574f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d78563538a0c574f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d78563538a0c574f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d78563538a0c574f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d78563538a0c574f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d78563538a0c574f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d78563538a0c574f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d78563538a0c574f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d78563538a0c574f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d78563538a0c574f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d78563538a0c574f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d78563538a0c574f)]
    fn reference_d78563538a0c574f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d78563538a0c574f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_437d7580bcb31f10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_437D7580BCB31F10,
        GROUP_NAME,
        "count_rust_v_d_d_auth_437d7580bcb31f10"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_437d7580bcb31f10)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_437d7580bcb31f10)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_437d7580bcb31f10)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_437d7580bcb31f10)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_437d7580bcb31f10)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_437d7580bcb31f10)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_437d7580bcb31f10)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_437d7580bcb31f10)]
    #[bench::space_run(args = (8usize), setup = setup_rust_437d7580bcb31f10)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_437d7580bcb31f10)]
    #[bench::alternating(args = (10usize), setup = setup_rust_437d7580bcb31f10)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_437d7580bcb31f10)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_437d7580bcb31f10)]
    fn rust_437d7580bcb31f10(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_437d7580bcb31f10"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_437d7580bcb31f10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_437D7580BCB31F10,
        GROUP_NAME,
        "count_rust_v_d_d_auth_437d7580bcb31f10"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_437d7580bcb31f10)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_437d7580bcb31f10)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_437d7580bcb31f10)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_437d7580bcb31f10)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_437d7580bcb31f10)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_437d7580bcb31f10)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_437d7580bcb31f10)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_437d7580bcb31f10)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_437d7580bcb31f10)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_437d7580bcb31f10)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_437d7580bcb31f10)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_437d7580bcb31f10)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_437d7580bcb31f10)]
    fn reference_437d7580bcb31f10(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_437d7580bcb31f10"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_197ac822bcf5b1c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_197AC822BCF5B1C7, GROUP_NAME, "count_rust_s_s_197ac822bcf5b1c7")]
    #[bench::empty(args = (0usize), setup = setup_rust_197ac822bcf5b1c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_197ac822bcf5b1c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_197ac822bcf5b1c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_197ac822bcf5b1c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_197ac822bcf5b1c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_197ac822bcf5b1c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_197ac822bcf5b1c7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_197ac822bcf5b1c7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_197ac822bcf5b1c7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_197ac822bcf5b1c7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_197ac822bcf5b1c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_197ac822bcf5b1c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_197ac822bcf5b1c7)]
    fn rust_197ac822bcf5b1c7(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_197ac822bcf5b1c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_197ac822bcf5b1c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_197AC822BCF5B1C7,
        GROUP_NAME,
        "count_rust_s_s_197ac822bcf5b1c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_197ac822bcf5b1c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_197ac822bcf5b1c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_197ac822bcf5b1c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_197ac822bcf5b1c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_197ac822bcf5b1c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_197ac822bcf5b1c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_197ac822bcf5b1c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_197ac822bcf5b1c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_197ac822bcf5b1c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_197ac822bcf5b1c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_197ac822bcf5b1c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_197ac822bcf5b1c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_197ac822bcf5b1c7)]
    fn reference_197ac822bcf5b1c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_197ac822bcf5b1c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2cebb7b913055fc8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2CEBB7B913055FC8,
        GROUP_NAME,
        "count_rust_s_w_v_d_2cebb7b913055fc8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2cebb7b913055fc8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2cebb7b913055fc8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2cebb7b913055fc8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2cebb7b913055fc8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2cebb7b913055fc8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2cebb7b913055fc8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2cebb7b913055fc8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2cebb7b913055fc8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2cebb7b913055fc8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2cebb7b913055fc8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2cebb7b913055fc8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2cebb7b913055fc8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2cebb7b913055fc8)]
    fn rust_2cebb7b913055fc8(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2cebb7b913055fc8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2cebb7b913055fc8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2CEBB7B913055FC8,
        GROUP_NAME,
        "count_rust_s_w_v_d_2cebb7b913055fc8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2cebb7b913055fc8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2cebb7b913055fc8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2cebb7b913055fc8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2cebb7b913055fc8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2cebb7b913055fc8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2cebb7b913055fc8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2cebb7b913055fc8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2cebb7b913055fc8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2cebb7b913055fc8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2cebb7b913055fc8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2cebb7b913055fc8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2cebb7b913055fc8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2cebb7b913055fc8)]
    fn reference_2cebb7b913055fc8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2cebb7b913055fc8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1985824720777c05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1985824720777C05,
        GROUP_NAME,
        "count_rust_w_d_w_d_1985824720777c05"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1985824720777c05)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1985824720777c05)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1985824720777c05)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1985824720777c05)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1985824720777c05)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1985824720777c05)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1985824720777c05)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1985824720777c05)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1985824720777c05)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1985824720777c05)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1985824720777c05)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1985824720777c05)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1985824720777c05)]
    fn rust_1985824720777c05(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1985824720777c05"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1985824720777c05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1985824720777C05,
        GROUP_NAME,
        "count_rust_w_d_w_d_1985824720777c05"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1985824720777c05)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1985824720777c05)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1985824720777c05)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1985824720777c05)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1985824720777c05)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1985824720777c05)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1985824720777c05)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1985824720777c05)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1985824720777c05)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1985824720777c05)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1985824720777c05)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1985824720777c05)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1985824720777c05)]
    fn reference_1985824720777c05(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1985824720777c05"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9c48aba8c295f4c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9C48ABA8C295F4C2,
        GROUP_NAME,
        "count_rust_i_d_d_mo_9c48aba8c295f4c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9c48aba8c295f4c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9c48aba8c295f4c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9c48aba8c295f4c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9c48aba8c295f4c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9c48aba8c295f4c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9c48aba8c295f4c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9c48aba8c295f4c2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9c48aba8c295f4c2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9c48aba8c295f4c2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9c48aba8c295f4c2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9c48aba8c295f4c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9c48aba8c295f4c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9c48aba8c295f4c2)]
    fn rust_9c48aba8c295f4c2(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9c48aba8c295f4c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9c48aba8c295f4c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9C48ABA8C295F4C2,
        GROUP_NAME,
        "count_rust_i_d_d_mo_9c48aba8c295f4c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9c48aba8c295f4c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9c48aba8c295f4c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9c48aba8c295f4c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9c48aba8c295f4c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9c48aba8c295f4c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9c48aba8c295f4c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9c48aba8c295f4c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9c48aba8c295f4c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9c48aba8c295f4c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9c48aba8c295f4c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9c48aba8c295f4c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9c48aba8c295f4c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9c48aba8c295f4c2)]
    fn reference_9c48aba8c295f4c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9c48aba8c295f4c2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_095c42b8350b112e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_095C42B8350B112E,
        GROUP_NAME,
        "count_rust_a_d_w_w_095c42b8350b112e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_095c42b8350b112e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_095c42b8350b112e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_095c42b8350b112e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_095c42b8350b112e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_095c42b8350b112e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_095c42b8350b112e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_095c42b8350b112e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_095c42b8350b112e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_095c42b8350b112e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_095c42b8350b112e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_095c42b8350b112e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_095c42b8350b112e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_095c42b8350b112e)]
    fn rust_095c42b8350b112e(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_095c42b8350b112e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_095c42b8350b112e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_095C42B8350B112E,
        GROUP_NAME,
        "count_rust_a_d_w_w_095c42b8350b112e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_095c42b8350b112e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_095c42b8350b112e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_095c42b8350b112e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_095c42b8350b112e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_095c42b8350b112e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_095c42b8350b112e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_095c42b8350b112e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_095c42b8350b112e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_095c42b8350b112e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_095c42b8350b112e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_095c42b8350b112e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_095c42b8350b112e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_095c42b8350b112e)]
    fn reference_095c42b8350b112e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_095c42b8350b112e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_13a4fc1915d53544(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_13A4FC1915D53544,
        GROUP_NAME,
        "count_rust_0_9a_za_z_13a4fc1915d53544"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_13a4fc1915d53544)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_13a4fc1915d53544)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_13a4fc1915d53544)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_13a4fc1915d53544)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_13a4fc1915d53544)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_13a4fc1915d53544)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_13a4fc1915d53544)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_13a4fc1915d53544)]
    #[bench::space_run(args = (8usize), setup = setup_rust_13a4fc1915d53544)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_13a4fc1915d53544)]
    #[bench::alternating(args = (10usize), setup = setup_rust_13a4fc1915d53544)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_13a4fc1915d53544)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_13a4fc1915d53544)]
    fn rust_13a4fc1915d53544(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_13a4fc1915d53544"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_13a4fc1915d53544(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_13A4FC1915D53544,
        GROUP_NAME,
        "count_rust_0_9a_za_z_13a4fc1915d53544"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_13a4fc1915d53544)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_13a4fc1915d53544)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_13a4fc1915d53544)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_13a4fc1915d53544)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_13a4fc1915d53544)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_13a4fc1915d53544)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_13a4fc1915d53544)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_13a4fc1915d53544)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_13a4fc1915d53544)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_13a4fc1915d53544)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_13a4fc1915d53544)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_13a4fc1915d53544)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_13a4fc1915d53544)]
    fn reference_13a4fc1915d53544(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_13a4fc1915d53544"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_279ffc8500e1f3f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_279FFC8500E1F3F8,
        GROUP_NAME,
        "count_rust_w_d_4_d_279ffc8500e1f3f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_279ffc8500e1f3f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_279ffc8500e1f3f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_279ffc8500e1f3f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_279ffc8500e1f3f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_279ffc8500e1f3f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_279ffc8500e1f3f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_279ffc8500e1f3f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_279ffc8500e1f3f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_279ffc8500e1f3f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_279ffc8500e1f3f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_279ffc8500e1f3f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_279ffc8500e1f3f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_279ffc8500e1f3f8)]
    fn rust_279ffc8500e1f3f8(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_279ffc8500e1f3f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_279ffc8500e1f3f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_279FFC8500E1F3F8,
        GROUP_NAME,
        "count_rust_w_d_4_d_279ffc8500e1f3f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_279ffc8500e1f3f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_279ffc8500e1f3f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_279ffc8500e1f3f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_279ffc8500e1f3f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_279ffc8500e1f3f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_279ffc8500e1f3f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_279ffc8500e1f3f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_279ffc8500e1f3f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_279ffc8500e1f3f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_279ffc8500e1f3f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_279ffc8500e1f3f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_279ffc8500e1f3f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_279ffc8500e1f3f8)]
    fn reference_279ffc8500e1f3f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_279ffc8500e1f3f8"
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
                criterion::BenchmarkId::new(RUST_0D5A61B34DCC6916.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0d5a61b34dcc6916(regime);
                    bencher.iter(|| rust_0d5a61b34dcc6916(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0D5A61B34DCC6916.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0d5a61b34dcc6916(regime);
                    bencher.iter(|| reference_0d5a61b34dcc6916(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EE2ABE22F7546D98.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ee2abe22f7546d98(regime);
                    bencher.iter(|| rust_ee2abe22f7546d98(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EE2ABE22F7546D98.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ee2abe22f7546d98(regime);
                    bencher.iter(|| reference_ee2abe22f7546d98(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4213EA10507DF0A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4213ea10507df0a1(regime);
                    bencher.iter(|| rust_4213ea10507df0a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4213EA10507DF0A1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4213ea10507df0a1(regime);
                    bencher.iter(|| reference_4213ea10507df0a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_681D4F7C3D8FBEF8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_681d4f7c3d8fbef8(regime);
                    bencher.iter(|| rust_681d4f7c3d8fbef8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_681D4F7C3D8FBEF8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_681d4f7c3d8fbef8(regime);
                    bencher.iter(|| reference_681d4f7c3d8fbef8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_06BD2782CAA3542A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_06bd2782caa3542a(regime);
                    bencher.iter(|| rust_06bd2782caa3542a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_06BD2782CAA3542A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_06bd2782caa3542a(regime);
                    bencher.iter(|| reference_06bd2782caa3542a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D3F9B4B29D782789.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d3f9b4b29d782789(regime);
                    bencher.iter(|| rust_d3f9b4b29d782789(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D3F9B4B29D782789.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d3f9b4b29d782789(regime);
                    bencher.iter(|| reference_d3f9b4b29d782789(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5BE445AEB2384DD4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5be445aeb2384dd4(regime);
                    bencher.iter(|| rust_5be445aeb2384dd4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5BE445AEB2384DD4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5be445aeb2384dd4(regime);
                    bencher.iter(|| reference_5be445aeb2384dd4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5A7EAD08F8257D35.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5a7ead08f8257d35(regime);
                    bencher.iter(|| rust_5a7ead08f8257d35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5A7EAD08F8257D35.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5a7ead08f8257d35(regime);
                    bencher.iter(|| reference_5a7ead08f8257d35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CEBFB01DDE9A63E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cebfb01dde9a63e8(regime);
                    bencher.iter(|| rust_cebfb01dde9a63e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CEBFB01DDE9A63E8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cebfb01dde9a63e8(regime);
                    bencher.iter(|| reference_cebfb01dde9a63e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F9197A268411E990.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f9197a268411e990(regime);
                    bencher.iter(|| rust_f9197a268411e990(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F9197A268411E990.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f9197a268411e990(regime);
                    bencher.iter(|| reference_f9197a268411e990(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_71B0F26EDA790149.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_71b0f26eda790149(regime);
                    bencher.iter(|| rust_71b0f26eda790149(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_71B0F26EDA790149.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_71b0f26eda790149(regime);
                    bencher.iter(|| reference_71b0f26eda790149(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7D36BE3F25B69CF2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7d36be3f25b69cf2(regime);
                    bencher.iter(|| rust_7d36be3f25b69cf2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7D36BE3F25B69CF2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7d36be3f25b69cf2(regime);
                    bencher.iter(|| reference_7d36be3f25b69cf2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_11966BE3044B1593.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_11966be3044b1593(regime);
                    bencher.iter(|| rust_11966be3044b1593(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_11966BE3044B1593.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_11966be3044b1593(regime);
                    bencher.iter(|| reference_11966be3044b1593(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1BA0FD9F02F4483F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1ba0fd9f02f4483f(regime);
                    bencher.iter(|| rust_1ba0fd9f02f4483f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1BA0FD9F02F4483F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1ba0fd9f02f4483f(regime);
                    bencher.iter(|| reference_1ba0fd9f02f4483f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_12029C15C3208505.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_12029c15c3208505(regime);
                    bencher.iter(|| rust_12029c15c3208505(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_12029C15C3208505.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_12029c15c3208505(regime);
                    bencher.iter(|| reference_12029c15c3208505(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8382547BB3122D4A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8382547bb3122d4a(regime);
                    bencher.iter(|| rust_8382547bb3122d4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8382547BB3122D4A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8382547bb3122d4a(regime);
                    bencher.iter(|| reference_8382547bb3122d4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A208E074D5B83B8A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a208e074d5b83b8a(regime);
                    bencher.iter(|| rust_a208e074d5b83b8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A208E074D5B83B8A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a208e074d5b83b8a(regime);
                    bencher.iter(|| reference_a208e074d5b83b8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7D01F480D13DEE5A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7d01f480d13dee5a(regime);
                    bencher.iter(|| rust_7d01f480d13dee5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7D01F480D13DEE5A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7d01f480d13dee5a(regime);
                    bencher.iter(|| reference_7d01f480d13dee5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_71CB56D5FCFBA19A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_71cb56d5fcfba19a(regime);
                    bencher.iter(|| rust_71cb56d5fcfba19a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_71CB56D5FCFBA19A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_71cb56d5fcfba19a(regime);
                    bencher.iter(|| reference_71cb56d5fcfba19a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7D314CD3B4A73DED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7d314cd3b4a73ded(regime);
                    bencher.iter(|| rust_7d314cd3b4a73ded(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7D314CD3B4A73DED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7d314cd3b4a73ded(regime);
                    bencher.iter(|| reference_7d314cd3b4a73ded(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5BB6D5A31E815FF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5bb6d5a31e815ff7(regime);
                    bencher.iter(|| native_5bb6d5a31e815ff7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5BB6D5A31E815FF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5bb6d5a31e815ff7(regime);
                    bencher.iter(|| rust_5bb6d5a31e815ff7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5BB6D5A31E815FF7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5bb6d5a31e815ff7(regime);
                    bencher.iter(|| reference_5bb6d5a31e815ff7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8601319055F2674F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8601319055f2674f(regime);
                    bencher.iter(|| rust_8601319055f2674f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8601319055F2674F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8601319055f2674f(regime);
                    bencher.iter(|| reference_8601319055f2674f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FF501A14E9750FAB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ff501a14e9750fab(regime);
                    bencher.iter(|| rust_ff501a14e9750fab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FF501A14E9750FAB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ff501a14e9750fab(regime);
                    bencher.iter(|| reference_ff501a14e9750fab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D78563538A0C574F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d78563538a0c574f(regime);
                    bencher.iter(|| rust_d78563538a0c574f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D78563538A0C574F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d78563538a0c574f(regime);
                    bencher.iter(|| reference_d78563538a0c574f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_437D7580BCB31F10.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_437d7580bcb31f10(regime);
                    bencher.iter(|| rust_437d7580bcb31f10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_437D7580BCB31F10.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_437d7580bcb31f10(regime);
                    bencher.iter(|| reference_437d7580bcb31f10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_197AC822BCF5B1C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_197ac822bcf5b1c7(regime);
                    bencher.iter(|| rust_197ac822bcf5b1c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_197AC822BCF5B1C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_197ac822bcf5b1c7(regime);
                    bencher.iter(|| reference_197ac822bcf5b1c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2CEBB7B913055FC8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2cebb7b913055fc8(regime);
                    bencher.iter(|| rust_2cebb7b913055fc8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2CEBB7B913055FC8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2cebb7b913055fc8(regime);
                    bencher.iter(|| reference_2cebb7b913055fc8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1985824720777C05.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1985824720777c05(regime);
                    bencher.iter(|| rust_1985824720777c05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1985824720777C05.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1985824720777c05(regime);
                    bencher.iter(|| reference_1985824720777c05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9C48ABA8C295F4C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9c48aba8c295f4c2(regime);
                    bencher.iter(|| rust_9c48aba8c295f4c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9C48ABA8C295F4C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9c48aba8c295f4c2(regime);
                    bencher.iter(|| reference_9c48aba8c295f4c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_095C42B8350B112E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_095c42b8350b112e(regime);
                    bencher.iter(|| rust_095c42b8350b112e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_095C42B8350B112E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_095c42b8350b112e(regime);
                    bencher.iter(|| reference_095c42b8350b112e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_13A4FC1915D53544.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_13a4fc1915d53544(regime);
                    bencher.iter(|| rust_13a4fc1915d53544(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_13A4FC1915D53544.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_13a4fc1915d53544(regime);
                    bencher.iter(|| reference_13a4fc1915d53544(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_279FFC8500E1F3F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_279ffc8500e1f3f8(regime);
                    bencher.iter(|| rust_279ffc8500e1f3f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_279FFC8500E1F3F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_279ffc8500e1f3f8(regime);
                    bencher.iter(|| reference_279ffc8500e1f3f8(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_0D5A61B34DCC6916 , REFERENCE_0D5A61B34DCC6916 , RUST_EE2ABE22F7546D98 , REFERENCE_EE2ABE22F7546D98 , RUST_4213EA10507DF0A1 , REFERENCE_4213EA10507DF0A1 , RUST_681D4F7C3D8FBEF8 , REFERENCE_681D4F7C3D8FBEF8 , RUST_06BD2782CAA3542A , REFERENCE_06BD2782CAA3542A , RUST_D3F9B4B29D782789 , REFERENCE_D3F9B4B29D782789 , RUST_5BE445AEB2384DD4 , REFERENCE_5BE445AEB2384DD4 , RUST_5A7EAD08F8257D35 , REFERENCE_5A7EAD08F8257D35 , RUST_CEBFB01DDE9A63E8 , REFERENCE_CEBFB01DDE9A63E8 , RUST_F9197A268411E990 , REFERENCE_F9197A268411E990 , RUST_71B0F26EDA790149 , REFERENCE_71B0F26EDA790149 , RUST_7D36BE3F25B69CF2 , REFERENCE_7D36BE3F25B69CF2 , RUST_11966BE3044B1593 , REFERENCE_11966BE3044B1593 , RUST_1BA0FD9F02F4483F , REFERENCE_1BA0FD9F02F4483F , RUST_12029C15C3208505 , REFERENCE_12029C15C3208505 , RUST_8382547BB3122D4A , REFERENCE_8382547BB3122D4A , RUST_A208E074D5B83B8A , REFERENCE_A208E074D5B83B8A , RUST_7D01F480D13DEE5A , REFERENCE_7D01F480D13DEE5A , RUST_71CB56D5FCFBA19A , REFERENCE_71CB56D5FCFBA19A , RUST_7D314CD3B4A73DED , REFERENCE_7D314CD3B4A73DED , NATIVE_5BB6D5A31E815FF7 , RUST_5BB6D5A31E815FF7 , REFERENCE_5BB6D5A31E815FF7 , RUST_8601319055F2674F , REFERENCE_8601319055F2674F , RUST_FF501A14E9750FAB , REFERENCE_FF501A14E9750FAB , RUST_D78563538A0C574F , REFERENCE_D78563538A0C574F , RUST_437D7580BCB31F10 , REFERENCE_437D7580BCB31F10 , RUST_197AC822BCF5B1C7 , REFERENCE_197AC822BCF5B1C7 , RUST_2CEBB7B913055FC8 , REFERENCE_2CEBB7B913055FC8 , RUST_1985824720777C05 , REFERENCE_1985824720777C05 , RUST_9C48ABA8C295F4C2 , REFERENCE_9C48ABA8C295F4C2 , RUST_095C42B8350B112E , REFERENCE_095C42B8350B112E , RUST_13A4FC1915D53544 , REFERENCE_13A4FC1915D53544 , RUST_279FFC8500E1F3F8 , REFERENCE_279FFC8500E1F3F8] , } , } ,);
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
