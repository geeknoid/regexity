//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_alternation_unicode_001";
regexity::regex!(
    Native0,
    "(?s)\\s+(width|height)\\s*=\\s*\"[^\"]+\"",
    dialect = Go
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(?s)\\s+(width|height)\\s*=\\s*\"[^\"]+\"",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(?is)\\s+(?:COMPOUND|INTERLEAVED)?\\s*SORTKEY\\s*\\([^)]*\\)",
    dialect = Go
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "(?is)\\s+(?:COMPOUND|INTERLEAVED)?\\s*SORTKEY\\s*\\([^)]*\\)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "(?:%7[B|b]|\\{){2}([^}]+)(?:%7[D|d]|\\}){2}[\"'\\)\\}]*",
    dialect = Go
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "(?:%7[B|b]|\\{){2}([^}]+)(?:%7[D|d]|\\}){2}[\"'\\)\\}]*",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "[:,]*(<([1-9][0-9]*)\\(([^)<]+)\\)|[^,:]+)",
    dialect = Go
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "[:,]*(<([1-9][0-9]*)\\(([^)<]+)\\)|[^,:]+)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "(?i)(?:git\\+)?(?:https?|ftps?|ssh|git|s3|gs)://",
    dialect = Go
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "(?i)(?:git\\+)?(?:https?|ftps?|ssh|git|s3|gs)://",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "\\sbuilduser@(archlinux|svetlemodry)",
    dialect = Go
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "\\sbuilduser@(archlinux|svetlemodry)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "\\(([A-Za-z0-9()., -]+) \\w+-\\w+(?:| android| default)\\) ([\\w@.-]+)",
    dialect = Go
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "\\(([A-Za-z0-9()., -]+) \\w+-\\w+(?:| android| default)\\) ([\\w@.-]+)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "spec\\.spec\\.devices\\.requests\\[(\\d+)\\]\\.(deviceClassName|selectors|allocationMode|count|adminAccess|tolerations|derivedAttributes)",
    dialect = Go
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "spec\\.spec\\.devices\\.requests\\[(\\d+)\\]\\.(deviceClassName|selectors|allocationMode|count|adminAccess|tolerations|derivedAttributes)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "spec\\.devices\\.requests\\[(\\d+)\\]\\.(deviceClassName|selectors|allocationMode|count|adminAccess|tolerations|derivedAttributes)",
    dialect = Go
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "spec\\.devices\\.requests\\[(\\d+)\\]\\.(deviceClassName|selectors|allocationMode|count|adminAccess|tolerations|derivedAttributes)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "'((?:[^'\\\\]|\\\\.)*)'", dialect = Go);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "'((?:[^'\\\\]|\\\\.)*)'", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "(?i)\"(password|passwd|pwd|secret|token|api_key|apikey|access_token|client_secret|auth_token|private_key)\"\\s*:\\s*\"[^\"]*\"",
    dialect = Go
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "(?i)\"(password|passwd|pwd|secret|token|api_key|apikey|access_token|client_secret|auth_token|private_key)\"\\s*:\\s*\"[^\"]*\"",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "(?i)<(script|/script|!--)", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "(?i)<(script|/script|!--)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "\\[(Fail|Panic!)\\] (?P<class>.*) \\[[\\w]+\\] (?P<name>.*)",
    dialect = Go
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "\\[(Fail|Panic!)\\] (?P<class>.*) \\[[\\w]+\\] (?P<name>.*)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\.(el|fc|rf)(\\d*)", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\.(el|fc|rf)(\\d*)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "(?s)\\[(ERROR|WARN|INFO)\\] (.+)", dialect = Go);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "(?s)\\[(ERROR|WARN|INFO)\\] (.+)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "https://(github|gitlab|codeberg)\\.(?:com|org)/([^/]+)/.*",
    dialect = Go
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "https://(github|gitlab|codeberg)\\.(?:com|org)/([^/]+)/.*",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "import\\s+\\(?\\s*(\\.\\.?/[^'\"\\s;)]+)\\.nix|import\\s+\\(?\\s*[\"'](\\.\\.?/[^\"'\\s;)]+)[\"']",
    dialect = Go
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "import\\s+\\(?\\s*(\\.\\.?/[^'\"\\s;)]+)\\.nix|import\\s+\\(?\\s*[\"'](\\.\\.?/[^\"'\\s;)]+)[\"']",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "d[rwx-]{9}\\.?\\s+\\d+\\s+\\S+\\s+\\S+\\s+\\d+\\s+\\S+\\s+\\d+\\s+\\S+\\s+(/usr/(?:bin|lib|libexec)[a-z0-9/_-]*)",
    dialect = Go
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "d[rwx-]{9}\\.?\\s+\\d+\\s+\\S+\\s+\\S+\\s+\\d+\\s+\\S+\\s+\\d+\\s+\\S+\\s+(/usr/(?:bin|lib|libexec)[a-z0-9/_-]*)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "\\$translate\\.instant\\(\\s*'(.+?)'(,.*|\\s*)\\)",
    dialect = Go
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "\\$translate\\.instant\\(\\s*'(.+?)'(,.*|\\s*)\\)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "\\$translate\\.instant\\(\\s*\"(.+?)\"(,.*|\\s*)\\)",
    dialect = Go
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "\\$translate\\.instant\\(\\s*\"(.+?)\"(,.*|\\s*)\\)",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\x1B]8;[^;]*;(.*?)(\\x1B.|\\x07)", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\x1B]8;[^;]*;(.*?)(\\x1B.|\\x07)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "relationship:[^\"]*account_health\\.__account_health_[^\"]*-(>|\\\\u003e)[^\"]*accounts",
    dialect = Go
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "relationship:[^\"]*account_health\\.__account_health_[^\"]*-(>|\\\\u003e)[^\"]*accounts",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "refusing to allow.*without `workflow(s)?` (scope|permission)",
    dialect = Go
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "refusing to allow.*without `workflow(s)?` (scope|permission)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "__(?:[^_\\\\\\n]|\\\\.)*__", dialect = Go);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "__(?:[^_\\\\\\n]|\\\\.)*__", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "_(?:[^_\\\\\\n]|\\\\.)*_", dialect = Go);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "_(?:[^_\\\\\\n]|\\\\.)*_", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "`(?:[^`\\\n]|\\\\.)*`", dialect = Go);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "`(?:[^`\\\n]|\\\\.)*`", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\|\\|(?:[^|\\\\\\n]|\\\\.)*\\|\\|", dialect = Go);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\|\\|(?:[^|\\\\\\n]|\\\\.)*\\|\\|", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "~(?:[^~\\\\\\n]|\\\\.)*~", dialect = Go);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "~(?:[^~\\\\\\n]|\\\\.)*~", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "\\*(?:[^*\\\\\\n]|\\\\.)*\\*", dialect = Go);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "\\*(?:[^*\\\\\\n]|\\\\.)*\\*", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "\\$(?:\\w+|\\{\\w+\\})", dialect = Go);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\$(?:\\w+|\\{\\w+\\})", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "(?:CREATE (?:UNIQUE )?INDEX|CONSTRAINT)\\s+\"([^\"]+)\"",
    dialect = Go
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "(?:CREATE (?:UNIQUE )?INDEX|CONSTRAINT)\\s+\"([^\"]+)\"",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "(?:@|v-on:)[\\w-]+\\s*=\\s*\"(\\w+)",
    dialect = Go
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "(?:@|v-on:)[\\w-]+\\s*=\\s*\"(\\w+)",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 1725usize,
        id: "5fcdc141666ef5f8",
        pattern: "(?s)\\s+(width|height)\\s*=\\s*\"[^\"]+\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/svg/processor.go",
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
        index: 16604usize,
        id: "476d209234adffd9",
        pattern: "(?is)\\s+(?:COMPOUND|INTERLEAVED)?\\s*SORTKEY\\s*\\([^)]*\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/dosco/graphjin/blob/338293d0ea5d629776a8ba02a23cbddb08ccc1cd/tests/hostedemu/redshift/translate.go#L428",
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
        index: 845usize,
        id: "b44e9c09c6b65d35",
        pattern: "(?:%7[B|b]|\\{){2}([^}]+)(?:%7[D|d]|\\}){2}[\"'\\)\\}]*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/projectdiscovery/nuclei/blob/84b464e6bdc2e9e964d4be19b1a603b2483f79fb/pkg/protocols/common/expressions/variables.go",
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
        index: 5525usize,
        id: "3284ee414719d64d",
        pattern: "[:,]*(<([1-9][0-9]*)\\(([^)<]+)\\)|[^,:]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/junegunn/fzf/blob/f7ae439ff5b2f8298716d39783a546db793b0625/src/options.go",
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
        index: 16484usize,
        id: "c63e2e956dd54b60",
        pattern: "(?i)(?:git\\+)?(?:https?|ftps?|ssh|git|s3|gs)://",
        engine: "Go regexp (RE2)",
        url: "https://github.com/dee-see/tarpit/blob/75fb2479be86fc90116ce47cb493da27d5090939/internal/extract/extract.go#L46",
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
        index: 8349usize,
        id: "c62106764c6c0a2e",
        pattern: "\\sbuilduser@(archlinux|svetlemodry)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/cmd/infra/ursrv/serve/serve.go",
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
        index: 6389usize,
        id: "a259f649df31d683",
        pattern: "\\(([A-Za-z0-9()., -]+) \\w+-\\w+(?:| android| default)\\) ([\\w@.-]+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/cmd/infra/ursrv/serve/serve.go",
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
        index: 13753usize,
        id: "5032dd3381632c25",
        pattern: "spec\\.spec\\.devices\\.requests\\[(\\d+)\\]\\.(deviceClassName|selectors|allocationMode|count|adminAccess|tolerations|derivedAttributes)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/pkg/apis/resource/validation/validation.go",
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
        index: 13751usize,
        id: "87c049630fd8dcbc",
        pattern: "spec\\.devices\\.requests\\[(\\d+)\\]\\.(deviceClassName|selectors|allocationMode|count|adminAccess|tolerations|derivedAttributes)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/pkg/apis/resource/validation/validation.go",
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
        index: 15982usize,
        id: "1db37c23e2d8e8ab",
        pattern: "'((?:[^'\\\\]|\\\\.)*)'",
        engine: "Go regexp (RE2)",
        url: "https://github.com/micush/gravinet/blob/2e3b0bd90a5fe16d10388fb697f94b4e9a2258dd/internal/webadmin/search_tshoot_test.go#L151",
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
        index: 1425usize,
        id: "9f5fda9179bfdee2",
        pattern: "(?i)\"(password|passwd|pwd|secret|token|api_key|apikey|access_token|client_secret|auth_token|private_key)\"\\s*:\\s*\"[^\"]*\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/x/http/trace.go",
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
        index: 1476usize,
        id: "8651c3f0c0582f79",
        pattern: "(?i)<(script|/script|!--)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/tpl/internal/go_templates/htmltemplate/escape.go",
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
        index: 16703usize,
        id: "876a7b4f21c18b1f",
        pattern: "\\[(Fail|Panic!)\\] (?P<class>.*) \\[[\\w]+\\] (?P<name>.*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cockroachdb/cockroach/blob/8812064a015d2faf99d3fc7e15880f94042954b0/pkg/cmd/roachtest/tests/gopg.go#L195",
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
        index: 6643usize,
        id: "bc2c725cef7e7cbd",
        pattern: "\\.(el|fc|rf)(\\d*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/detector/ospkg/rapidfort/rapidfort.go",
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
        index: 1724usize,
        id: "86d381b94f660f7d",
        pattern: "(?s)\\[(ERROR|WARN|INFO)\\] (.+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/hashicorp/nomad/blob/aa026cc99cfb74a77e519a1c1f0c78ba1b452705/helper/winsvc/event_logger.go",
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
        index: 13381usize,
        id: "16a1138a80bd3ec6",
        pattern: "https://(github|gitlab|codeberg)\\.(?:com|org)/([^/]+)/.*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golangci/golangci-lint/blob/f34e0bb6c3f4a48513018de81894f5bca1e186c1/scripts/website/dump_info/thanks.go",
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
        index: 16339usize,
        id: "3649deed46db8db4",
        pattern: "import\\s+\\(?\\s*(\\.\\.?/[^'\"\\s;)]+)\\.nix|import\\s+\\(?\\s*[\"'](\\.\\.?/[^\"'\\s;)]+)[\"']",
        engine: "Go regexp (RE2)",
        url: "https://github.com/joaosimsic/angst/blob/6bf1e57283c7d537ae93e779ebc9c0d26a703e56/runtime/analyze/graph.go#L11",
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
        index: 15953usize,
        id: "d46b6425324ed312",
        pattern: "d[rwx-]{9}\\.?\\s+\\d+\\s+\\S+\\s+\\S+\\s+\\d+\\s+\\S+\\s+\\d+\\s+\\S+\\s+(/usr/(?:bin|lib|libexec)[a-z0-9/_-]*)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/openshift/origin/blob/42b963ac884b41db0af70e2dcfc78b17d262b496/test/extended/security/penetration.go#L468",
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
        index: 6345usize,
        id: "a8f146ee77ef414d",
        pattern: "\\$translate\\.instant\\(\\s*'(.+?)'(,.*|\\s*)\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/script/translate.go",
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
        index: 6344usize,
        id: "aefea2cd1725ccf1",
        pattern: "\\$translate\\.instant\\(\\s*\"(.+?)\"(,.*|\\s*)\\)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/script/translate.go",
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
        index: 15670usize,
        id: "9b440f9eef5c0361",
        pattern: "\\x1B]8;[^;]*;(.*?)(\\x1B.|\\x07)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/jesseduffield/lazygit/blob/c300c319f954d740b67ed8db4d44ea18551ff231/pkg/utils/color.go#L28",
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
        index: 16709usize,
        id: "20f03f243dfb9483",
        pattern: "relationship:[^\"]*account_health\\.__account_health_[^\"]*-(>|\\\\u003e)[^\"]*accounts",
        engine: "Go regexp (RE2)",
        url: "https://github.com/dosco/graphjin/blob/338293d0ea5d629776a8ba02a23cbddb08ccc1cd/cmd/demo_catalog_evidence_test.go#L108",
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
        index: 13691usize,
        id: "8dcaffea0c5f21e0",
        pattern: "refusing to allow.*without `workflow(s)?` (scope|permission)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cli/cli/blob/cc831722b71c3fc1603e6473bd1d9da27c0605e5/pkg/cmd/repo/sync/http.go",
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
        index: 15824usize,
        id: "2f563f26daa69eb8",
        pattern: "__(?:[^_\\\\\\n]|\\\\.)*__",
        engine: "Go regexp (RE2)",
        url: "https://github.com/1024XEngineer/ClawPet/blob/0f133473014e443de79a1ee7f5121f2dbc4bb740/pkg/channels/telegram/parse_markdown_to_md_v2.go#L58",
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
        index: 15826usize,
        id: "70b86ea6efa29e8a",
        pattern: "_(?:[^_\\\\\\n]|\\\\.)*_",
        engine: "Go regexp (RE2)",
        url: "https://github.com/1024XEngineer/ClawPet/blob/0f133473014e443de79a1ee7f5121f2dbc4bb740/pkg/channels/telegram/parse_markdown_to_md_v2.go#L62",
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
        index: 15818usize,
        id: "ba837586b2050667",
        pattern: "`(?:[^`\\\n]|\\\\.)*`",
        engine: "Go regexp (RE2)",
        url: "https://github.com/1024XEngineer/ClawPet/blob/0f133473014e443de79a1ee7f5121f2dbc4bb740/pkg/channels/telegram/parse_markdown_to_md_v2.go#L46",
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
        index: 15823usize,
        id: "e4ede75a3ecaecf3",
        pattern: "\\|\\|(?:[^|\\\\\\n]|\\\\.)*\\|\\|",
        engine: "Go regexp (RE2)",
        url: "https://github.com/1024XEngineer/ClawPet/blob/0f133473014e443de79a1ee7f5121f2dbc4bb740/pkg/channels/telegram/parse_markdown_to_md_v2.go#L56",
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
        index: 15827usize,
        id: "ec0905d6986df19d",
        pattern: "~(?:[^~\\\\\\n]|\\\\.)*~",
        engine: "Go regexp (RE2)",
        url: "https://github.com/1024XEngineer/ClawPet/blob/0f133473014e443de79a1ee7f5121f2dbc4bb740/pkg/channels/telegram/parse_markdown_to_md_v2.go#L64",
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
        index: 15825usize,
        id: "fdc7325d33029e25",
        pattern: "\\*(?:[^*\\\\\\n]|\\\\.)*\\*",
        engine: "Go regexp (RE2)",
        url: "https://github.com/1024XEngineer/ClawPet/blob/0f133473014e443de79a1ee7f5121f2dbc4bb740/pkg/channels/telegram/parse_markdown_to_md_v2.go#L60",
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
        index: 6247usize,
        id: "ebdacd2f255303c5",
        pattern: "\\$(?:\\w+|\\{\\w+\\})",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/diskio/diskio.go",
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
        index: 15983usize,
        id: "3af6bf56682fc698",
        pattern: "(?:CREATE (?:UNIQUE )?INDEX|CONSTRAINT)\\s+\"([^\"]+)\"",
        engine: "Go regexp (RE2)",
        url: "https://github.com/sky-as-code/nikki-erp/blob/b9892d1b8a75fa6f428ad00f46fab5aab4739537/modules/sales/migrations_test.go#L21",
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
        index: 16550usize,
        id: "461b4a431f7e7c52",
        pattern: "(?:@|v-on:)[\\w-]+\\s*=\\s*\"(\\w+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/zzet/gortex/blob/f9e3f442f49b3ebeca85869a45ba41e1abaa24a7/internal/parser/languages/framework_suppress.go#L100",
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
    fn setup_rust_5fcdc141666ef5f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5FCDC141666EF5F8,
        GROUP_NAME,
        "count_rust_s_s_width_height_5fcdc141666ef5f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5fcdc141666ef5f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5fcdc141666ef5f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5fcdc141666ef5f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5fcdc141666ef5f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5fcdc141666ef5f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5fcdc141666ef5f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5fcdc141666ef5f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5fcdc141666ef5f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5fcdc141666ef5f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5fcdc141666ef5f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5fcdc141666ef5f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5fcdc141666ef5f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5fcdc141666ef5f8)]
    fn rust_5fcdc141666ef5f8(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5fcdc141666ef5f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5fcdc141666ef5f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5FCDC141666EF5F8,
        GROUP_NAME,
        "count_rust_s_s_width_height_5fcdc141666ef5f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5fcdc141666ef5f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5fcdc141666ef5f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5fcdc141666ef5f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5fcdc141666ef5f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5fcdc141666ef5f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5fcdc141666ef5f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5fcdc141666ef5f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5fcdc141666ef5f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5fcdc141666ef5f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5fcdc141666ef5f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5fcdc141666ef5f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5fcdc141666ef5f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5fcdc141666ef5f8)]
    fn reference_5fcdc141666ef5f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5fcdc141666ef5f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_476d209234adffd9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_476D209234ADFFD9,
        GROUP_NAME,
        "count_rust_is_s_compound_interleaved_476d209234adffd9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_476d209234adffd9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_476d209234adffd9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_476d209234adffd9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_476d209234adffd9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_476d209234adffd9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_476d209234adffd9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_476d209234adffd9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_476d209234adffd9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_476d209234adffd9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_476d209234adffd9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_476d209234adffd9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_476d209234adffd9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_476d209234adffd9)]
    fn rust_476d209234adffd9(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_476d209234adffd9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_476d209234adffd9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_476D209234ADFFD9,
        GROUP_NAME,
        "count_rust_is_s_compound_interleaved_476d209234adffd9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_476d209234adffd9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_476d209234adffd9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_476d209234adffd9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_476d209234adffd9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_476d209234adffd9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_476d209234adffd9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_476d209234adffd9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_476d209234adffd9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_476d209234adffd9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_476d209234adffd9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_476d209234adffd9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_476d209234adffd9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_476d209234adffd9)]
    fn reference_476d209234adffd9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_476d209234adffd9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b44e9c09c6b65d35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B44E9C09C6B65D35,
        GROUP_NAME,
        "count_rust_7_b_b_2_b44e9c09c6b65d35"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b44e9c09c6b65d35)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b44e9c09c6b65d35)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b44e9c09c6b65d35)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b44e9c09c6b65d35)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b44e9c09c6b65d35)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b44e9c09c6b65d35)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b44e9c09c6b65d35)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b44e9c09c6b65d35)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b44e9c09c6b65d35)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b44e9c09c6b65d35)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b44e9c09c6b65d35)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b44e9c09c6b65d35)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b44e9c09c6b65d35)]
    fn rust_b44e9c09c6b65d35(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b44e9c09c6b65d35"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b44e9c09c6b65d35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B44E9C09C6B65D35,
        GROUP_NAME,
        "count_rust_7_b_b_2_b44e9c09c6b65d35"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b44e9c09c6b65d35)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b44e9c09c6b65d35)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b44e9c09c6b65d35)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b44e9c09c6b65d35)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b44e9c09c6b65d35)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b44e9c09c6b65d35)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b44e9c09c6b65d35)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b44e9c09c6b65d35)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b44e9c09c6b65d35)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b44e9c09c6b65d35)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b44e9c09c6b65d35)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b44e9c09c6b65d35)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b44e9c09c6b65d35)]
    fn reference_b44e9c09c6b65d35(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b44e9c09c6b65d35"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3284ee414719d64d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3284EE414719D64D,
        GROUP_NAME,
        "count_rust_1_9_0_9_3284ee414719d64d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3284ee414719d64d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3284ee414719d64d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3284ee414719d64d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3284ee414719d64d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3284ee414719d64d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3284ee414719d64d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3284ee414719d64d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3284ee414719d64d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3284ee414719d64d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3284ee414719d64d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3284ee414719d64d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3284ee414719d64d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3284ee414719d64d)]
    fn rust_3284ee414719d64d(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3284ee414719d64d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3284ee414719d64d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3284EE414719D64D,
        GROUP_NAME,
        "count_rust_1_9_0_9_3284ee414719d64d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3284ee414719d64d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3284ee414719d64d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3284ee414719d64d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3284ee414719d64d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3284ee414719d64d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3284ee414719d64d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3284ee414719d64d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3284ee414719d64d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3284ee414719d64d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3284ee414719d64d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3284ee414719d64d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3284ee414719d64d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3284ee414719d64d)]
    fn reference_3284ee414719d64d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3284ee414719d64d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c63e2e956dd54b60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C63E2E956DD54B60,
        GROUP_NAME,
        "count_rust_i_git_https_ftps_c63e2e956dd54b60"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c63e2e956dd54b60)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c63e2e956dd54b60)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c63e2e956dd54b60)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c63e2e956dd54b60)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c63e2e956dd54b60)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c63e2e956dd54b60)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c63e2e956dd54b60)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c63e2e956dd54b60)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c63e2e956dd54b60)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c63e2e956dd54b60)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c63e2e956dd54b60)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c63e2e956dd54b60)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c63e2e956dd54b60)]
    fn rust_c63e2e956dd54b60(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c63e2e956dd54b60"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c63e2e956dd54b60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C63E2E956DD54B60,
        GROUP_NAME,
        "count_rust_i_git_https_ftps_c63e2e956dd54b60"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c63e2e956dd54b60)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c63e2e956dd54b60)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c63e2e956dd54b60)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c63e2e956dd54b60)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c63e2e956dd54b60)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c63e2e956dd54b60)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c63e2e956dd54b60)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c63e2e956dd54b60)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c63e2e956dd54b60)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c63e2e956dd54b60)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c63e2e956dd54b60)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c63e2e956dd54b60)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c63e2e956dd54b60)]
    fn reference_c63e2e956dd54b60(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c63e2e956dd54b60"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c62106764c6c0a2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C62106764C6C0A2E,
        GROUP_NAME,
        "count_rust_sbuilduser_archlinux_svetlem_c62106764c6c0a2e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c62106764c6c0a2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c62106764c6c0a2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c62106764c6c0a2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c62106764c6c0a2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c62106764c6c0a2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c62106764c6c0a2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c62106764c6c0a2e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c62106764c6c0a2e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c62106764c6c0a2e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c62106764c6c0a2e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c62106764c6c0a2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c62106764c6c0a2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c62106764c6c0a2e)]
    fn rust_c62106764c6c0a2e(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c62106764c6c0a2e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c62106764c6c0a2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C62106764C6C0A2E,
        GROUP_NAME,
        "count_rust_sbuilduser_archlinux_svetlem_c62106764c6c0a2e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c62106764c6c0a2e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c62106764c6c0a2e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c62106764c6c0a2e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c62106764c6c0a2e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c62106764c6c0a2e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c62106764c6c0a2e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c62106764c6c0a2e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c62106764c6c0a2e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c62106764c6c0a2e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c62106764c6c0a2e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c62106764c6c0a2e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c62106764c6c0a2e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c62106764c6c0a2e)]
    fn reference_c62106764c6c0a2e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c62106764c6c0a2e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a259f649df31d683(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A259F649DF31D683,
        GROUP_NAME,
        "count_rust_a_za_z0_9_a259f649df31d683"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a259f649df31d683)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a259f649df31d683)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a259f649df31d683)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a259f649df31d683)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a259f649df31d683)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a259f649df31d683)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a259f649df31d683)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a259f649df31d683)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a259f649df31d683)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a259f649df31d683)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a259f649df31d683)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a259f649df31d683)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a259f649df31d683)]
    fn rust_a259f649df31d683(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a259f649df31d683"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a259f649df31d683(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A259F649DF31D683,
        GROUP_NAME,
        "count_rust_a_za_z0_9_a259f649df31d683"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a259f649df31d683)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a259f649df31d683)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a259f649df31d683)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a259f649df31d683)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a259f649df31d683)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a259f649df31d683)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a259f649df31d683)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a259f649df31d683)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a259f649df31d683)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a259f649df31d683)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a259f649df31d683)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a259f649df31d683)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a259f649df31d683)]
    fn reference_a259f649df31d683(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a259f649df31d683"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5032dd3381632c25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5032DD3381632C25,
        GROUP_NAME,
        "count_rust_spec_spec_devices_requests_5032dd3381632c25"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5032dd3381632c25)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5032dd3381632c25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5032dd3381632c25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5032dd3381632c25)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5032dd3381632c25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5032dd3381632c25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5032dd3381632c25)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5032dd3381632c25)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5032dd3381632c25)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5032dd3381632c25)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5032dd3381632c25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5032dd3381632c25)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5032dd3381632c25)]
    fn rust_5032dd3381632c25(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5032dd3381632c25"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5032dd3381632c25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5032DD3381632C25,
        GROUP_NAME,
        "count_rust_spec_spec_devices_requests_5032dd3381632c25"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5032dd3381632c25)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5032dd3381632c25)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5032dd3381632c25)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5032dd3381632c25)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5032dd3381632c25)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5032dd3381632c25)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5032dd3381632c25)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5032dd3381632c25)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5032dd3381632c25)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5032dd3381632c25)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5032dd3381632c25)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5032dd3381632c25)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5032dd3381632c25)]
    fn reference_5032dd3381632c25(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5032dd3381632c25"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_87c049630fd8dcbc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_87C049630FD8DCBC,
        GROUP_NAME,
        "count_rust_spec_devices_requests_d_87c049630fd8dcbc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_87c049630fd8dcbc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_87c049630fd8dcbc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_87c049630fd8dcbc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_87c049630fd8dcbc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_87c049630fd8dcbc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_87c049630fd8dcbc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_87c049630fd8dcbc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_87c049630fd8dcbc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_87c049630fd8dcbc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_87c049630fd8dcbc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_87c049630fd8dcbc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_87c049630fd8dcbc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_87c049630fd8dcbc)]
    fn rust_87c049630fd8dcbc(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_87c049630fd8dcbc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_87c049630fd8dcbc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_87C049630FD8DCBC,
        GROUP_NAME,
        "count_rust_spec_devices_requests_d_87c049630fd8dcbc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_87c049630fd8dcbc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_87c049630fd8dcbc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_87c049630fd8dcbc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_87c049630fd8dcbc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_87c049630fd8dcbc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_87c049630fd8dcbc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_87c049630fd8dcbc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_87c049630fd8dcbc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_87c049630fd8dcbc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_87c049630fd8dcbc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_87c049630fd8dcbc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_87c049630fd8dcbc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_87c049630fd8dcbc)]
    fn reference_87c049630fd8dcbc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_87c049630fd8dcbc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1db37c23e2d8e8ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1DB37C23E2D8E8AB,
        GROUP_NAME,
        "count_rust_pattern_1db37c23e2d8e8ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1db37c23e2d8e8ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1db37c23e2d8e8ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1db37c23e2d8e8ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1db37c23e2d8e8ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1db37c23e2d8e8ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1db37c23e2d8e8ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1db37c23e2d8e8ab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1db37c23e2d8e8ab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1db37c23e2d8e8ab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1db37c23e2d8e8ab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1db37c23e2d8e8ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1db37c23e2d8e8ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1db37c23e2d8e8ab)]
    fn rust_1db37c23e2d8e8ab(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1db37c23e2d8e8ab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1db37c23e2d8e8ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1DB37C23E2D8E8AB,
        GROUP_NAME,
        "count_rust_pattern_1db37c23e2d8e8ab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1db37c23e2d8e8ab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1db37c23e2d8e8ab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1db37c23e2d8e8ab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1db37c23e2d8e8ab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1db37c23e2d8e8ab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1db37c23e2d8e8ab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1db37c23e2d8e8ab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1db37c23e2d8e8ab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1db37c23e2d8e8ab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1db37c23e2d8e8ab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1db37c23e2d8e8ab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1db37c23e2d8e8ab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1db37c23e2d8e8ab)]
    fn reference_1db37c23e2d8e8ab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1db37c23e2d8e8ab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9f5fda9179bfdee2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9F5FDA9179BFDEE2,
        GROUP_NAME,
        "count_rust_i_password_passwd_pwd_9f5fda9179bfdee2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9f5fda9179bfdee2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9f5fda9179bfdee2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9f5fda9179bfdee2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9f5fda9179bfdee2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9f5fda9179bfdee2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9f5fda9179bfdee2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9f5fda9179bfdee2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9f5fda9179bfdee2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9f5fda9179bfdee2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9f5fda9179bfdee2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9f5fda9179bfdee2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9f5fda9179bfdee2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9f5fda9179bfdee2)]
    fn rust_9f5fda9179bfdee2(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9f5fda9179bfdee2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9f5fda9179bfdee2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9F5FDA9179BFDEE2,
        GROUP_NAME,
        "count_rust_i_password_passwd_pwd_9f5fda9179bfdee2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9f5fda9179bfdee2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9f5fda9179bfdee2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9f5fda9179bfdee2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9f5fda9179bfdee2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9f5fda9179bfdee2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9f5fda9179bfdee2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9f5fda9179bfdee2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9f5fda9179bfdee2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9f5fda9179bfdee2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9f5fda9179bfdee2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9f5fda9179bfdee2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9f5fda9179bfdee2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9f5fda9179bfdee2)]
    fn reference_9f5fda9179bfdee2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9f5fda9179bfdee2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8651c3f0c0582f79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8651C3F0C0582F79,
        GROUP_NAME,
        "count_rust_i_script_script_8651c3f0c0582f79"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8651c3f0c0582f79)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8651c3f0c0582f79)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8651c3f0c0582f79)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8651c3f0c0582f79)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8651c3f0c0582f79)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8651c3f0c0582f79)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8651c3f0c0582f79)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8651c3f0c0582f79)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8651c3f0c0582f79)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8651c3f0c0582f79)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8651c3f0c0582f79)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8651c3f0c0582f79)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8651c3f0c0582f79)]
    fn rust_8651c3f0c0582f79(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8651c3f0c0582f79"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8651c3f0c0582f79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8651C3F0C0582F79,
        GROUP_NAME,
        "count_rust_i_script_script_8651c3f0c0582f79"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8651c3f0c0582f79)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8651c3f0c0582f79)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8651c3f0c0582f79)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8651c3f0c0582f79)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8651c3f0c0582f79)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8651c3f0c0582f79)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8651c3f0c0582f79)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8651c3f0c0582f79)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8651c3f0c0582f79)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8651c3f0c0582f79)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8651c3f0c0582f79)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8651c3f0c0582f79)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8651c3f0c0582f79)]
    fn reference_8651c3f0c0582f79(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8651c3f0c0582f79"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_876a7b4f21c18b1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_876A7B4F21C18B1F,
        GROUP_NAME,
        "count_rust_fail_panic_p_class_876a7b4f21c18b1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_876a7b4f21c18b1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_876a7b4f21c18b1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_876a7b4f21c18b1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_876a7b4f21c18b1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_876a7b4f21c18b1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_876a7b4f21c18b1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_876a7b4f21c18b1f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_876a7b4f21c18b1f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_876a7b4f21c18b1f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_876a7b4f21c18b1f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_876a7b4f21c18b1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_876a7b4f21c18b1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_876a7b4f21c18b1f)]
    fn rust_876a7b4f21c18b1f(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_876a7b4f21c18b1f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_876a7b4f21c18b1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_876A7B4F21C18B1F,
        GROUP_NAME,
        "count_rust_fail_panic_p_class_876a7b4f21c18b1f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_876a7b4f21c18b1f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_876a7b4f21c18b1f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_876a7b4f21c18b1f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_876a7b4f21c18b1f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_876a7b4f21c18b1f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_876a7b4f21c18b1f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_876a7b4f21c18b1f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_876a7b4f21c18b1f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_876a7b4f21c18b1f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_876a7b4f21c18b1f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_876a7b4f21c18b1f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_876a7b4f21c18b1f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_876a7b4f21c18b1f)]
    fn reference_876a7b4f21c18b1f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_876a7b4f21c18b1f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bc2c725cef7e7cbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BC2C725CEF7E7CBD,
        GROUP_NAME,
        "count_rust_el_fc_rf_d_bc2c725cef7e7cbd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bc2c725cef7e7cbd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bc2c725cef7e7cbd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bc2c725cef7e7cbd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bc2c725cef7e7cbd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bc2c725cef7e7cbd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bc2c725cef7e7cbd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bc2c725cef7e7cbd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bc2c725cef7e7cbd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bc2c725cef7e7cbd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bc2c725cef7e7cbd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bc2c725cef7e7cbd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bc2c725cef7e7cbd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bc2c725cef7e7cbd)]
    fn rust_bc2c725cef7e7cbd(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bc2c725cef7e7cbd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bc2c725cef7e7cbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BC2C725CEF7E7CBD,
        GROUP_NAME,
        "count_rust_el_fc_rf_d_bc2c725cef7e7cbd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bc2c725cef7e7cbd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bc2c725cef7e7cbd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bc2c725cef7e7cbd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bc2c725cef7e7cbd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bc2c725cef7e7cbd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bc2c725cef7e7cbd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bc2c725cef7e7cbd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bc2c725cef7e7cbd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bc2c725cef7e7cbd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bc2c725cef7e7cbd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bc2c725cef7e7cbd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bc2c725cef7e7cbd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bc2c725cef7e7cbd)]
    fn reference_bc2c725cef7e7cbd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bc2c725cef7e7cbd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_86d381b94f660f7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_86D381B94F660F7D,
        GROUP_NAME,
        "count_rust_s_error_warn_info_86d381b94f660f7d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_86d381b94f660f7d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_86d381b94f660f7d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_86d381b94f660f7d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_86d381b94f660f7d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_86d381b94f660f7d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_86d381b94f660f7d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_86d381b94f660f7d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_86d381b94f660f7d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_86d381b94f660f7d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_86d381b94f660f7d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_86d381b94f660f7d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_86d381b94f660f7d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_86d381b94f660f7d)]
    fn rust_86d381b94f660f7d(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_86d381b94f660f7d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_86d381b94f660f7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_86D381B94F660F7D,
        GROUP_NAME,
        "count_rust_s_error_warn_info_86d381b94f660f7d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_86d381b94f660f7d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_86d381b94f660f7d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_86d381b94f660f7d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_86d381b94f660f7d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_86d381b94f660f7d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_86d381b94f660f7d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_86d381b94f660f7d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_86d381b94f660f7d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_86d381b94f660f7d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_86d381b94f660f7d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_86d381b94f660f7d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_86d381b94f660f7d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_86d381b94f660f7d)]
    fn reference_86d381b94f660f7d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_86d381b94f660f7d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_16a1138a80bd3ec6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_16A1138A80BD3EC6,
        GROUP_NAME,
        "count_rust_https_github_gitlab_codeberg_16a1138a80bd3ec6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_16a1138a80bd3ec6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_16a1138a80bd3ec6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_16a1138a80bd3ec6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_16a1138a80bd3ec6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_16a1138a80bd3ec6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_16a1138a80bd3ec6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_16a1138a80bd3ec6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_16a1138a80bd3ec6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_16a1138a80bd3ec6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_16a1138a80bd3ec6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_16a1138a80bd3ec6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_16a1138a80bd3ec6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_16a1138a80bd3ec6)]
    fn rust_16a1138a80bd3ec6(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_16a1138a80bd3ec6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_16a1138a80bd3ec6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_16A1138A80BD3EC6,
        GROUP_NAME,
        "count_rust_https_github_gitlab_codeberg_16a1138a80bd3ec6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_16a1138a80bd3ec6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_16a1138a80bd3ec6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_16a1138a80bd3ec6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_16a1138a80bd3ec6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_16a1138a80bd3ec6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_16a1138a80bd3ec6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_16a1138a80bd3ec6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_16a1138a80bd3ec6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_16a1138a80bd3ec6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_16a1138a80bd3ec6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_16a1138a80bd3ec6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_16a1138a80bd3ec6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_16a1138a80bd3ec6)]
    fn reference_16a1138a80bd3ec6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_16a1138a80bd3ec6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3649deed46db8db4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3649DEED46DB8DB4,
        GROUP_NAME,
        "count_rust_import_s_s_s_3649deed46db8db4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3649deed46db8db4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3649deed46db8db4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3649deed46db8db4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3649deed46db8db4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3649deed46db8db4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3649deed46db8db4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3649deed46db8db4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3649deed46db8db4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3649deed46db8db4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3649deed46db8db4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3649deed46db8db4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3649deed46db8db4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3649deed46db8db4)]
    fn rust_3649deed46db8db4(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3649deed46db8db4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3649deed46db8db4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3649DEED46DB8DB4,
        GROUP_NAME,
        "count_rust_import_s_s_s_3649deed46db8db4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3649deed46db8db4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3649deed46db8db4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3649deed46db8db4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3649deed46db8db4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3649deed46db8db4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3649deed46db8db4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3649deed46db8db4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3649deed46db8db4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3649deed46db8db4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3649deed46db8db4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3649deed46db8db4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3649deed46db8db4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3649deed46db8db4)]
    fn reference_3649deed46db8db4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3649deed46db8db4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d46b6425324ed312(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D46B6425324ED312,
        GROUP_NAME,
        "count_rust_d_rwx_9_s_d46b6425324ed312"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d46b6425324ed312)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d46b6425324ed312)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d46b6425324ed312)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d46b6425324ed312)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d46b6425324ed312)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d46b6425324ed312)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d46b6425324ed312)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d46b6425324ed312)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d46b6425324ed312)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d46b6425324ed312)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d46b6425324ed312)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d46b6425324ed312)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d46b6425324ed312)]
    fn rust_d46b6425324ed312(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d46b6425324ed312"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d46b6425324ed312(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D46B6425324ED312,
        GROUP_NAME,
        "count_rust_d_rwx_9_s_d46b6425324ed312"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d46b6425324ed312)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d46b6425324ed312)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d46b6425324ed312)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d46b6425324ed312)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d46b6425324ed312)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d46b6425324ed312)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d46b6425324ed312)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d46b6425324ed312)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d46b6425324ed312)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d46b6425324ed312)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d46b6425324ed312)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d46b6425324ed312)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d46b6425324ed312)]
    fn reference_d46b6425324ed312(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d46b6425324ed312"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a8f146ee77ef414d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A8F146EE77EF414D,
        GROUP_NAME,
        "count_rust_translate_instant_s_s_a8f146ee77ef414d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a8f146ee77ef414d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a8f146ee77ef414d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a8f146ee77ef414d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a8f146ee77ef414d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a8f146ee77ef414d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a8f146ee77ef414d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a8f146ee77ef414d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a8f146ee77ef414d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a8f146ee77ef414d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a8f146ee77ef414d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a8f146ee77ef414d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a8f146ee77ef414d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a8f146ee77ef414d)]
    fn rust_a8f146ee77ef414d(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a8f146ee77ef414d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a8f146ee77ef414d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A8F146EE77EF414D,
        GROUP_NAME,
        "count_rust_translate_instant_s_s_a8f146ee77ef414d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a8f146ee77ef414d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a8f146ee77ef414d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a8f146ee77ef414d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a8f146ee77ef414d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a8f146ee77ef414d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a8f146ee77ef414d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a8f146ee77ef414d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a8f146ee77ef414d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a8f146ee77ef414d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a8f146ee77ef414d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a8f146ee77ef414d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a8f146ee77ef414d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a8f146ee77ef414d)]
    fn reference_a8f146ee77ef414d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a8f146ee77ef414d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aefea2cd1725ccf1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AEFEA2CD1725CCF1,
        GROUP_NAME,
        "count_rust_translate_instant_s_s_aefea2cd1725ccf1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aefea2cd1725ccf1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aefea2cd1725ccf1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aefea2cd1725ccf1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aefea2cd1725ccf1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aefea2cd1725ccf1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aefea2cd1725ccf1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aefea2cd1725ccf1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aefea2cd1725ccf1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aefea2cd1725ccf1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aefea2cd1725ccf1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aefea2cd1725ccf1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aefea2cd1725ccf1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aefea2cd1725ccf1)]
    fn rust_aefea2cd1725ccf1(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aefea2cd1725ccf1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aefea2cd1725ccf1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AEFEA2CD1725CCF1,
        GROUP_NAME,
        "count_rust_translate_instant_s_s_aefea2cd1725ccf1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aefea2cd1725ccf1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aefea2cd1725ccf1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aefea2cd1725ccf1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aefea2cd1725ccf1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aefea2cd1725ccf1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aefea2cd1725ccf1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aefea2cd1725ccf1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aefea2cd1725ccf1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aefea2cd1725ccf1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aefea2cd1725ccf1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aefea2cd1725ccf1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aefea2cd1725ccf1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aefea2cd1725ccf1)]
    fn reference_aefea2cd1725ccf1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aefea2cd1725ccf1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9b440f9eef5c0361(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9B440F9EEF5C0361,
        GROUP_NAME,
        "count_rust_x1b_8_x1b_x07_9b440f9eef5c0361"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9b440f9eef5c0361)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9b440f9eef5c0361)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9b440f9eef5c0361)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9b440f9eef5c0361)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9b440f9eef5c0361)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9b440f9eef5c0361)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9b440f9eef5c0361)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9b440f9eef5c0361)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9b440f9eef5c0361)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9b440f9eef5c0361)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9b440f9eef5c0361)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9b440f9eef5c0361)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9b440f9eef5c0361)]
    fn rust_9b440f9eef5c0361(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9b440f9eef5c0361"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9b440f9eef5c0361(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9B440F9EEF5C0361,
        GROUP_NAME,
        "count_rust_x1b_8_x1b_x07_9b440f9eef5c0361"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9b440f9eef5c0361)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9b440f9eef5c0361)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9b440f9eef5c0361)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9b440f9eef5c0361)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9b440f9eef5c0361)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9b440f9eef5c0361)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9b440f9eef5c0361)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9b440f9eef5c0361)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9b440f9eef5c0361)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9b440f9eef5c0361)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9b440f9eef5c0361)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9b440f9eef5c0361)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9b440f9eef5c0361)]
    fn reference_9b440f9eef5c0361(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9b440f9eef5c0361"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_20f03f243dfb9483(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_20F03F243DFB9483,
        GROUP_NAME,
        "count_rust_relationship_account_health_20f03f243dfb9483"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_20f03f243dfb9483)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_20f03f243dfb9483)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_20f03f243dfb9483)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_20f03f243dfb9483)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_20f03f243dfb9483)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_20f03f243dfb9483)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_20f03f243dfb9483)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_20f03f243dfb9483)]
    #[bench::space_run(args = (8usize), setup = setup_rust_20f03f243dfb9483)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_20f03f243dfb9483)]
    #[bench::alternating(args = (10usize), setup = setup_rust_20f03f243dfb9483)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_20f03f243dfb9483)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_20f03f243dfb9483)]
    fn rust_20f03f243dfb9483(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_20f03f243dfb9483"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_20f03f243dfb9483(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_20F03F243DFB9483,
        GROUP_NAME,
        "count_rust_relationship_account_health_20f03f243dfb9483"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_20f03f243dfb9483)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_20f03f243dfb9483)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_20f03f243dfb9483)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_20f03f243dfb9483)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_20f03f243dfb9483)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_20f03f243dfb9483)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_20f03f243dfb9483)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_20f03f243dfb9483)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_20f03f243dfb9483)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_20f03f243dfb9483)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_20f03f243dfb9483)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_20f03f243dfb9483)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_20f03f243dfb9483)]
    fn reference_20f03f243dfb9483(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_20f03f243dfb9483"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8dcaffea0c5f21e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8DCAFFEA0C5F21E0,
        GROUP_NAME,
        "count_rust_refusing_to_allow_without_8dcaffea0c5f21e0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8dcaffea0c5f21e0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8dcaffea0c5f21e0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8dcaffea0c5f21e0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8dcaffea0c5f21e0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8dcaffea0c5f21e0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8dcaffea0c5f21e0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8dcaffea0c5f21e0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8dcaffea0c5f21e0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8dcaffea0c5f21e0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8dcaffea0c5f21e0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8dcaffea0c5f21e0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8dcaffea0c5f21e0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8dcaffea0c5f21e0)]
    fn rust_8dcaffea0c5f21e0(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8dcaffea0c5f21e0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8dcaffea0c5f21e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8DCAFFEA0C5F21E0,
        GROUP_NAME,
        "count_rust_refusing_to_allow_without_8dcaffea0c5f21e0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8dcaffea0c5f21e0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8dcaffea0c5f21e0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8dcaffea0c5f21e0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8dcaffea0c5f21e0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8dcaffea0c5f21e0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8dcaffea0c5f21e0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8dcaffea0c5f21e0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8dcaffea0c5f21e0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8dcaffea0c5f21e0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8dcaffea0c5f21e0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8dcaffea0c5f21e0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8dcaffea0c5f21e0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8dcaffea0c5f21e0)]
    fn reference_8dcaffea0c5f21e0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8dcaffea0c5f21e0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2f563f26daa69eb8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2F563F26DAA69EB8, GROUP_NAME, "count_rust_n_2f563f26daa69eb8")]
    #[bench::empty(args = (0usize), setup = setup_rust_2f563f26daa69eb8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2f563f26daa69eb8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2f563f26daa69eb8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2f563f26daa69eb8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2f563f26daa69eb8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2f563f26daa69eb8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2f563f26daa69eb8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2f563f26daa69eb8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2f563f26daa69eb8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2f563f26daa69eb8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2f563f26daa69eb8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2f563f26daa69eb8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2f563f26daa69eb8)]
    fn rust_2f563f26daa69eb8(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2f563f26daa69eb8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f563f26daa69eb8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F563F26DAA69EB8,
        GROUP_NAME,
        "count_rust_n_2f563f26daa69eb8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f563f26daa69eb8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f563f26daa69eb8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f563f26daa69eb8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f563f26daa69eb8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f563f26daa69eb8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f563f26daa69eb8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f563f26daa69eb8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f563f26daa69eb8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f563f26daa69eb8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f563f26daa69eb8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f563f26daa69eb8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f563f26daa69eb8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f563f26daa69eb8)]
    fn reference_2f563f26daa69eb8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f563f26daa69eb8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_70b86ea6efa29e8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_70B86EA6EFA29E8A, GROUP_NAME, "count_rust_n_70b86ea6efa29e8a")]
    #[bench::empty(args = (0usize), setup = setup_rust_70b86ea6efa29e8a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_70b86ea6efa29e8a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_70b86ea6efa29e8a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_70b86ea6efa29e8a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_70b86ea6efa29e8a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_70b86ea6efa29e8a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_70b86ea6efa29e8a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_70b86ea6efa29e8a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_70b86ea6efa29e8a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_70b86ea6efa29e8a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_70b86ea6efa29e8a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_70b86ea6efa29e8a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_70b86ea6efa29e8a)]
    fn rust_70b86ea6efa29e8a(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_70b86ea6efa29e8a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_70b86ea6efa29e8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_70B86EA6EFA29E8A,
        GROUP_NAME,
        "count_rust_n_70b86ea6efa29e8a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_70b86ea6efa29e8a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_70b86ea6efa29e8a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_70b86ea6efa29e8a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_70b86ea6efa29e8a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_70b86ea6efa29e8a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_70b86ea6efa29e8a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_70b86ea6efa29e8a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_70b86ea6efa29e8a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_70b86ea6efa29e8a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_70b86ea6efa29e8a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_70b86ea6efa29e8a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_70b86ea6efa29e8a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_70b86ea6efa29e8a)]
    fn reference_70b86ea6efa29e8a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_70b86ea6efa29e8a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ba837586b2050667(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BA837586B2050667,
        GROUP_NAME,
        "count_rust_pattern_ba837586b2050667"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ba837586b2050667)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ba837586b2050667)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ba837586b2050667)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ba837586b2050667)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ba837586b2050667)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ba837586b2050667)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ba837586b2050667)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ba837586b2050667)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ba837586b2050667)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ba837586b2050667)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ba837586b2050667)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ba837586b2050667)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ba837586b2050667)]
    fn rust_ba837586b2050667(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ba837586b2050667"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ba837586b2050667(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BA837586B2050667,
        GROUP_NAME,
        "count_rust_pattern_ba837586b2050667"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ba837586b2050667)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ba837586b2050667)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ba837586b2050667)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ba837586b2050667)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ba837586b2050667)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ba837586b2050667)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ba837586b2050667)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ba837586b2050667)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ba837586b2050667)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ba837586b2050667)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ba837586b2050667)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ba837586b2050667)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ba837586b2050667)]
    fn reference_ba837586b2050667(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ba837586b2050667"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e4ede75a3ecaecf3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E4EDE75A3ECAECF3, GROUP_NAME, "count_rust_n_e4ede75a3ecaecf3")]
    #[bench::empty(args = (0usize), setup = setup_rust_e4ede75a3ecaecf3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e4ede75a3ecaecf3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e4ede75a3ecaecf3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e4ede75a3ecaecf3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e4ede75a3ecaecf3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e4ede75a3ecaecf3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e4ede75a3ecaecf3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e4ede75a3ecaecf3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e4ede75a3ecaecf3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e4ede75a3ecaecf3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e4ede75a3ecaecf3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e4ede75a3ecaecf3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e4ede75a3ecaecf3)]
    fn rust_e4ede75a3ecaecf3(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e4ede75a3ecaecf3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e4ede75a3ecaecf3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E4EDE75A3ECAECF3,
        GROUP_NAME,
        "count_rust_n_e4ede75a3ecaecf3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e4ede75a3ecaecf3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e4ede75a3ecaecf3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e4ede75a3ecaecf3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e4ede75a3ecaecf3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e4ede75a3ecaecf3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e4ede75a3ecaecf3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e4ede75a3ecaecf3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e4ede75a3ecaecf3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e4ede75a3ecaecf3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e4ede75a3ecaecf3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e4ede75a3ecaecf3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e4ede75a3ecaecf3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e4ede75a3ecaecf3)]
    fn reference_e4ede75a3ecaecf3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e4ede75a3ecaecf3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec0905d6986df19d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EC0905D6986DF19D, GROUP_NAME, "count_rust_n_ec0905d6986df19d")]
    #[bench::empty(args = (0usize), setup = setup_rust_ec0905d6986df19d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec0905d6986df19d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec0905d6986df19d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec0905d6986df19d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec0905d6986df19d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec0905d6986df19d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec0905d6986df19d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec0905d6986df19d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec0905d6986df19d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec0905d6986df19d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec0905d6986df19d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec0905d6986df19d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec0905d6986df19d)]
    fn rust_ec0905d6986df19d(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec0905d6986df19d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec0905d6986df19d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC0905D6986DF19D,
        GROUP_NAME,
        "count_rust_n_ec0905d6986df19d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec0905d6986df19d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec0905d6986df19d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec0905d6986df19d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec0905d6986df19d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec0905d6986df19d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec0905d6986df19d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec0905d6986df19d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec0905d6986df19d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec0905d6986df19d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec0905d6986df19d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec0905d6986df19d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec0905d6986df19d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec0905d6986df19d)]
    fn reference_ec0905d6986df19d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec0905d6986df19d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fdc7325d33029e25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FDC7325D33029E25, GROUP_NAME, "count_rust_n_fdc7325d33029e25")]
    #[bench::empty(args = (0usize), setup = setup_rust_fdc7325d33029e25)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fdc7325d33029e25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fdc7325d33029e25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fdc7325d33029e25)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fdc7325d33029e25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fdc7325d33029e25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fdc7325d33029e25)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fdc7325d33029e25)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fdc7325d33029e25)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fdc7325d33029e25)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fdc7325d33029e25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fdc7325d33029e25)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fdc7325d33029e25)]
    fn rust_fdc7325d33029e25(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fdc7325d33029e25"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fdc7325d33029e25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FDC7325D33029E25,
        GROUP_NAME,
        "count_rust_n_fdc7325d33029e25"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fdc7325d33029e25)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fdc7325d33029e25)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fdc7325d33029e25)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fdc7325d33029e25)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fdc7325d33029e25)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fdc7325d33029e25)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fdc7325d33029e25)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fdc7325d33029e25)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fdc7325d33029e25)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fdc7325d33029e25)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fdc7325d33029e25)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fdc7325d33029e25)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fdc7325d33029e25)]
    fn reference_fdc7325d33029e25(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fdc7325d33029e25"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ebdacd2f255303c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EBDACD2F255303C5, GROUP_NAME, "count_rust_w_w_ebdacd2f255303c5")]
    #[bench::empty(args = (0usize), setup = setup_rust_ebdacd2f255303c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ebdacd2f255303c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ebdacd2f255303c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ebdacd2f255303c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ebdacd2f255303c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ebdacd2f255303c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ebdacd2f255303c5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ebdacd2f255303c5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ebdacd2f255303c5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ebdacd2f255303c5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ebdacd2f255303c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ebdacd2f255303c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ebdacd2f255303c5)]
    fn rust_ebdacd2f255303c5(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ebdacd2f255303c5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ebdacd2f255303c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EBDACD2F255303C5,
        GROUP_NAME,
        "count_rust_w_w_ebdacd2f255303c5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ebdacd2f255303c5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ebdacd2f255303c5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ebdacd2f255303c5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ebdacd2f255303c5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ebdacd2f255303c5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ebdacd2f255303c5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ebdacd2f255303c5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ebdacd2f255303c5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ebdacd2f255303c5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ebdacd2f255303c5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ebdacd2f255303c5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ebdacd2f255303c5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ebdacd2f255303c5)]
    fn reference_ebdacd2f255303c5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ebdacd2f255303c5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3af6bf56682fc698(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3AF6BF56682FC698,
        GROUP_NAME,
        "count_rust_create_unique_index_constrai_3af6bf56682fc698"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3af6bf56682fc698)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3af6bf56682fc698)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3af6bf56682fc698)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3af6bf56682fc698)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3af6bf56682fc698)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3af6bf56682fc698)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3af6bf56682fc698)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3af6bf56682fc698)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3af6bf56682fc698)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3af6bf56682fc698)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3af6bf56682fc698)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3af6bf56682fc698)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3af6bf56682fc698)]
    fn rust_3af6bf56682fc698(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3af6bf56682fc698"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3af6bf56682fc698(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3AF6BF56682FC698,
        GROUP_NAME,
        "count_rust_create_unique_index_constrai_3af6bf56682fc698"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3af6bf56682fc698)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3af6bf56682fc698)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3af6bf56682fc698)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3af6bf56682fc698)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3af6bf56682fc698)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3af6bf56682fc698)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3af6bf56682fc698)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3af6bf56682fc698)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3af6bf56682fc698)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3af6bf56682fc698)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3af6bf56682fc698)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3af6bf56682fc698)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3af6bf56682fc698)]
    fn reference_3af6bf56682fc698(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3af6bf56682fc698"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_461b4a431f7e7c52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_461B4A431F7E7C52,
        GROUP_NAME,
        "count_rust_v_on_w_s_461b4a431f7e7c52"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_461b4a431f7e7c52)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_461b4a431f7e7c52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_461b4a431f7e7c52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_461b4a431f7e7c52)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_461b4a431f7e7c52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_461b4a431f7e7c52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_461b4a431f7e7c52)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_461b4a431f7e7c52)]
    #[bench::space_run(args = (8usize), setup = setup_rust_461b4a431f7e7c52)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_461b4a431f7e7c52)]
    #[bench::alternating(args = (10usize), setup = setup_rust_461b4a431f7e7c52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_461b4a431f7e7c52)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_461b4a431f7e7c52)]
    fn rust_461b4a431f7e7c52(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_461b4a431f7e7c52"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_461b4a431f7e7c52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_461B4A431F7E7C52,
        GROUP_NAME,
        "count_rust_v_on_w_s_461b4a431f7e7c52"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_461b4a431f7e7c52)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_461b4a431f7e7c52)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_461b4a431f7e7c52)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_461b4a431f7e7c52)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_461b4a431f7e7c52)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_461b4a431f7e7c52)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_461b4a431f7e7c52)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_461b4a431f7e7c52)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_461b4a431f7e7c52)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_461b4a431f7e7c52)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_461b4a431f7e7c52)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_461b4a431f7e7c52)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_461b4a431f7e7c52)]
    fn reference_461b4a431f7e7c52(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_461b4a431f7e7c52"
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
                criterion::BenchmarkId::new(RUST_5FCDC141666EF5F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5fcdc141666ef5f8(regime);
                    bencher.iter(|| rust_5fcdc141666ef5f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5FCDC141666EF5F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5fcdc141666ef5f8(regime);
                    bencher.iter(|| reference_5fcdc141666ef5f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_476D209234ADFFD9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_476d209234adffd9(regime);
                    bencher.iter(|| rust_476d209234adffd9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_476D209234ADFFD9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_476d209234adffd9(regime);
                    bencher.iter(|| reference_476d209234adffd9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B44E9C09C6B65D35.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b44e9c09c6b65d35(regime);
                    bencher.iter(|| rust_b44e9c09c6b65d35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B44E9C09C6B65D35.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b44e9c09c6b65d35(regime);
                    bencher.iter(|| reference_b44e9c09c6b65d35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3284EE414719D64D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3284ee414719d64d(regime);
                    bencher.iter(|| rust_3284ee414719d64d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3284EE414719D64D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3284ee414719d64d(regime);
                    bencher.iter(|| reference_3284ee414719d64d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C63E2E956DD54B60.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c63e2e956dd54b60(regime);
                    bencher.iter(|| rust_c63e2e956dd54b60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C63E2E956DD54B60.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c63e2e956dd54b60(regime);
                    bencher.iter(|| reference_c63e2e956dd54b60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C62106764C6C0A2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c62106764c6c0a2e(regime);
                    bencher.iter(|| rust_c62106764c6c0a2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C62106764C6C0A2E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c62106764c6c0a2e(regime);
                    bencher.iter(|| reference_c62106764c6c0a2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A259F649DF31D683.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a259f649df31d683(regime);
                    bencher.iter(|| rust_a259f649df31d683(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A259F649DF31D683.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a259f649df31d683(regime);
                    bencher.iter(|| reference_a259f649df31d683(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5032DD3381632C25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5032dd3381632c25(regime);
                    bencher.iter(|| rust_5032dd3381632c25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5032DD3381632C25.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5032dd3381632c25(regime);
                    bencher.iter(|| reference_5032dd3381632c25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_87C049630FD8DCBC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_87c049630fd8dcbc(regime);
                    bencher.iter(|| rust_87c049630fd8dcbc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_87C049630FD8DCBC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_87c049630fd8dcbc(regime);
                    bencher.iter(|| reference_87c049630fd8dcbc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1DB37C23E2D8E8AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1db37c23e2d8e8ab(regime);
                    bencher.iter(|| rust_1db37c23e2d8e8ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1DB37C23E2D8E8AB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1db37c23e2d8e8ab(regime);
                    bencher.iter(|| reference_1db37c23e2d8e8ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9F5FDA9179BFDEE2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9f5fda9179bfdee2(regime);
                    bencher.iter(|| rust_9f5fda9179bfdee2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9F5FDA9179BFDEE2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9f5fda9179bfdee2(regime);
                    bencher.iter(|| reference_9f5fda9179bfdee2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8651C3F0C0582F79.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8651c3f0c0582f79(regime);
                    bencher.iter(|| rust_8651c3f0c0582f79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8651C3F0C0582F79.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8651c3f0c0582f79(regime);
                    bencher.iter(|| reference_8651c3f0c0582f79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_876A7B4F21C18B1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_876a7b4f21c18b1f(regime);
                    bencher.iter(|| rust_876a7b4f21c18b1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_876A7B4F21C18B1F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_876a7b4f21c18b1f(regime);
                    bencher.iter(|| reference_876a7b4f21c18b1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BC2C725CEF7E7CBD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bc2c725cef7e7cbd(regime);
                    bencher.iter(|| rust_bc2c725cef7e7cbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BC2C725CEF7E7CBD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bc2c725cef7e7cbd(regime);
                    bencher.iter(|| reference_bc2c725cef7e7cbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_86D381B94F660F7D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_86d381b94f660f7d(regime);
                    bencher.iter(|| rust_86d381b94f660f7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_86D381B94F660F7D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_86d381b94f660f7d(regime);
                    bencher.iter(|| reference_86d381b94f660f7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_16A1138A80BD3EC6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_16a1138a80bd3ec6(regime);
                    bencher.iter(|| rust_16a1138a80bd3ec6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_16A1138A80BD3EC6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_16a1138a80bd3ec6(regime);
                    bencher.iter(|| reference_16a1138a80bd3ec6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3649DEED46DB8DB4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3649deed46db8db4(regime);
                    bencher.iter(|| rust_3649deed46db8db4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3649DEED46DB8DB4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3649deed46db8db4(regime);
                    bencher.iter(|| reference_3649deed46db8db4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D46B6425324ED312.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d46b6425324ed312(regime);
                    bencher.iter(|| rust_d46b6425324ed312(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D46B6425324ED312.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d46b6425324ed312(regime);
                    bencher.iter(|| reference_d46b6425324ed312(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A8F146EE77EF414D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a8f146ee77ef414d(regime);
                    bencher.iter(|| rust_a8f146ee77ef414d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A8F146EE77EF414D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a8f146ee77ef414d(regime);
                    bencher.iter(|| reference_a8f146ee77ef414d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AEFEA2CD1725CCF1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aefea2cd1725ccf1(regime);
                    bencher.iter(|| rust_aefea2cd1725ccf1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AEFEA2CD1725CCF1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aefea2cd1725ccf1(regime);
                    bencher.iter(|| reference_aefea2cd1725ccf1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9B440F9EEF5C0361.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9b440f9eef5c0361(regime);
                    bencher.iter(|| rust_9b440f9eef5c0361(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9B440F9EEF5C0361.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9b440f9eef5c0361(regime);
                    bencher.iter(|| reference_9b440f9eef5c0361(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_20F03F243DFB9483.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_20f03f243dfb9483(regime);
                    bencher.iter(|| rust_20f03f243dfb9483(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_20F03F243DFB9483.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_20f03f243dfb9483(regime);
                    bencher.iter(|| reference_20f03f243dfb9483(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8DCAFFEA0C5F21E0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8dcaffea0c5f21e0(regime);
                    bencher.iter(|| rust_8dcaffea0c5f21e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8DCAFFEA0C5F21E0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8dcaffea0c5f21e0(regime);
                    bencher.iter(|| reference_8dcaffea0c5f21e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2F563F26DAA69EB8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2f563f26daa69eb8(regime);
                    bencher.iter(|| rust_2f563f26daa69eb8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F563F26DAA69EB8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f563f26daa69eb8(regime);
                    bencher.iter(|| reference_2f563f26daa69eb8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_70B86EA6EFA29E8A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_70b86ea6efa29e8a(regime);
                    bencher.iter(|| rust_70b86ea6efa29e8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_70B86EA6EFA29E8A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_70b86ea6efa29e8a(regime);
                    bencher.iter(|| reference_70b86ea6efa29e8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BA837586B2050667.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ba837586b2050667(regime);
                    bencher.iter(|| rust_ba837586b2050667(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BA837586B2050667.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ba837586b2050667(regime);
                    bencher.iter(|| reference_ba837586b2050667(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E4EDE75A3ECAECF3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e4ede75a3ecaecf3(regime);
                    bencher.iter(|| rust_e4ede75a3ecaecf3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E4EDE75A3ECAECF3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e4ede75a3ecaecf3(regime);
                    bencher.iter(|| reference_e4ede75a3ecaecf3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC0905D6986DF19D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec0905d6986df19d(regime);
                    bencher.iter(|| rust_ec0905d6986df19d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC0905D6986DF19D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec0905d6986df19d(regime);
                    bencher.iter(|| reference_ec0905d6986df19d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FDC7325D33029E25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fdc7325d33029e25(regime);
                    bencher.iter(|| rust_fdc7325d33029e25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FDC7325D33029E25.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fdc7325d33029e25(regime);
                    bencher.iter(|| reference_fdc7325d33029e25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EBDACD2F255303C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ebdacd2f255303c5(regime);
                    bencher.iter(|| rust_ebdacd2f255303c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EBDACD2F255303C5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ebdacd2f255303c5(regime);
                    bencher.iter(|| reference_ebdacd2f255303c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3AF6BF56682FC698.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3af6bf56682fc698(regime);
                    bencher.iter(|| rust_3af6bf56682fc698(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3AF6BF56682FC698.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3af6bf56682fc698(regime);
                    bencher.iter(|| reference_3af6bf56682fc698(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_461B4A431F7E7C52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_461b4a431f7e7c52(regime);
                    bencher.iter(|| rust_461b4a431f7e7c52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_461B4A431F7E7C52.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_461b4a431f7e7c52(regime);
                    bencher.iter(|| reference_461b4a431f7e7c52(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_5FCDC141666EF5F8 , REFERENCE_5FCDC141666EF5F8 , RUST_476D209234ADFFD9 , REFERENCE_476D209234ADFFD9 , RUST_B44E9C09C6B65D35 , REFERENCE_B44E9C09C6B65D35 , RUST_3284EE414719D64D , REFERENCE_3284EE414719D64D , RUST_C63E2E956DD54B60 , REFERENCE_C63E2E956DD54B60 , RUST_C62106764C6C0A2E , REFERENCE_C62106764C6C0A2E , RUST_A259F649DF31D683 , REFERENCE_A259F649DF31D683 , RUST_5032DD3381632C25 , REFERENCE_5032DD3381632C25 , RUST_87C049630FD8DCBC , REFERENCE_87C049630FD8DCBC , RUST_1DB37C23E2D8E8AB , REFERENCE_1DB37C23E2D8E8AB , RUST_9F5FDA9179BFDEE2 , REFERENCE_9F5FDA9179BFDEE2 , RUST_8651C3F0C0582F79 , REFERENCE_8651C3F0C0582F79 , RUST_876A7B4F21C18B1F , REFERENCE_876A7B4F21C18B1F , RUST_BC2C725CEF7E7CBD , REFERENCE_BC2C725CEF7E7CBD , RUST_86D381B94F660F7D , REFERENCE_86D381B94F660F7D , RUST_16A1138A80BD3EC6 , REFERENCE_16A1138A80BD3EC6 , RUST_3649DEED46DB8DB4 , REFERENCE_3649DEED46DB8DB4 , RUST_D46B6425324ED312 , REFERENCE_D46B6425324ED312 , RUST_A8F146EE77EF414D , REFERENCE_A8F146EE77EF414D , RUST_AEFEA2CD1725CCF1 , REFERENCE_AEFEA2CD1725CCF1 , RUST_9B440F9EEF5C0361 , REFERENCE_9B440F9EEF5C0361 , RUST_20F03F243DFB9483 , REFERENCE_20F03F243DFB9483 , RUST_8DCAFFEA0C5F21E0 , REFERENCE_8DCAFFEA0C5F21E0 , RUST_2F563F26DAA69EB8 , REFERENCE_2F563F26DAA69EB8 , RUST_70B86EA6EFA29E8A , REFERENCE_70B86EA6EFA29E8A , RUST_BA837586B2050667 , REFERENCE_BA837586B2050667 , RUST_E4EDE75A3ECAECF3 , REFERENCE_E4EDE75A3ECAECF3 , RUST_EC0905D6986DF19D , REFERENCE_EC0905D6986DF19D , RUST_FDC7325D33029E25 , REFERENCE_FDC7325D33029E25 , RUST_EBDACD2F255303C5 , REFERENCE_EBDACD2F255303C5 , RUST_3AF6BF56682FC698 , REFERENCE_3AF6BF56682FC698 , RUST_461B4A431F7E7C52 , REFERENCE_461B4A431F7E7C52] , } , } ,);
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
