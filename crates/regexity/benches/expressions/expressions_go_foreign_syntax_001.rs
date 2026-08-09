//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_foreign_syntax_001";
regexity::regex!(Native0, "\\b(- ?([^-]+(?:-={[^-]+-?$)?))$", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native1, "\\w[\\w-.]+\\w", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native3,
    "^([\\pL\\pN-]+\\.)+[\\pL\\pN-]+\\/[\\pL\\pN-/]+$",
    dialect = Go
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "^(\\+{(-?[0-9]+|n)})?([+-][0-9]+)*(-?/[1-9][0-9]*)?$",
    dialect = Go
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "^\\Q{{\\E[a-zA-Z]+\\Q}}/\\E", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "^\\\\\\\\\\?\\\\Volume{[a-z0-9-]+}\\\\?$",
    dialect = Go
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native7, "^\\w(([\\w-.]+)?\\w)?$", dialect = Go);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "^identity/oidc/provider/\\w(([\\w-.]+)?\\w)?/userinfo$",
    dialect = Go
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native10, "^{SSHA(256|512)?}.*", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Native11, "^{{(BaseURL|RootURL)}}:(\\d+)", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "^{{-?\\s*define", dialect = Go);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "framework.ConformanceIt\\(.*, func\\(\\) {$",
    dialect = Go
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "User@Host: ([^\\[]+|\\[[^[]+\\]).*?@ (\\S*) \\[(.*)\\]",
    dialect = Go
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "spec\\.(?:initContainers|containers|ephemeralContainers){(.+)}",
    dialect = Go
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Native16,
    "tests\\/([^\\/]+)\\/([^\\/]+)\\/([^:]+)::([^[]+)\\[fork_([^-\\]]+)-[^-]+-(.+)\\]",
    dialect = Go
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Native17, "{%\\s*endhighlight\\s*%}", dialect = Go);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Native18, "{%\\s*highlight\\s*(.*?)\\s*%}", dialect = Go);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Native19, "{%\\s+img\\s*(.*?)\\s*%}", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Native20,
    "{%\\s+img\\s*(\\p{L}*)\\s+([\\S]*/[\\S]+)\\s+(\\d*)\\s*(\\d*)\\s*(.*?)\\s*%}",
    dialect = Go
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Native21, "{(\\w+)}", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Native22, "{[0-9,-.]+}|{n}", dialect = Go);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Native23, "{err\\.([\\w-\\.]*)}", dialect = Go);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Native24, "{re\\.([\\w-\\.]*)}", dialect = Go);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Native25, "{rp\\.([\\w-\\.]*)}", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Native26, "{resp\\.([\\w-\\.]*)}", dialect = Go);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Native27, "{vars\\.([\\w-]*)}", dialect = Go);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Native28, "{header\\.([\\w-]*)}", dialect = Go);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Native29, "{cookie\\.([\\w-]*)}", dialect = Go);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Native30, "{query\\.([\\w-]*)}", dialect = Go);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Native31, "{labels\\.([\\w-]*)}", dialect = Go);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 15914usize,
        id: "575892d37b875b55",
        pattern: "\\b(- ?([^-]+(?:-={[^-]+-?$)?))$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Xe/x/blob/f93457850bd91d7c0a47d061363242c82f014758/web/parsetorrentname/patterns.go#L36",
        dialect: "go",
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
            "regex parse error:\n    \\b(- ?([^-]+(?:-={[^-]+-?$)?))$\n                      ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 8395usize,
        id: "fad9b2127f45dfda",
        pattern: "\\w[\\w-.]+\\w",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/vault/token_store.go",
        dialect: "go",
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
            "regex parse error:\n    \\w[\\w-.]+\\w\n       ^^\nerror: invalid range boundary, must be a literal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 9516usize,
        id: "5dfad06c442c27a5",
        pattern: "^(?s:",
        engine: "Go regexp (RE2)",
        url: "https://github.com/prometheus/prometheus/blob/439e705d3585fe6cdb0186ce1fb46130c08c5a1b/model/labels/regexp.go",
        dialect: "go",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 5: expected ')'"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some("regex parse error:\n    ^(?s:\n     ^\nerror: unclosed group"),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 9728usize,
        id: "fb02e14c387fbf55",
        pattern: "^([\\pL\\pN-]+\\.)+[\\pL\\pN-]+\\/[\\pL\\pN-/]+$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tailscale/tailscale/blob/af4b7b03633a5fe06e6fc274e27fc369007a0e66/cmd/tailscale/cli/serve_v2.go",
        dialect: "go",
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
            "regex parse error:\n    ^([\\pL\\pN-]+\\.)+[\\pL\\pN-]+\\/[\\pL\\pN-/]+$\n                                    ^^^\nerror: invalid range boundary, must be a literal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 9891usize,
        id: "332a5a4803c63f22",
        pattern: "^(\\+{(-?[0-9]+|n)})?([+-][0-9]+)*(-?/[1-9][0-9]*)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/junegunn/fzf/blob/f7ae439ff5b2f8298716d39783a546db793b0625/src/options.go",
        dialect: "go",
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
            "regex parse error:\n    ^(\\+{(-?[0-9]+|n)})?([+-][0-9]+)*(-?/[1-9][0-9]*)?$\n         ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 11868usize,
        id: "f854eda962c79749",
        pattern: "^\\Q{{\\E[a-zA-Z]+\\Q}}/\\E",
        engine: "Go regexp (RE2)",
        url: "https://github.com/projectdiscovery/nuclei/blob/84b464e6bdc2e9e964d4be19b1a603b2483f79fb/pkg/protocols/utils/http/requtils.go",
        dialect: "go",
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
            "regex parse error:\n    ^\\Q{{\\E[a-zA-Z]+\\Q}}/\\E\n     ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 16313usize,
        id: "cb34a74547ef8c1f",
        pattern: "^\\\\\\\\\\?\\\\Volume{[a-z0-9-]+}\\\\?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/akhilerm/containerd-test/blob/e366facb876598d783e07ba6baa2b61e62e6808c/sys/filesys_windows.go#L34",
        dialect: "go",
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
            "regex parse error:\n    ^\\\\\\\\\\?\\\\Volume{[a-z0-9-]+}\\\\?$\n                    ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 12295usize,
        id: "7e8e7f9becd3bf76",
        pattern: "^\\w(([\\w-.]+)?\\w)?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/sdk/framework/field_data.go",
        dialect: "go",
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
            "regex parse error:\n    ^\\w(([\\w-.]+)?\\w)?$\n          ^^\nerror: invalid range boundary, must be a literal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 12670usize,
        id: "37f2d38d5a145d0b",
        pattern: "^identity/oidc/provider/\\w(([\\w-.]+)?\\w)?/userinfo$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/http/handler.go",
        dialect: "go",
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
            "regex parse error:\n    ^identity/oidc/provider/\\w(([\\w-.]+)?\\w)?/userinfo$\n                                 ^^\nerror: invalid range boundary, must be a literal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 12957usize,
        id: "eb0de14b114c4988",
        pattern: "^www\\.[-a-zA-Z0-9@:%._\\+~#=]{2,256}\\.[a-z]{2,6}((?:/|[#?])[-a-zA-Z0-9@:%_\\+.~#!?&//=\\(\\);,'\">\\^{}\\[\\]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/markup/common/common.go",
        dialect: "go",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 101: unterminated character class"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^www\\.[-a-zA-Z0-9@:%._\\+~#=]{2,256}\\.[a-z]{2,6}((?:/|[#?])[-a-zA-Z0-9@:%_\\+.~#!?&//=\\(\\);,'\">\\^{}\\[\\]\n                                                              ^^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 12963usize,
        id: "f1c5a89be6057f29",
        pattern: "^{SSHA(256|512)?}.*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ory/kratos/blob/b86338da04a040247a07f46100a86dcfb3875909/hash/hash_comparator.go",
        dialect: "go",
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
            "regex parse error:\n    ^{SSHA(256|512)?}.*\n      ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 12964usize,
        id: "cbb293e38dc39dab",
        pattern: "^{{(BaseURL|RootURL)}}:(\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/projectdiscovery/nuclei/blob/84b464e6bdc2e9e964d4be19b1a603b2483f79fb/pkg/protocols/utils/http/requtils.go",
        dialect: "go",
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
            "regex parse error:\n    ^{{(BaseURL|RootURL)}}:(\\d+)\n      ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 12965usize,
        id: "81c1327fff79e473",
        pattern: "^{{-?\\s*define",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/tpl/tplimpl/templates.go",
        dialect: "go",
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
            "regex parse error:\n    ^{{-?\\s*define\n      ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 13300usize,
        id: "4fbd3d22c1a5b49f",
        pattern: "framework.ConformanceIt\\(.*, func\\(\\) {$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/hack/conformance/check_conformance_test_requirements.go",
        dialect: "go",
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
            "regex parse error:\n    framework.ConformanceIt\\(.*, func\\(\\) {$\n                                           ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 16563usize,
        id: "33e07a3214a28b0d",
        pattern: "User@Host: ([^\\[]+|\\[[^[]+\\]).*?@ (\\S*) \\[(.*)\\]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/TencentBlueKing/blueking-dbm/blob/7d0aa32bbc1512879f81e6166edcfcf540495fb7/dbm-services/common/db-event-consumer/pkg/model/mysql_slow_log_extractor.go#L22",
        dialect: "go",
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
            "regex parse error:\n    User@Host: ([^\\[]+|\\[[^[]+\\]).*?@ (\\S*) \\[(.*)\\]\n                           ^^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 13750usize,
        id: "9638e88d9566652f",
        pattern: "spec\\.(?:initContainers|containers|ephemeralContainers){(.+)}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/staging/src/k8s.io/kubectl/pkg/cmd/logs/logs.go",
        dialect: "go",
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
            "regex parse error:\n    spec\\.(?:initContainers|containers|ephemeralContainers){(.+)}\n                                                            ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 13806usize,
        id: "e53a958434f04d73",
        pattern: "tests\\/([^\\/]+)\\/([^\\/]+)\\/([^:]+)::([^[]+)\\[fork_([^-\\]]+)-[^-]+-(.+)\\]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ethereum/go-ethereum/blob/af7c0fd8ee09de71b1034dbe6d1112556b49b59f/cmd/evm/eest.go",
        dialect: "go",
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
            "regex parse error:\n    tests\\/([^\\/]+)\\/([^\\/]+)\\/([^:]+)::([^[]+)\\[fork_([^-\\]]+)-[^-]+-(.+)\\]\n                                                                    ^^^\nerror: invalid character class range, the start must be <= the end",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 13935usize,
        id: "307a9d227e1d5d08",
        pattern: "{%\\s*endhighlight\\s*%}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/commands/import.go",
        dialect: "go",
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
            "regex parse error:\n    {%\\s*endhighlight\\s*%}\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 13936usize,
        id: "0ca67d158f060b5c",
        pattern: "{%\\s*highlight\\s*(.*?)\\s*%}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/commands/import.go",
        dialect: "go",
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
            "regex parse error:\n    {%\\s*highlight\\s*(.*?)\\s*%}\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 13937usize,
        id: "08914ffefcc8041a",
        pattern: "{%\\s+img\\s*(.*?)\\s*%}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/commands/import.go",
        dialect: "go",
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
            "regex parse error:\n    {%\\s+img\\s*(.*?)\\s*%}\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 13938usize,
        id: "867775ce484e3b0c",
        pattern: "{%\\s+img\\s*(\\p{L}*)\\s+([\\S]*/[\\S]+)\\s+(\\d*)\\s*(\\d*)\\s*(.*?)\\s*%}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/commands/import.go",
        dialect: "go",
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
            "regex parse error:\n    {%\\s+img\\s*(\\p{L}*)\\s+([\\S]*/[\\S]+)\\s+(\\d*)\\s*(\\d*)\\s*(.*?)\\s*%}\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 13942usize,
        id: "184dd4e950214c02",
        pattern: "{(\\w+)}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/vault/blob/8bce1fbde9b512fecc259ea7ba5bcbcfd6097d40/sdk/framework/openapi.go",
        dialect: "go",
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
            "regex parse error:\n    {(\\w+)}\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 22usize,
        index: 13943usize,
        id: "86cd551035dfb541",
        pattern: "{[0-9,-.]+}|{n}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/junegunn/fzf/blob/f7ae439ff5b2f8298716d39783a546db793b0625/src/options.go",
        dialect: "go",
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
            "regex parse error:\n    {[0-9,-.]+}|{n}\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 23usize,
        index: 13949usize,
        id: "4b8620de8cff400d",
        pattern: "{err\\.([\\w-\\.]*)}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/caddyserver/caddy/blob/d6637934e866e34f5676210f8a409b139098f954/caddyconfig/httpcaddyfile/shorthands.go",
        dialect: "go",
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
            "regex parse error:\n    {err\\.([\\w-\\.]*)}\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 24usize,
        index: 13957usize,
        id: "4f0694403e2793bf",
        pattern: "{re\\.([\\w-\\.]*)}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/caddyserver/caddy/blob/d6637934e866e34f5676210f8a409b139098f954/caddyconfig/httpcaddyfile/shorthands.go",
        dialect: "go",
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
            "regex parse error:\n    {re\\.([\\w-\\.]*)}\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 25usize,
        index: 13959usize,
        id: "52692d96d3eb2432",
        pattern: "{rp\\.([\\w-\\.]*)}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/caddyserver/caddy/blob/d6637934e866e34f5676210f8a409b139098f954/caddyconfig/httpcaddyfile/shorthands.go",
        dialect: "go",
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
            "regex parse error:\n    {rp\\.([\\w-\\.]*)}\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 26usize,
        index: 13958usize,
        id: "e15894716bacf67e",
        pattern: "{resp\\.([\\w-\\.]*)}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/caddyserver/caddy/blob/d6637934e866e34f5676210f8a409b139098f954/caddyconfig/httpcaddyfile/shorthands.go",
        dialect: "go",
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
            "regex parse error:\n    {resp\\.([\\w-\\.]*)}\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 27usize,
        index: 13960usize,
        id: "14f1b80bfec66f48",
        pattern: "{vars\\.([\\w-]*)}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/caddyserver/caddy/blob/d6637934e866e34f5676210f8a409b139098f954/caddyconfig/httpcaddyfile/shorthands.go",
        dialect: "go",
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
            "regex parse error:\n    {vars\\.([\\w-]*)}\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 28usize,
        index: 13952usize,
        id: "2587ddaedc806409",
        pattern: "{header\\.([\\w-]*)}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/caddyserver/caddy/blob/d6637934e866e34f5676210f8a409b139098f954/caddyconfig/httpcaddyfile/shorthands.go",
        dialect: "go",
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
            "regex parse error:\n    {header\\.([\\w-]*)}\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 29usize,
        index: 13948usize,
        id: "5a375441b4802c24",
        pattern: "{cookie\\.([\\w-]*)}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/caddyserver/caddy/blob/d6637934e866e34f5676210f8a409b139098f954/caddyconfig/httpcaddyfile/shorthands.go",
        dialect: "go",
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
            "regex parse error:\n    {cookie\\.([\\w-]*)}\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 30usize,
        index: 13956usize,
        id: "74c3f0a6a5460d0e",
        pattern: "{query\\.([\\w-]*)}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/caddyserver/caddy/blob/d6637934e866e34f5676210f8a409b139098f954/caddyconfig/httpcaddyfile/shorthands.go",
        dialect: "go",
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
            "regex parse error:\n    {query\\.([\\w-]*)}\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 31usize,
        index: 13954usize,
        id: "b18c7b5c4f04ef93",
        pattern: "{labels\\.([\\w-]*)}",
        engine: "Go regexp (RE2)",
        url: "https://github.com/caddyserver/caddy/blob/d6637934e866e34f5676210f8a409b139098f954/caddyconfig/httpcaddyfile/shorthands.go",
        dialect: "go",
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
            "regex parse error:\n    {labels\\.([\\w-]*)}\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_575892d37b875b55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_575892D37B875B55, GROUP_NAME, "count_go_b_575892d37b875b55")]
    #[bench::empty(args = (0usize), setup = setup_native_575892d37b875b55)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_575892d37b875b55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_575892d37b875b55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_575892d37b875b55)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_575892d37b875b55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_575892d37b875b55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_575892d37b875b55)]
    #[bench::zero_run(args = (7usize), setup = setup_native_575892d37b875b55)]
    #[bench::space_run(args = (8usize), setup = setup_native_575892d37b875b55)]
    #[bench::newline_run(args = (9usize), setup = setup_native_575892d37b875b55)]
    #[bench::alternating(args = (10usize), setup = setup_native_575892d37b875b55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_575892d37b875b55)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_575892d37b875b55)]
    fn native_575892d37b875b55(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_575892d37b875b55"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fad9b2127f45dfda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_FAD9B2127F45DFDA, GROUP_NAME, "count_go_w_w_w_fad9b2127f45dfda")]
    #[bench::empty(args = (0usize), setup = setup_native_fad9b2127f45dfda)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fad9b2127f45dfda)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fad9b2127f45dfda)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fad9b2127f45dfda)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fad9b2127f45dfda)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fad9b2127f45dfda)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fad9b2127f45dfda)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fad9b2127f45dfda)]
    #[bench::space_run(args = (8usize), setup = setup_native_fad9b2127f45dfda)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fad9b2127f45dfda)]
    #[bench::alternating(args = (10usize), setup = setup_native_fad9b2127f45dfda)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fad9b2127f45dfda)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fad9b2127f45dfda)]
    fn native_fad9b2127f45dfda(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fad9b2127f45dfda"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fb02e14c387fbf55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FB02E14C387FBF55,
        GROUP_NAME,
        "count_go_pl_pn_pl_pn_fb02e14c387fbf55"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fb02e14c387fbf55)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fb02e14c387fbf55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fb02e14c387fbf55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fb02e14c387fbf55)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fb02e14c387fbf55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fb02e14c387fbf55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fb02e14c387fbf55)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fb02e14c387fbf55)]
    #[bench::space_run(args = (8usize), setup = setup_native_fb02e14c387fbf55)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fb02e14c387fbf55)]
    #[bench::alternating(args = (10usize), setup = setup_native_fb02e14c387fbf55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fb02e14c387fbf55)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fb02e14c387fbf55)]
    fn native_fb02e14c387fbf55(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fb02e14c387fbf55"
        );
        std::hint::black_box(result)
    }
    fn setup_native_332a5a4803c63f22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_332A5A4803C63F22,
        GROUP_NAME,
        "count_go_0_9_n_0_332a5a4803c63f22"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_332a5a4803c63f22)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_332a5a4803c63f22)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_332a5a4803c63f22)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_332a5a4803c63f22)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_332a5a4803c63f22)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_332a5a4803c63f22)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_332a5a4803c63f22)]
    #[bench::zero_run(args = (7usize), setup = setup_native_332a5a4803c63f22)]
    #[bench::space_run(args = (8usize), setup = setup_native_332a5a4803c63f22)]
    #[bench::newline_run(args = (9usize), setup = setup_native_332a5a4803c63f22)]
    #[bench::alternating(args = (10usize), setup = setup_native_332a5a4803c63f22)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_332a5a4803c63f22)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_332a5a4803c63f22)]
    fn native_332a5a4803c63f22(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_332a5a4803c63f22"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f854eda962c79749(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F854EDA962C79749,
        GROUP_NAME,
        "count_go_q_e_a_za_f854eda962c79749"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f854eda962c79749)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f854eda962c79749)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f854eda962c79749)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f854eda962c79749)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f854eda962c79749)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f854eda962c79749)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f854eda962c79749)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f854eda962c79749)]
    #[bench::space_run(args = (8usize), setup = setup_native_f854eda962c79749)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f854eda962c79749)]
    #[bench::alternating(args = (10usize), setup = setup_native_f854eda962c79749)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f854eda962c79749)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f854eda962c79749)]
    fn native_f854eda962c79749(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f854eda962c79749"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cb34a74547ef8c1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CB34A74547EF8C1F,
        GROUP_NAME,
        "count_go_volume_a_z0_9_cb34a74547ef8c1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cb34a74547ef8c1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cb34a74547ef8c1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cb34a74547ef8c1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cb34a74547ef8c1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cb34a74547ef8c1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cb34a74547ef8c1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cb34a74547ef8c1f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cb34a74547ef8c1f)]
    #[bench::space_run(args = (8usize), setup = setup_native_cb34a74547ef8c1f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cb34a74547ef8c1f)]
    #[bench::alternating(args = (10usize), setup = setup_native_cb34a74547ef8c1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cb34a74547ef8c1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cb34a74547ef8c1f)]
    fn native_cb34a74547ef8c1f(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cb34a74547ef8c1f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7e8e7f9becd3bf76(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_7E8E7F9BECD3BF76, GROUP_NAME, "count_go_w_w_w_7e8e7f9becd3bf76")]
    #[bench::empty(args = (0usize), setup = setup_native_7e8e7f9becd3bf76)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7e8e7f9becd3bf76)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7e8e7f9becd3bf76)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7e8e7f9becd3bf76)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7e8e7f9becd3bf76)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7e8e7f9becd3bf76)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7e8e7f9becd3bf76)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7e8e7f9becd3bf76)]
    #[bench::space_run(args = (8usize), setup = setup_native_7e8e7f9becd3bf76)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7e8e7f9becd3bf76)]
    #[bench::alternating(args = (10usize), setup = setup_native_7e8e7f9becd3bf76)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7e8e7f9becd3bf76)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7e8e7f9becd3bf76)]
    fn native_7e8e7f9becd3bf76(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7e8e7f9becd3bf76"
        );
        std::hint::black_box(result)
    }
    fn setup_native_37f2d38d5a145d0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_37F2D38D5A145D0B,
        GROUP_NAME,
        "count_go_identity_oidc_provider_w_37f2d38d5a145d0b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_37f2d38d5a145d0b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_37f2d38d5a145d0b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_37f2d38d5a145d0b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_37f2d38d5a145d0b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_37f2d38d5a145d0b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_37f2d38d5a145d0b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_37f2d38d5a145d0b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_37f2d38d5a145d0b)]
    #[bench::space_run(args = (8usize), setup = setup_native_37f2d38d5a145d0b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_37f2d38d5a145d0b)]
    #[bench::alternating(args = (10usize), setup = setup_native_37f2d38d5a145d0b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_37f2d38d5a145d0b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_37f2d38d5a145d0b)]
    fn native_37f2d38d5a145d0b(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_37f2d38d5a145d0b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f1c5a89be6057f29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F1C5A89BE6057F29,
        GROUP_NAME,
        "count_go_ssha_256_512_f1c5a89be6057f29"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f1c5a89be6057f29)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f1c5a89be6057f29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f1c5a89be6057f29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f1c5a89be6057f29)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f1c5a89be6057f29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f1c5a89be6057f29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f1c5a89be6057f29)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f1c5a89be6057f29)]
    #[bench::space_run(args = (8usize), setup = setup_native_f1c5a89be6057f29)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f1c5a89be6057f29)]
    #[bench::alternating(args = (10usize), setup = setup_native_f1c5a89be6057f29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f1c5a89be6057f29)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f1c5a89be6057f29)]
    fn native_f1c5a89be6057f29(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f1c5a89be6057f29"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cbb293e38dc39dab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CBB293E38DC39DAB,
        GROUP_NAME,
        "count_go_baseurl_rooturl_d_cbb293e38dc39dab"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cbb293e38dc39dab)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cbb293e38dc39dab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cbb293e38dc39dab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cbb293e38dc39dab)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cbb293e38dc39dab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cbb293e38dc39dab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cbb293e38dc39dab)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cbb293e38dc39dab)]
    #[bench::space_run(args = (8usize), setup = setup_native_cbb293e38dc39dab)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cbb293e38dc39dab)]
    #[bench::alternating(args = (10usize), setup = setup_native_cbb293e38dc39dab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cbb293e38dc39dab)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cbb293e38dc39dab)]
    fn native_cbb293e38dc39dab(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cbb293e38dc39dab"
        );
        std::hint::black_box(result)
    }
    fn setup_native_81c1327fff79e473(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_81C1327FFF79E473,
        GROUP_NAME,
        "count_go_s_define_81c1327fff79e473"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_81c1327fff79e473)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_81c1327fff79e473)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_81c1327fff79e473)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_81c1327fff79e473)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_81c1327fff79e473)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_81c1327fff79e473)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_81c1327fff79e473)]
    #[bench::zero_run(args = (7usize), setup = setup_native_81c1327fff79e473)]
    #[bench::space_run(args = (8usize), setup = setup_native_81c1327fff79e473)]
    #[bench::newline_run(args = (9usize), setup = setup_native_81c1327fff79e473)]
    #[bench::alternating(args = (10usize), setup = setup_native_81c1327fff79e473)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_81c1327fff79e473)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_81c1327fff79e473)]
    fn native_81c1327fff79e473(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_81c1327fff79e473"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4fbd3d22c1a5b49f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4FBD3D22C1A5B49F,
        GROUP_NAME,
        "count_go_framework_conformanceit_func_4fbd3d22c1a5b49f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4fbd3d22c1a5b49f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4fbd3d22c1a5b49f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4fbd3d22c1a5b49f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4fbd3d22c1a5b49f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4fbd3d22c1a5b49f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4fbd3d22c1a5b49f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4fbd3d22c1a5b49f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4fbd3d22c1a5b49f)]
    #[bench::space_run(args = (8usize), setup = setup_native_4fbd3d22c1a5b49f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4fbd3d22c1a5b49f)]
    #[bench::alternating(args = (10usize), setup = setup_native_4fbd3d22c1a5b49f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4fbd3d22c1a5b49f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4fbd3d22c1a5b49f)]
    fn native_4fbd3d22c1a5b49f(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4fbd3d22c1a5b49f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_33e07a3214a28b0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_33E07A3214A28B0D,
        GROUP_NAME,
        "count_go_user_host_s_33e07a3214a28b0d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_33e07a3214a28b0d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_33e07a3214a28b0d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_33e07a3214a28b0d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_33e07a3214a28b0d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_33e07a3214a28b0d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_33e07a3214a28b0d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_33e07a3214a28b0d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_33e07a3214a28b0d)]
    #[bench::space_run(args = (8usize), setup = setup_native_33e07a3214a28b0d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_33e07a3214a28b0d)]
    #[bench::alternating(args = (10usize), setup = setup_native_33e07a3214a28b0d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_33e07a3214a28b0d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_33e07a3214a28b0d)]
    fn native_33e07a3214a28b0d(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_33e07a3214a28b0d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9638e88d9566652f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9638E88D9566652F,
        GROUP_NAME,
        "count_go_spec_initcontainers_containe_9638e88d9566652f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9638e88d9566652f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9638e88d9566652f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9638e88d9566652f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9638e88d9566652f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9638e88d9566652f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9638e88d9566652f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9638e88d9566652f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9638e88d9566652f)]
    #[bench::space_run(args = (8usize), setup = setup_native_9638e88d9566652f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9638e88d9566652f)]
    #[bench::alternating(args = (10usize), setup = setup_native_9638e88d9566652f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9638e88d9566652f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9638e88d9566652f)]
    fn native_9638e88d9566652f(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9638e88d9566652f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e53a958434f04d73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E53A958434F04D73,
        GROUP_NAME,
        "count_go_tests_fork_e53a958434f04d73"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e53a958434f04d73)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e53a958434f04d73)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e53a958434f04d73)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e53a958434f04d73)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e53a958434f04d73)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e53a958434f04d73)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e53a958434f04d73)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e53a958434f04d73)]
    #[bench::space_run(args = (8usize), setup = setup_native_e53a958434f04d73)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e53a958434f04d73)]
    #[bench::alternating(args = (10usize), setup = setup_native_e53a958434f04d73)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e53a958434f04d73)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e53a958434f04d73)]
    fn native_e53a958434f04d73(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e53a958434f04d73"
        );
        std::hint::black_box(result)
    }
    fn setup_native_307a9d227e1d5d08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_307A9D227E1D5D08,
        GROUP_NAME,
        "count_go_s_endhighlight_s_307a9d227e1d5d08"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_307a9d227e1d5d08)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_307a9d227e1d5d08)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_307a9d227e1d5d08)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_307a9d227e1d5d08)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_307a9d227e1d5d08)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_307a9d227e1d5d08)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_307a9d227e1d5d08)]
    #[bench::zero_run(args = (7usize), setup = setup_native_307a9d227e1d5d08)]
    #[bench::space_run(args = (8usize), setup = setup_native_307a9d227e1d5d08)]
    #[bench::newline_run(args = (9usize), setup = setup_native_307a9d227e1d5d08)]
    #[bench::alternating(args = (10usize), setup = setup_native_307a9d227e1d5d08)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_307a9d227e1d5d08)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_307a9d227e1d5d08)]
    fn native_307a9d227e1d5d08(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_307a9d227e1d5d08"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0ca67d158f060b5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0CA67D158F060B5C,
        GROUP_NAME,
        "count_go_s_highlight_s_s_0ca67d158f060b5c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0ca67d158f060b5c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0ca67d158f060b5c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0ca67d158f060b5c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0ca67d158f060b5c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0ca67d158f060b5c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0ca67d158f060b5c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0ca67d158f060b5c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0ca67d158f060b5c)]
    #[bench::space_run(args = (8usize), setup = setup_native_0ca67d158f060b5c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0ca67d158f060b5c)]
    #[bench::alternating(args = (10usize), setup = setup_native_0ca67d158f060b5c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0ca67d158f060b5c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0ca67d158f060b5c)]
    fn native_0ca67d158f060b5c(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0ca67d158f060b5c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_08914ffefcc8041a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_08914FFEFCC8041A,
        GROUP_NAME,
        "count_go_s_img_s_s_08914ffefcc8041a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_08914ffefcc8041a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_08914ffefcc8041a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_08914ffefcc8041a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_08914ffefcc8041a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_08914ffefcc8041a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_08914ffefcc8041a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_08914ffefcc8041a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_08914ffefcc8041a)]
    #[bench::space_run(args = (8usize), setup = setup_native_08914ffefcc8041a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_08914ffefcc8041a)]
    #[bench::alternating(args = (10usize), setup = setup_native_08914ffefcc8041a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_08914ffefcc8041a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_08914ffefcc8041a)]
    fn native_08914ffefcc8041a(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_08914ffefcc8041a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_867775ce484e3b0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_867775CE484E3B0C,
        GROUP_NAME,
        "count_go_s_img_s_p_867775ce484e3b0c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_867775ce484e3b0c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_867775ce484e3b0c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_867775ce484e3b0c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_867775ce484e3b0c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_867775ce484e3b0c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_867775ce484e3b0c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_867775ce484e3b0c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_867775ce484e3b0c)]
    #[bench::space_run(args = (8usize), setup = setup_native_867775ce484e3b0c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_867775ce484e3b0c)]
    #[bench::alternating(args = (10usize), setup = setup_native_867775ce484e3b0c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_867775ce484e3b0c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_867775ce484e3b0c)]
    fn native_867775ce484e3b0c(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_867775ce484e3b0c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_184dd4e950214c02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_184DD4E950214C02, GROUP_NAME, "count_go_w_184dd4e950214c02")]
    #[bench::empty(args = (0usize), setup = setup_native_184dd4e950214c02)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_184dd4e950214c02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_184dd4e950214c02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_184dd4e950214c02)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_184dd4e950214c02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_184dd4e950214c02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_184dd4e950214c02)]
    #[bench::zero_run(args = (7usize), setup = setup_native_184dd4e950214c02)]
    #[bench::space_run(args = (8usize), setup = setup_native_184dd4e950214c02)]
    #[bench::newline_run(args = (9usize), setup = setup_native_184dd4e950214c02)]
    #[bench::alternating(args = (10usize), setup = setup_native_184dd4e950214c02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_184dd4e950214c02)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_184dd4e950214c02)]
    fn native_184dd4e950214c02(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_184dd4e950214c02"
        );
        std::hint::black_box(result)
    }
    fn setup_native_86cd551035dfb541(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_86CD551035DFB541, GROUP_NAME, "count_go_0_9_n_86cd551035dfb541")]
    #[bench::empty(args = (0usize), setup = setup_native_86cd551035dfb541)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_86cd551035dfb541)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_86cd551035dfb541)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_86cd551035dfb541)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_86cd551035dfb541)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_86cd551035dfb541)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_86cd551035dfb541)]
    #[bench::zero_run(args = (7usize), setup = setup_native_86cd551035dfb541)]
    #[bench::space_run(args = (8usize), setup = setup_native_86cd551035dfb541)]
    #[bench::newline_run(args = (9usize), setup = setup_native_86cd551035dfb541)]
    #[bench::alternating(args = (10usize), setup = setup_native_86cd551035dfb541)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_86cd551035dfb541)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_86cd551035dfb541)]
    fn native_86cd551035dfb541(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_86cd551035dfb541"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4b8620de8cff400d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_4B8620DE8CFF400D, GROUP_NAME, "count_go_err_w_4b8620de8cff400d")]
    #[bench::empty(args = (0usize), setup = setup_native_4b8620de8cff400d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4b8620de8cff400d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4b8620de8cff400d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4b8620de8cff400d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4b8620de8cff400d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4b8620de8cff400d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4b8620de8cff400d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4b8620de8cff400d)]
    #[bench::space_run(args = (8usize), setup = setup_native_4b8620de8cff400d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4b8620de8cff400d)]
    #[bench::alternating(args = (10usize), setup = setup_native_4b8620de8cff400d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4b8620de8cff400d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4b8620de8cff400d)]
    fn native_4b8620de8cff400d(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4b8620de8cff400d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4f0694403e2793bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_4F0694403E2793BF, GROUP_NAME, "count_go_re_w_4f0694403e2793bf")]
    #[bench::empty(args = (0usize), setup = setup_native_4f0694403e2793bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4f0694403e2793bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4f0694403e2793bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4f0694403e2793bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4f0694403e2793bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4f0694403e2793bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4f0694403e2793bf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4f0694403e2793bf)]
    #[bench::space_run(args = (8usize), setup = setup_native_4f0694403e2793bf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4f0694403e2793bf)]
    #[bench::alternating(args = (10usize), setup = setup_native_4f0694403e2793bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4f0694403e2793bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4f0694403e2793bf)]
    fn native_4f0694403e2793bf(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4f0694403e2793bf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_52692d96d3eb2432(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_52692D96D3EB2432, GROUP_NAME, "count_go_rp_w_52692d96d3eb2432")]
    #[bench::empty(args = (0usize), setup = setup_native_52692d96d3eb2432)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_52692d96d3eb2432)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_52692d96d3eb2432)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_52692d96d3eb2432)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_52692d96d3eb2432)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_52692d96d3eb2432)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_52692d96d3eb2432)]
    #[bench::zero_run(args = (7usize), setup = setup_native_52692d96d3eb2432)]
    #[bench::space_run(args = (8usize), setup = setup_native_52692d96d3eb2432)]
    #[bench::newline_run(args = (9usize), setup = setup_native_52692d96d3eb2432)]
    #[bench::alternating(args = (10usize), setup = setup_native_52692d96d3eb2432)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_52692d96d3eb2432)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_52692d96d3eb2432)]
    fn native_52692d96d3eb2432(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_52692d96d3eb2432"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e15894716bacf67e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E15894716BACF67E,
        GROUP_NAME,
        "count_go_resp_w_e15894716bacf67e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e15894716bacf67e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e15894716bacf67e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e15894716bacf67e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e15894716bacf67e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e15894716bacf67e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e15894716bacf67e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e15894716bacf67e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e15894716bacf67e)]
    #[bench::space_run(args = (8usize), setup = setup_native_e15894716bacf67e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e15894716bacf67e)]
    #[bench::alternating(args = (10usize), setup = setup_native_e15894716bacf67e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e15894716bacf67e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e15894716bacf67e)]
    fn native_e15894716bacf67e(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e15894716bacf67e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_14f1b80bfec66f48(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_14F1B80BFEC66F48,
        GROUP_NAME,
        "count_go_vars_w_14f1b80bfec66f48"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_14f1b80bfec66f48)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_14f1b80bfec66f48)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_14f1b80bfec66f48)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_14f1b80bfec66f48)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_14f1b80bfec66f48)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_14f1b80bfec66f48)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_14f1b80bfec66f48)]
    #[bench::zero_run(args = (7usize), setup = setup_native_14f1b80bfec66f48)]
    #[bench::space_run(args = (8usize), setup = setup_native_14f1b80bfec66f48)]
    #[bench::newline_run(args = (9usize), setup = setup_native_14f1b80bfec66f48)]
    #[bench::alternating(args = (10usize), setup = setup_native_14f1b80bfec66f48)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_14f1b80bfec66f48)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_14f1b80bfec66f48)]
    fn native_14f1b80bfec66f48(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_14f1b80bfec66f48"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2587ddaedc806409(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2587DDAEDC806409,
        GROUP_NAME,
        "count_go_header_w_2587ddaedc806409"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2587ddaedc806409)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2587ddaedc806409)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2587ddaedc806409)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2587ddaedc806409)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2587ddaedc806409)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2587ddaedc806409)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2587ddaedc806409)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2587ddaedc806409)]
    #[bench::space_run(args = (8usize), setup = setup_native_2587ddaedc806409)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2587ddaedc806409)]
    #[bench::alternating(args = (10usize), setup = setup_native_2587ddaedc806409)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2587ddaedc806409)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2587ddaedc806409)]
    fn native_2587ddaedc806409(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2587ddaedc806409"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5a375441b4802c24(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5A375441B4802C24,
        GROUP_NAME,
        "count_go_cookie_w_5a375441b4802c24"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5a375441b4802c24)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5a375441b4802c24)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5a375441b4802c24)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5a375441b4802c24)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5a375441b4802c24)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5a375441b4802c24)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5a375441b4802c24)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5a375441b4802c24)]
    #[bench::space_run(args = (8usize), setup = setup_native_5a375441b4802c24)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5a375441b4802c24)]
    #[bench::alternating(args = (10usize), setup = setup_native_5a375441b4802c24)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5a375441b4802c24)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5a375441b4802c24)]
    fn native_5a375441b4802c24(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5a375441b4802c24"
        );
        std::hint::black_box(result)
    }
    fn setup_native_74c3f0a6a5460d0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_74C3F0A6A5460D0E,
        GROUP_NAME,
        "count_go_query_w_74c3f0a6a5460d0e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_74c3f0a6a5460d0e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_74c3f0a6a5460d0e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_74c3f0a6a5460d0e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_74c3f0a6a5460d0e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_74c3f0a6a5460d0e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_74c3f0a6a5460d0e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_74c3f0a6a5460d0e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_74c3f0a6a5460d0e)]
    #[bench::space_run(args = (8usize), setup = setup_native_74c3f0a6a5460d0e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_74c3f0a6a5460d0e)]
    #[bench::alternating(args = (10usize), setup = setup_native_74c3f0a6a5460d0e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_74c3f0a6a5460d0e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_74c3f0a6a5460d0e)]
    fn native_74c3f0a6a5460d0e(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_74c3f0a6a5460d0e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b18c7b5c4f04ef93(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B18C7B5C4F04EF93,
        GROUP_NAME,
        "count_go_labels_w_b18c7b5c4f04ef93"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b18c7b5c4f04ef93)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b18c7b5c4f04ef93)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b18c7b5c4f04ef93)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b18c7b5c4f04ef93)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b18c7b5c4f04ef93)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b18c7b5c4f04ef93)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b18c7b5c4f04ef93)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b18c7b5c4f04ef93)]
    #[bench::space_run(args = (8usize), setup = setup_native_b18c7b5c4f04ef93)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b18c7b5c4f04ef93)]
    #[bench::alternating(args = (10usize), setup = setup_native_b18c7b5c4f04ef93)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b18c7b5c4f04ef93)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b18c7b5c4f04ef93)]
    fn native_b18c7b5c4f04ef93(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b18c7b5c4f04ef93"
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
                criterion::BenchmarkId::new(NATIVE_575892D37B875B55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_575892d37b875b55(regime);
                    bencher.iter(|| native_575892d37b875b55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FAD9B2127F45DFDA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fad9b2127f45dfda(regime);
                    bencher.iter(|| native_fad9b2127f45dfda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FB02E14C387FBF55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fb02e14c387fbf55(regime);
                    bencher.iter(|| native_fb02e14c387fbf55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_332A5A4803C63F22.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_332a5a4803c63f22(regime);
                    bencher.iter(|| native_332a5a4803c63f22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F854EDA962C79749.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f854eda962c79749(regime);
                    bencher.iter(|| native_f854eda962c79749(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CB34A74547EF8C1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cb34a74547ef8c1f(regime);
                    bencher.iter(|| native_cb34a74547ef8c1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7E8E7F9BECD3BF76.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7e8e7f9becd3bf76(regime);
                    bencher.iter(|| native_7e8e7f9becd3bf76(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_37F2D38D5A145D0B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_37f2d38d5a145d0b(regime);
                    bencher.iter(|| native_37f2d38d5a145d0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F1C5A89BE6057F29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f1c5a89be6057f29(regime);
                    bencher.iter(|| native_f1c5a89be6057f29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CBB293E38DC39DAB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cbb293e38dc39dab(regime);
                    bencher.iter(|| native_cbb293e38dc39dab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_81C1327FFF79E473.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_81c1327fff79e473(regime);
                    bencher.iter(|| native_81c1327fff79e473(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4FBD3D22C1A5B49F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4fbd3d22c1a5b49f(regime);
                    bencher.iter(|| native_4fbd3d22c1a5b49f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_33E07A3214A28B0D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_33e07a3214a28b0d(regime);
                    bencher.iter(|| native_33e07a3214a28b0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9638E88D9566652F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9638e88d9566652f(regime);
                    bencher.iter(|| native_9638e88d9566652f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E53A958434F04D73.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e53a958434f04d73(regime);
                    bencher.iter(|| native_e53a958434f04d73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_307A9D227E1D5D08.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_307a9d227e1d5d08(regime);
                    bencher.iter(|| native_307a9d227e1d5d08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0CA67D158F060B5C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0ca67d158f060b5c(regime);
                    bencher.iter(|| native_0ca67d158f060b5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_08914FFEFCC8041A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_08914ffefcc8041a(regime);
                    bencher.iter(|| native_08914ffefcc8041a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_867775CE484E3B0C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_867775ce484e3b0c(regime);
                    bencher.iter(|| native_867775ce484e3b0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_184DD4E950214C02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_184dd4e950214c02(regime);
                    bencher.iter(|| native_184dd4e950214c02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_86CD551035DFB541.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_86cd551035dfb541(regime);
                    bencher.iter(|| native_86cd551035dfb541(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4B8620DE8CFF400D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4b8620de8cff400d(regime);
                    bencher.iter(|| native_4b8620de8cff400d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4F0694403E2793BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4f0694403e2793bf(regime);
                    bencher.iter(|| native_4f0694403e2793bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_52692D96D3EB2432.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_52692d96d3eb2432(regime);
                    bencher.iter(|| native_52692d96d3eb2432(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E15894716BACF67E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e15894716bacf67e(regime);
                    bencher.iter(|| native_e15894716bacf67e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_14F1B80BFEC66F48.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_14f1b80bfec66f48(regime);
                    bencher.iter(|| native_14f1b80bfec66f48(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2587DDAEDC806409.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2587ddaedc806409(regime);
                    bencher.iter(|| native_2587ddaedc806409(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5A375441B4802C24.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5a375441b4802c24(regime);
                    bencher.iter(|| native_5a375441b4802c24(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_74C3F0A6A5460D0E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_74c3f0a6a5460d0e(regime);
                    bencher.iter(|| native_74c3f0a6a5460d0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B18C7B5C4F04EF93.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b18c7b5c4f04ef93(regime);
                    bencher.iter(|| native_b18c7b5c4f04ef93(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_575892D37B875B55 , NATIVE_FAD9B2127F45DFDA , NATIVE_FB02E14C387FBF55 , NATIVE_332A5A4803C63F22 , NATIVE_F854EDA962C79749 , NATIVE_CB34A74547EF8C1F , NATIVE_7E8E7F9BECD3BF76 , NATIVE_37F2D38D5A145D0B , NATIVE_F1C5A89BE6057F29 , NATIVE_CBB293E38DC39DAB , NATIVE_81C1327FFF79E473 , NATIVE_4FBD3D22C1A5B49F , NATIVE_33E07A3214A28B0D , NATIVE_9638E88D9566652F , NATIVE_E53A958434F04D73 , NATIVE_307A9D227E1D5D08 , NATIVE_0CA67D158F060B5C , NATIVE_08914FFEFCC8041A , NATIVE_867775CE484E3B0C , NATIVE_184DD4E950214C02 , NATIVE_86CD551035DFB541 , NATIVE_4B8620DE8CFF400D , NATIVE_4F0694403E2793BF , NATIVE_52692D96D3EB2432 , NATIVE_E15894716BACF67E , NATIVE_14F1B80BFEC66F48 , NATIVE_2587DDAEDC806409 , NATIVE_5A375441B4802C24 , NATIVE_74C3F0A6A5460D0E , NATIVE_B18C7B5C4F04EF93] , } , } ,);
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
