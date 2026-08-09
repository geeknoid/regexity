//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_alternation_unicode_anchored_001";
regexity::regex!(
    Native0,
    "^(\\w+\\ \\/[\\w\\/-]*|\\/[\\w\\/-]*|^\\w+\\:\\w+|\\*\\:\\w+|\\w+)$",
    dialect = Go
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "^(\\w+\\ \\/[\\w\\/-]*|\\/[\\w\\/-]*|^\\w+\\:\\w+|\\*\\:\\w+|\\w+)$",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^(?i)((UN)?LICEN(S|C)E|COPYING).*$", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^(?i)((UN)?LICEN(S|C)E|COPYING).*$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^(?i)((UN)?LICEN(S|C)E|COPYING|README|NOTICE).*$",
    dialect = Go
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^(?i)((UN)?LICEN(S|C)E|COPYING|README|NOTICE).*$",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^(\\d{12}|ou-[0-9a-z]{4,32}-[0-9a-z]{8,32}|r-[0-9a-z]{4,32})$",
    dialect = Go
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "^(\\d{12}|ou-[0-9a-z]{4,32}-[0-9a-z]{8,32}|r-[0-9a-z]{4,32})$",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^(index\\.m3u8|stream_\\d+\\.m3u8|init\\.mp4|init_\\d+\\.mp4|stream_\\d+\\.m4s|stream_\\d+_\\d+\\.m4s)$",
    dialect = Go
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^(index\\.m3u8|stream_\\d+\\.m3u8|init\\.mp4|init_\\d+\\.mp4|stream_\\d+\\.m4s|stream_\\d+_\\d+\\.m4s)$",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^(ok|FAIL)\\s+(\\S+)\\s+(\\S+)\\s*$", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^(ok|FAIL)\\s+(\\S+)\\s+(\\S+)\\s*$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^(SMART overall-health self-assessment test result|SMART Health Status):\\s+(\\w+).*$",
    dialect = Go
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "^(SMART overall-health self-assessment test result|SMART Health Status):\\s+(\\w+).*$",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^(Device Model|Product|Model Number):\\s+(.*)$",
    dialect = Go
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^(Device Model|Product|Model Number):\\s+(.*)$",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^(eval |eval_fail |eval_warn |eval_info |eval_ordered )(.*)$",
    dialect = Go
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "^(eval |eval_fail |eval_warn |eval_info |eval_ordered )(.*)$",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "(?i)^(问题|答案|回答|user|assistant|Q|A|Question|Answer|问|答)[\\t:： ]+",
    dialect = Go
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "(?i)^(问题|答案|回答|user|assistant|Q|A|Question|Answer|问|答)[\\t:： ]+",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "(?i)^(;|,| )+(?:proto=)(https|http)",
    dialect = Go
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "(?i)^(;|,| )+(?:proto=)(https|http)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^[^.]+\\.dkr[.-]ecr(?:-fips)?\\.([^.]+)\\.(?:amazonaws\\.com(?:\\.cn)?|sc2s\\.sgov\\.gov|c2s\\.ic\\.gov|on\\.aws)$",
    dialect = Go
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^[^.]+\\.dkr[.-]ecr(?:-fips)?\\.([^.]+)\\.(?:amazonaws\\.com(?:\\.cn)?|sc2s\\.sgov\\.gov|c2s\\.ic\\.gov|on\\.aws)$",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^.+ · (init|plan (\\+\\d+ ~\\d+ -\\d+|no changes)|planned teardown -\\d+|applied (\\+\\d+ ~\\d+ -\\d+|no changes)|destroyed -\\d+|promoted)$",
    dialect = Go
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^.+ · (init|plan (\\+\\d+ ~\\d+ -\\d+|no changes)|planned teardown -\\d+|applied (\\+\\d+ ~\\d+ -\\d+|no changes)|destroyed -\\d+|promoted)$",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^[0-9a-f]{40}:(?:internal|tests|docs)/[^:]+:generic-api-key:[1-9][0-9]*$",
    dialect = Go
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^[0-9a-f]{40}:(?:internal|tests|docs)/[^:]+:generic-api-key:[1-9][0-9]*$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(?i)^\\s*(copyright\\s*(?:©|\\(c\\)|&copy;|19|20).*)$",
    dialect = Go
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "(?i)^\\s*(copyright\\s*(?:©|\\(c\\)|&copy;|19|20).*)$",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "(?i)^\\s*([0-9]*\\.?[0-9]+)\\s*(GHz|G|MHz|M|kHz|k)?\\s*$",
    dialect = Go
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "(?i)^\\s*([0-9]*\\.?[0-9]+)\\s*(GHz|G|MHz|M|kHz|k)?\\s*$",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^\\s*(ls|cd|pwd|cat|head|tail|echo|grep|rg|find|which|wc|sed|awk|sleep|mkdir|rm|cp|mv|chmod|export|source|touch|open|printf)\\b",
    dialect = Go
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "^\\s*(ls|cd|pwd|cat|head|tail|echo|grep|rg|find|which|wc|sed|awk|sleep|mkdir|rm|cp|mv|chmod|export|source|touch|open|printf)\\b",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "(?i)^\\s*[\"']?(name|displayName|version|author)[\"']?\\s*:\\s*(.*?)\\s*,?\\s*$",
    dialect = Go
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "(?i)^\\s*[\"']?(name|displayName|version|author)[\"']?\\s*:\\s*(.*?)\\s*,?\\s*$",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "(?i)^\\s*\\*?\\s*([-_]{5,}|-{2,}.+-{2,}|original message|forwarded message)\\s*\\*?\\s*$",
    dialect = Go
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "(?i)^\\s*\\*?\\s*([-_]{5,}|-{2,}.+-{2,}|original message|forwarded message)\\s*\\*?\\s*$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^.*\\.(yaml|yml|json|jsonnet)$", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^.*\\.(yaml|yml|json|jsonnet)$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^((release|ci)/)?([-\\w.+]+)$", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^((release|ci)/)?([-\\w.+]+)$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "^(error: )?(error validating|error when creating|error when creating) \"\\S+\": ",
    dialect = Go
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "^(error: )?(error validating|error when creating|error when creating) \"\\S+\": ",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^(/)?src/((src|META-INF)/.*|(build\\.gradle|settings\\.gradle|pom\\.xml))",
    dialect = Go
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^(/)?src/((src|META-INF)/.*|(build\\.gradle|settings\\.gradle|pom\\.xml))",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^(>=|<=|>|<|==|!=|=)?\\s*([0-9]+[0-9a-zA-Z.\\-+~:_^]*)$",
    dialect = Go
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^(>=|<=|>|<|==|!=|=)?\\s*([0-9]+[0-9a-zA-Z.\\-+~:_^]*)$",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "(?i)^SHOW\\s+CREATE\\s+(TABLE|VIEW)\\s+(.+)$",
    dialect = Go
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "(?i)^SHOW\\s+CREATE\\s+(TABLE|VIEW)\\s+(.+)$",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^/([^/]+)/([^/]+)/(?:issues|pull)/(\\d+)",
    dialect = Go
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "^/([^/]+)/([^/]+)/(?:issues|pull)/(\\d+)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^remote: (Create a pull request.*by visiting|[[:space:]]*https://.*/pull/new/).*\n?$",
    dialect = Go
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^remote: (Create a pull request.*by visiting|[[:space:]]*https://.*/pull/new/).*\n?$",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^\\((\\d+|\\*)\\)\\s+(.+)$", dialect = Go);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^\\((\\d+|\\*)\\)\\s+(.+)$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^#([\\da-fA-F]{3}|[\\da-fA-F]{6})$", dialect = Go);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^#([\\da-fA-F]{3}|[\\da-fA-F]{6})$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "^Up (Less than a second|\\d+ seconds?|About a minute)",
    dialect = Go
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "^Up (Less than a second|\\d+ seconds?|About a minute)",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "^--- (BENCH|SKIP|FAIL):\\s+(\\S+)\\s*$",
    dialect = Go
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "^--- (BENCH|SKIP|FAIL):\\s+(\\S+)\\s*$",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^cache\\.monitor\\..+?\\.(name|vcpus|bank_count)$",
    dialect = Go
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "^cache\\.monitor\\..+?\\.(name|vcpus|bank_count)$",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 10086usize,
        id: "1cd720850be869bc",
        pattern: "^(\\w+\\ \\/[\\w\\/-]*|\\/[\\w\\/-]*|^\\w+\\:\\w+|\\*\\:\\w+|\\w+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/pocketbase/pocketbase/blob/bc8ffed4e7265a70a6e8de76c0b0b48b945e19ef/core/settings_model.go",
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
        index: 9508usize,
        id: "63b64efda80f54c0",
        pattern: "^(?i)((UN)?LICEN(S|C)E|COPYING).*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/build/generate-go-licenses.go",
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
        index: 9509usize,
        id: "003cf62411402e6a",
        pattern: "^(?i)((UN)?LICEN(S|C)E|COPYING|README|NOTICE).*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/fanal/analyzer/language/golang/mod/mod.go",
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
        index: 16205usize,
        id: "d5b11c27479e086f",
        pattern: "^(\\d{12}|ou-[0-9a-z]{4,32}-[0-9a-z]{8,32}|r-[0-9a-z]{4,32})$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/lacework/go-sdk/blob/32db85e6ede7c6b90b63ec2ad6589fe14978555e/lwgenerate/aws/aws.go#L1238",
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
        index: 16148usize,
        id: "251006177cb9c1c2",
        pattern: "^(index\\.m3u8|stream_\\d+\\.m3u8|init\\.mp4|init_\\d+\\.mp4|stream_\\d+\\.m4s|stream_\\d+_\\d+\\.m4s)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Einlanzerous/argosy/blob/635e594d18ba0365786f6f9b490cd049f2284cf5/internal/library/transcode.go#L25",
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
        index: 16404usize,
        id: "e761792e108a08f5",
        pattern: "^(ok|FAIL)\\s+(\\S+)\\s+(\\S+)\\s*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/test-infra/blob/5ac82dcc21be4d390f90297e23d722c75c2d8117/pkg/benchmarkjunit/parse.go#L39",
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
        index: 9597usize,
        id: "5010606dff48673b",
        pattern: "^(SMART overall-health self-assessment test result|SMART Health Status):\\s+(\\w+).*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/smart/smart.go",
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
        index: 9545usize,
        id: "d15486d354786087",
        pattern: "^(Device Model|Product|Model Number):\\s+(.*)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/smart/smart.go",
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
        index: 10137usize,
        id: "4f1d7e009491ca16",
        pattern: "^(eval |eval_fail |eval_warn |eval_info |eval_ordered )(.*)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/prometheus/prometheus/blob/439e705d3585fe6cdb0186ce1fb46130c08c5a1b/promql/promqltest/test_migrate.go",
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
        index: 16630usize,
        id: "cfa0975a89af662a",
        pattern: "(?i)^(问题|答案|回答|user|assistant|Q|A|Question|Answer|问|答)[\\t:： ]+",
        engine: "Go regexp (RE2)",
        url: "https://github.com/infiniflow/ragflow/blob/fc62487e39784d35d7450f1552d15daab8e073a7/internal/ingestion/component/chunker/qa.go#L183",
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
        index: 1522usize,
        id: "4c33209ab0552824",
        pattern: "(?i)^(;|,| )+(?:proto=)(https|http)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/minio/minio/blob/7aac2a2c5b7c882e68c1ce017d8256be2feea27f/internal/handlers/proxy.go",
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
        index: 11347usize,
        id: "3490a27f4de82d3a",
        pattern: "^[^.]+\\.dkr[.-]ecr(?:-fips)?\\.([^.]+)\\.(?:amazonaws\\.com(?:\\.cn)?|sc2s\\.sgov\\.gov|c2s\\.ic\\.gov|on\\.aws)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/fanal/image/registry/ecr/ecr.go",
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
        index: 16038usize,
        id: "7f89ad9fb1ba9735",
        pattern: "^.+ · (init|plan (\\+\\d+ ~\\d+ -\\d+|no changes)|planned teardown -\\d+|applied (\\+\\d+ ~\\d+ -\\d+|no changes)|destroyed -\\d+|promoted)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/turfbuild/turf/blob/7107a16dd3f9f5fd577b030a5cfd51c657118e8b/sessiontitle.go#L150",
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
        index: 16174usize,
        id: "f8dba3076e3eb69f",
        pattern: "^[0-9a-f]{40}:(?:internal|tests|docs)/[^:]+:generic-api-key:[1-9][0-9]*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/yashmahajan11234567/Real-Time-Balance-Visibility-in-Microservice-Based-Money-Transfers/blob/7909d0466fe191f0fc4552e3bd269b04ad188333/tests/contract/supply_chain_contract_test.go#L123",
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
        index: 1577usize,
        id: "2711bd97c137f54f",
        pattern: "(?i)^\\s*(copyright\\s*(?:©|\\(c\\)|&copy;|19|20).*)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/syncthing/syncthing/blob/9af3c75f377c51a7e3f285704025385104d8f428/script/copyrights.go",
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
        index: 16470usize,
        id: "d96fcc3dcb6a8694",
        pattern: "(?i)^\\s*([0-9]*\\.?[0-9]+)\\s*(GHz|G|MHz|M|kHz|k)?\\s*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/containers/nri-plugins/blob/1adfeb7a3f5287530e6e5ee8096b35979c960283/pkg/apis/config/v1alpha1/resmgr/policy/frequency.go#L54",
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
        index: 16559usize,
        id: "d4f503f08034b36e",
        pattern: "^\\s*(ls|cd|pwd|cat|head|tail|echo|grep|rg|find|which|wc|sed|awk|sleep|mkdir|rm|cp|mv|chmod|export|source|touch|open|printf)\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/vshulcz/deja-vu/blob/78f6d639e6caf4d722a77806cd5cff13b535dc5b/internal/sources/claude_decode.go#L486",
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
        index: 15940usize,
        id: "0af0bf33b7f38008",
        pattern: "(?i)^\\s*[\"']?(name|displayName|version|author)[\"']?\\s*:\\s*(.*?)\\s*,?\\s*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/ahdg6/java-game-launcher/blob/1dc69017ea7c3194e3bb986852160e4f8167a6a4/internal/mindustry/mods.go#L348",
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
        index: 1578usize,
        id: "55e8ba682563b6ce",
        pattern: "(?i)^\\s*\\*?\\s*([-_]{5,}|-{2,}.+-{2,}|original message|forwarded message)\\s*\\*?\\s*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/services/mailer/incoming/reply.go",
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
        index: 10392usize,
        id: "158a8cb6d579fc1a",
        pattern: "^.*\\.(yaml|yml|json|jsonnet)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/reposerver/repository/repository.go",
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
        index: 8818usize,
        id: "40ab91c5cbbdb9e9",
        pattern: "^((release|ci)/)?([-\\w.+]+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/kubernetes/blob/fbb9a10c7a0469a6f076873289e18bd680402c80/cmd/kubeadm/app/util/version.go",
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
        index: 10135usize,
        id: "b782ca8ea2d6b837",
        pattern: "^(error: )?(error validating|error when creating|error when creating) \"\\S+\": ",
        engine: "Go regexp (RE2)",
        url: "https://github.com/argoproj/argo-cd/blob/1214aeda6bb23a02bf91427c587112899f3a73ea/gitops-engine/pkg/utils/kube/kube.go",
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
        index: 16227usize,
        id: "32600582a7a113ae",
        pattern: "^(/)?src/((src|META-INF)/.*|(build\\.gradle|settings\\.gradle|pom\\.xml))",
        engine: "Go regexp (RE2)",
        url: "https://github.com/fabric-creed/fabric/blob/0334d52827d11bdb3b6352cc8cc0cf624f81e753/core/chaincode/platforms/java/platform.go#L48",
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
        index: 8988usize,
        id: "a3bccf98789a8e6a",
        pattern: "^(>=|<=|>|<|==|!=|=)?\\s*([0-9]+[0-9a-zA-Z.\\-+~:_^]*)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/aquasecurity/trivy/blob/dc3c56eed58ab21c7e08d26757c517bc946a86c5/pkg/detector/ospkg/version/constraint.go",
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
        index: 16121usize,
        id: "fcefce9dd1dab2a9",
        pattern: "(?i)^SHOW\\s+CREATE\\s+(TABLE|VIEW)\\s+(.+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/PostHog/duckgres/blob/388bebd811f9ef95305c5e3d24470b44a0a687de/transpiler/show_create.go#L11",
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
        index: 10426usize,
        id: "33785a3215bfe3ce",
        pattern: "^/([^/]+)/([^/]+)/(?:issues|pull)/(\\d+)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cli/cli/blob/cc831722b71c3fc1603e6473bd1d9da27c0605e5/pkg/cmd/issue/shared/lookup.go",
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
        index: 12827usize,
        id: "5cdb531ba5ede397",
        pattern: "^remote: (Create a pull request.*by visiting|[[:space:]]*https://.*/pull/new/).*\n?$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cli/cli/blob/cc831722b71c3fc1603e6473bd1d9da27c0605e5/pkg/cmd/pr/create/create.go",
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
        index: 16048usize,
        id: "656de044fdd8970e",
        pattern: "^\\((\\d+|\\*)\\)\\s+(.+)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/WongLoki/DJ4Hub/blob/5eb9a226459a156040dbe3c812b36a63bbd0c98e/cmd/dj4ghub-macos/activate_darwin.go#L176",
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
        index: 8681usize,
        id: "1973eafe43d961ee",
        pattern: "^#([\\da-fA-F]{3}|[\\da-fA-F]{6})$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/label/label.go",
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
        index: 15768usize,
        id: "0e61c88bd891fe3b",
        pattern: "^Up (Less than a second|\\d+ seconds?|About a minute)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/onyx-dot-app/onyx/blob/3f11d9ef3492f8beb3d8ae9895e8980f6c589712/cli/internal/deploy/install/status.go#L319",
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
        index: 16406usize,
        id: "e353586141557282",
        pattern: "^--- (BENCH|SKIP|FAIL):\\s+(\\S+)\\s*$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kubernetes/test-infra/blob/5ac82dcc21be4d390f90297e23d722c75c2d8117/pkg/benchmarkjunit/parse.go#L50",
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
        index: 12414usize,
        id: "6311c42607d5d9c4",
        pattern: "^cache\\.monitor\\..+?\\.(name|vcpus|bank_count)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/libvirt/libvirt_metric_format.go",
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
    fn setup_rust_1cd720850be869bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1CD720850BE869BC,
        GROUP_NAME,
        "count_rust_w_w_w_w_1cd720850be869bc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1cd720850be869bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1cd720850be869bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1cd720850be869bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1cd720850be869bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1cd720850be869bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1cd720850be869bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1cd720850be869bc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1cd720850be869bc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1cd720850be869bc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1cd720850be869bc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1cd720850be869bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1cd720850be869bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1cd720850be869bc)]
    fn rust_1cd720850be869bc(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1cd720850be869bc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1cd720850be869bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1CD720850BE869BC,
        GROUP_NAME,
        "count_rust_w_w_w_w_1cd720850be869bc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1cd720850be869bc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1cd720850be869bc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1cd720850be869bc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1cd720850be869bc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1cd720850be869bc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1cd720850be869bc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1cd720850be869bc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1cd720850be869bc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1cd720850be869bc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1cd720850be869bc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1cd720850be869bc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1cd720850be869bc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1cd720850be869bc)]
    fn reference_1cd720850be869bc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1cd720850be869bc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_63b64efda80f54c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_63B64EFDA80F54C0,
        GROUP_NAME,
        "count_rust_i_un_licen_s_63b64efda80f54c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_63b64efda80f54c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_63b64efda80f54c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_63b64efda80f54c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_63b64efda80f54c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_63b64efda80f54c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_63b64efda80f54c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_63b64efda80f54c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_63b64efda80f54c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_63b64efda80f54c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_63b64efda80f54c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_63b64efda80f54c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_63b64efda80f54c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_63b64efda80f54c0)]
    fn rust_63b64efda80f54c0(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_63b64efda80f54c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_63b64efda80f54c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_63B64EFDA80F54C0,
        GROUP_NAME,
        "count_rust_i_un_licen_s_63b64efda80f54c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_63b64efda80f54c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_63b64efda80f54c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_63b64efda80f54c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_63b64efda80f54c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_63b64efda80f54c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_63b64efda80f54c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_63b64efda80f54c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_63b64efda80f54c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_63b64efda80f54c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_63b64efda80f54c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_63b64efda80f54c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_63b64efda80f54c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_63b64efda80f54c0)]
    fn reference_63b64efda80f54c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_63b64efda80f54c0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_003cf62411402e6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_003CF62411402E6A,
        GROUP_NAME,
        "count_rust_i_un_licen_s_003cf62411402e6a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_003cf62411402e6a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_003cf62411402e6a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_003cf62411402e6a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_003cf62411402e6a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_003cf62411402e6a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_003cf62411402e6a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_003cf62411402e6a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_003cf62411402e6a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_003cf62411402e6a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_003cf62411402e6a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_003cf62411402e6a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_003cf62411402e6a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_003cf62411402e6a)]
    fn rust_003cf62411402e6a(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_003cf62411402e6a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_003cf62411402e6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_003CF62411402E6A,
        GROUP_NAME,
        "count_rust_i_un_licen_s_003cf62411402e6a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_003cf62411402e6a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_003cf62411402e6a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_003cf62411402e6a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_003cf62411402e6a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_003cf62411402e6a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_003cf62411402e6a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_003cf62411402e6a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_003cf62411402e6a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_003cf62411402e6a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_003cf62411402e6a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_003cf62411402e6a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_003cf62411402e6a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_003cf62411402e6a)]
    fn reference_003cf62411402e6a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_003cf62411402e6a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d5b11c27479e086f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D5B11C27479E086F,
        GROUP_NAME,
        "count_rust_d_12_ou_0_d5b11c27479e086f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d5b11c27479e086f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d5b11c27479e086f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d5b11c27479e086f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d5b11c27479e086f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d5b11c27479e086f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d5b11c27479e086f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d5b11c27479e086f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d5b11c27479e086f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d5b11c27479e086f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d5b11c27479e086f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d5b11c27479e086f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d5b11c27479e086f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d5b11c27479e086f)]
    fn rust_d5b11c27479e086f(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d5b11c27479e086f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d5b11c27479e086f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D5B11C27479E086F,
        GROUP_NAME,
        "count_rust_d_12_ou_0_d5b11c27479e086f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d5b11c27479e086f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d5b11c27479e086f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d5b11c27479e086f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d5b11c27479e086f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d5b11c27479e086f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d5b11c27479e086f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d5b11c27479e086f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d5b11c27479e086f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d5b11c27479e086f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d5b11c27479e086f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d5b11c27479e086f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d5b11c27479e086f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d5b11c27479e086f)]
    fn reference_d5b11c27479e086f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d5b11c27479e086f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_251006177cb9c1c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_251006177CB9C1C2,
        GROUP_NAME,
        "count_rust_index_m3u8_stream_d_251006177cb9c1c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_251006177cb9c1c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_251006177cb9c1c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_251006177cb9c1c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_251006177cb9c1c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_251006177cb9c1c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_251006177cb9c1c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_251006177cb9c1c2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_251006177cb9c1c2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_251006177cb9c1c2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_251006177cb9c1c2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_251006177cb9c1c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_251006177cb9c1c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_251006177cb9c1c2)]
    fn rust_251006177cb9c1c2(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_251006177cb9c1c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_251006177cb9c1c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_251006177CB9C1C2,
        GROUP_NAME,
        "count_rust_index_m3u8_stream_d_251006177cb9c1c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_251006177cb9c1c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_251006177cb9c1c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_251006177cb9c1c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_251006177cb9c1c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_251006177cb9c1c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_251006177cb9c1c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_251006177cb9c1c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_251006177cb9c1c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_251006177cb9c1c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_251006177cb9c1c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_251006177cb9c1c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_251006177cb9c1c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_251006177cb9c1c2)]
    fn reference_251006177cb9c1c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_251006177cb9c1c2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e761792e108a08f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E761792E108A08F5,
        GROUP_NAME,
        "count_rust_ok_fail_s_s_e761792e108a08f5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e761792e108a08f5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e761792e108a08f5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e761792e108a08f5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e761792e108a08f5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e761792e108a08f5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e761792e108a08f5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e761792e108a08f5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e761792e108a08f5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e761792e108a08f5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e761792e108a08f5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e761792e108a08f5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e761792e108a08f5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e761792e108a08f5)]
    fn rust_e761792e108a08f5(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e761792e108a08f5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e761792e108a08f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E761792E108A08F5,
        GROUP_NAME,
        "count_rust_ok_fail_s_s_e761792e108a08f5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e761792e108a08f5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e761792e108a08f5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e761792e108a08f5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e761792e108a08f5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e761792e108a08f5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e761792e108a08f5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e761792e108a08f5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e761792e108a08f5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e761792e108a08f5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e761792e108a08f5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e761792e108a08f5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e761792e108a08f5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e761792e108a08f5)]
    fn reference_e761792e108a08f5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e761792e108a08f5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5010606dff48673b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5010606DFF48673B,
        GROUP_NAME,
        "count_rust_smart_overall_health_self_5010606dff48673b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5010606dff48673b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5010606dff48673b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5010606dff48673b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5010606dff48673b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5010606dff48673b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5010606dff48673b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5010606dff48673b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5010606dff48673b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5010606dff48673b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5010606dff48673b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5010606dff48673b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5010606dff48673b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5010606dff48673b)]
    fn rust_5010606dff48673b(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5010606dff48673b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5010606dff48673b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5010606DFF48673B,
        GROUP_NAME,
        "count_rust_smart_overall_health_self_5010606dff48673b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5010606dff48673b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5010606dff48673b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5010606dff48673b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5010606dff48673b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5010606dff48673b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5010606dff48673b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5010606dff48673b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5010606dff48673b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5010606dff48673b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5010606dff48673b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5010606dff48673b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5010606dff48673b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5010606dff48673b)]
    fn reference_5010606dff48673b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5010606dff48673b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d15486d354786087(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D15486D354786087,
        GROUP_NAME,
        "count_rust_device_model_product_model_d15486d354786087"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d15486d354786087)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d15486d354786087)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d15486d354786087)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d15486d354786087)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d15486d354786087)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d15486d354786087)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d15486d354786087)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d15486d354786087)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d15486d354786087)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d15486d354786087)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d15486d354786087)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d15486d354786087)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d15486d354786087)]
    fn rust_d15486d354786087(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d15486d354786087"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d15486d354786087(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D15486D354786087,
        GROUP_NAME,
        "count_rust_device_model_product_model_d15486d354786087"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d15486d354786087)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d15486d354786087)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d15486d354786087)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d15486d354786087)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d15486d354786087)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d15486d354786087)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d15486d354786087)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d15486d354786087)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d15486d354786087)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d15486d354786087)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d15486d354786087)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d15486d354786087)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d15486d354786087)]
    fn reference_d15486d354786087(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d15486d354786087"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4f1d7e009491ca16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4F1D7E009491CA16,
        GROUP_NAME,
        "count_rust_eval_eval_fail_eval_4f1d7e009491ca16"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4f1d7e009491ca16)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4f1d7e009491ca16)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4f1d7e009491ca16)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4f1d7e009491ca16)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4f1d7e009491ca16)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4f1d7e009491ca16)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4f1d7e009491ca16)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4f1d7e009491ca16)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4f1d7e009491ca16)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4f1d7e009491ca16)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4f1d7e009491ca16)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4f1d7e009491ca16)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4f1d7e009491ca16)]
    fn rust_4f1d7e009491ca16(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4f1d7e009491ca16"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4f1d7e009491ca16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4F1D7E009491CA16,
        GROUP_NAME,
        "count_rust_eval_eval_fail_eval_4f1d7e009491ca16"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4f1d7e009491ca16)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4f1d7e009491ca16)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4f1d7e009491ca16)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4f1d7e009491ca16)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4f1d7e009491ca16)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4f1d7e009491ca16)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4f1d7e009491ca16)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4f1d7e009491ca16)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4f1d7e009491ca16)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4f1d7e009491ca16)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4f1d7e009491ca16)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4f1d7e009491ca16)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4f1d7e009491ca16)]
    fn reference_4f1d7e009491ca16(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4f1d7e009491ca16"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cfa0975a89af662a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CFA0975A89AF662A,
        GROUP_NAME,
        "count_rust_i_user_assistant_q_cfa0975a89af662a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cfa0975a89af662a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cfa0975a89af662a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cfa0975a89af662a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cfa0975a89af662a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cfa0975a89af662a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cfa0975a89af662a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cfa0975a89af662a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cfa0975a89af662a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cfa0975a89af662a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cfa0975a89af662a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cfa0975a89af662a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cfa0975a89af662a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cfa0975a89af662a)]
    fn rust_cfa0975a89af662a(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cfa0975a89af662a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cfa0975a89af662a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CFA0975A89AF662A,
        GROUP_NAME,
        "count_rust_i_user_assistant_q_cfa0975a89af662a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cfa0975a89af662a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cfa0975a89af662a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cfa0975a89af662a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cfa0975a89af662a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cfa0975a89af662a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cfa0975a89af662a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cfa0975a89af662a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cfa0975a89af662a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cfa0975a89af662a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cfa0975a89af662a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cfa0975a89af662a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cfa0975a89af662a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cfa0975a89af662a)]
    fn reference_cfa0975a89af662a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cfa0975a89af662a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4c33209ab0552824(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4C33209AB0552824,
        GROUP_NAME,
        "count_rust_i_proto_https_http_4c33209ab0552824"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4c33209ab0552824)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4c33209ab0552824)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4c33209ab0552824)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4c33209ab0552824)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4c33209ab0552824)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4c33209ab0552824)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4c33209ab0552824)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4c33209ab0552824)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4c33209ab0552824)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4c33209ab0552824)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4c33209ab0552824)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4c33209ab0552824)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4c33209ab0552824)]
    fn rust_4c33209ab0552824(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4c33209ab0552824"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4c33209ab0552824(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4C33209AB0552824,
        GROUP_NAME,
        "count_rust_i_proto_https_http_4c33209ab0552824"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4c33209ab0552824)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4c33209ab0552824)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4c33209ab0552824)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4c33209ab0552824)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4c33209ab0552824)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4c33209ab0552824)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4c33209ab0552824)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4c33209ab0552824)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4c33209ab0552824)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4c33209ab0552824)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4c33209ab0552824)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4c33209ab0552824)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4c33209ab0552824)]
    fn reference_4c33209ab0552824(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4c33209ab0552824"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3490a27f4de82d3a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3490A27F4DE82D3A,
        GROUP_NAME,
        "count_rust_dkr_ecr_fips_amazonaws_3490a27f4de82d3a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3490a27f4de82d3a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3490a27f4de82d3a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3490a27f4de82d3a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3490a27f4de82d3a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3490a27f4de82d3a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3490a27f4de82d3a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3490a27f4de82d3a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3490a27f4de82d3a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3490a27f4de82d3a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3490a27f4de82d3a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3490a27f4de82d3a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3490a27f4de82d3a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3490a27f4de82d3a)]
    fn rust_3490a27f4de82d3a(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3490a27f4de82d3a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3490a27f4de82d3a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3490A27F4DE82D3A,
        GROUP_NAME,
        "count_rust_dkr_ecr_fips_amazonaws_3490a27f4de82d3a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3490a27f4de82d3a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3490a27f4de82d3a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3490a27f4de82d3a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3490a27f4de82d3a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3490a27f4de82d3a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3490a27f4de82d3a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3490a27f4de82d3a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3490a27f4de82d3a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3490a27f4de82d3a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3490a27f4de82d3a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3490a27f4de82d3a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3490a27f4de82d3a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3490a27f4de82d3a)]
    fn reference_3490a27f4de82d3a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3490a27f4de82d3a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7f89ad9fb1ba9735(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7F89AD9FB1BA9735,
        GROUP_NAME,
        "count_rust_init_plan_d_d_7f89ad9fb1ba9735"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7f89ad9fb1ba9735)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7f89ad9fb1ba9735)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7f89ad9fb1ba9735)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7f89ad9fb1ba9735)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7f89ad9fb1ba9735)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7f89ad9fb1ba9735)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7f89ad9fb1ba9735)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7f89ad9fb1ba9735)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7f89ad9fb1ba9735)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7f89ad9fb1ba9735)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7f89ad9fb1ba9735)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7f89ad9fb1ba9735)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7f89ad9fb1ba9735)]
    fn rust_7f89ad9fb1ba9735(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7f89ad9fb1ba9735"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7f89ad9fb1ba9735(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7F89AD9FB1BA9735,
        GROUP_NAME,
        "count_rust_init_plan_d_d_7f89ad9fb1ba9735"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7f89ad9fb1ba9735)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7f89ad9fb1ba9735)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7f89ad9fb1ba9735)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7f89ad9fb1ba9735)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7f89ad9fb1ba9735)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7f89ad9fb1ba9735)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7f89ad9fb1ba9735)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7f89ad9fb1ba9735)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7f89ad9fb1ba9735)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7f89ad9fb1ba9735)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7f89ad9fb1ba9735)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7f89ad9fb1ba9735)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7f89ad9fb1ba9735)]
    fn reference_7f89ad9fb1ba9735(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7f89ad9fb1ba9735"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f8dba3076e3eb69f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F8DBA3076E3EB69F,
        GROUP_NAME,
        "count_rust_0_9a_f_40_f8dba3076e3eb69f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f8dba3076e3eb69f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f8dba3076e3eb69f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f8dba3076e3eb69f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f8dba3076e3eb69f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f8dba3076e3eb69f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f8dba3076e3eb69f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f8dba3076e3eb69f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f8dba3076e3eb69f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f8dba3076e3eb69f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f8dba3076e3eb69f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f8dba3076e3eb69f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f8dba3076e3eb69f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f8dba3076e3eb69f)]
    fn rust_f8dba3076e3eb69f(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f8dba3076e3eb69f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f8dba3076e3eb69f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F8DBA3076E3EB69F,
        GROUP_NAME,
        "count_rust_0_9a_f_40_f8dba3076e3eb69f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f8dba3076e3eb69f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f8dba3076e3eb69f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f8dba3076e3eb69f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f8dba3076e3eb69f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f8dba3076e3eb69f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f8dba3076e3eb69f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f8dba3076e3eb69f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f8dba3076e3eb69f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f8dba3076e3eb69f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f8dba3076e3eb69f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f8dba3076e3eb69f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f8dba3076e3eb69f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f8dba3076e3eb69f)]
    fn reference_f8dba3076e3eb69f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f8dba3076e3eb69f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2711bd97c137f54f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2711BD97C137F54F,
        GROUP_NAME,
        "count_rust_i_s_copyright_s_2711bd97c137f54f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2711bd97c137f54f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2711bd97c137f54f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2711bd97c137f54f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2711bd97c137f54f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2711bd97c137f54f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2711bd97c137f54f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2711bd97c137f54f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2711bd97c137f54f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2711bd97c137f54f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2711bd97c137f54f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2711bd97c137f54f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2711bd97c137f54f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2711bd97c137f54f)]
    fn rust_2711bd97c137f54f(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2711bd97c137f54f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2711bd97c137f54f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2711BD97C137F54F,
        GROUP_NAME,
        "count_rust_i_s_copyright_s_2711bd97c137f54f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2711bd97c137f54f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2711bd97c137f54f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2711bd97c137f54f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2711bd97c137f54f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2711bd97c137f54f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2711bd97c137f54f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2711bd97c137f54f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2711bd97c137f54f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2711bd97c137f54f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2711bd97c137f54f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2711bd97c137f54f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2711bd97c137f54f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2711bd97c137f54f)]
    fn reference_2711bd97c137f54f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2711bd97c137f54f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d96fcc3dcb6a8694(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D96FCC3DCB6A8694,
        GROUP_NAME,
        "count_rust_i_s_0_9_d96fcc3dcb6a8694"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d96fcc3dcb6a8694)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d96fcc3dcb6a8694)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d96fcc3dcb6a8694)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d96fcc3dcb6a8694)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d96fcc3dcb6a8694)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d96fcc3dcb6a8694)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d96fcc3dcb6a8694)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d96fcc3dcb6a8694)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d96fcc3dcb6a8694)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d96fcc3dcb6a8694)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d96fcc3dcb6a8694)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d96fcc3dcb6a8694)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d96fcc3dcb6a8694)]
    fn rust_d96fcc3dcb6a8694(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d96fcc3dcb6a8694"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d96fcc3dcb6a8694(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D96FCC3DCB6A8694,
        GROUP_NAME,
        "count_rust_i_s_0_9_d96fcc3dcb6a8694"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d96fcc3dcb6a8694)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d96fcc3dcb6a8694)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d96fcc3dcb6a8694)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d96fcc3dcb6a8694)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d96fcc3dcb6a8694)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d96fcc3dcb6a8694)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d96fcc3dcb6a8694)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d96fcc3dcb6a8694)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d96fcc3dcb6a8694)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d96fcc3dcb6a8694)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d96fcc3dcb6a8694)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d96fcc3dcb6a8694)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d96fcc3dcb6a8694)]
    fn reference_d96fcc3dcb6a8694(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d96fcc3dcb6a8694"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d4f503f08034b36e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D4F503F08034B36E,
        GROUP_NAME,
        "count_rust_s_ls_cd_pwd_d4f503f08034b36e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d4f503f08034b36e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d4f503f08034b36e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d4f503f08034b36e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d4f503f08034b36e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d4f503f08034b36e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d4f503f08034b36e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d4f503f08034b36e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d4f503f08034b36e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d4f503f08034b36e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d4f503f08034b36e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d4f503f08034b36e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d4f503f08034b36e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d4f503f08034b36e)]
    fn rust_d4f503f08034b36e(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d4f503f08034b36e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d4f503f08034b36e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D4F503F08034B36E,
        GROUP_NAME,
        "count_rust_s_ls_cd_pwd_d4f503f08034b36e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d4f503f08034b36e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d4f503f08034b36e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d4f503f08034b36e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d4f503f08034b36e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d4f503f08034b36e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d4f503f08034b36e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d4f503f08034b36e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d4f503f08034b36e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d4f503f08034b36e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d4f503f08034b36e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d4f503f08034b36e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d4f503f08034b36e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d4f503f08034b36e)]
    fn reference_d4f503f08034b36e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d4f503f08034b36e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0af0bf33b7f38008(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0AF0BF33B7F38008,
        GROUP_NAME,
        "count_rust_i_s_name_displayname_0af0bf33b7f38008"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0af0bf33b7f38008)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0af0bf33b7f38008)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0af0bf33b7f38008)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0af0bf33b7f38008)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0af0bf33b7f38008)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0af0bf33b7f38008)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0af0bf33b7f38008)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0af0bf33b7f38008)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0af0bf33b7f38008)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0af0bf33b7f38008)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0af0bf33b7f38008)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0af0bf33b7f38008)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0af0bf33b7f38008)]
    fn rust_0af0bf33b7f38008(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0af0bf33b7f38008"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0af0bf33b7f38008(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0AF0BF33B7F38008,
        GROUP_NAME,
        "count_rust_i_s_name_displayname_0af0bf33b7f38008"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0af0bf33b7f38008)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0af0bf33b7f38008)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0af0bf33b7f38008)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0af0bf33b7f38008)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0af0bf33b7f38008)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0af0bf33b7f38008)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0af0bf33b7f38008)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0af0bf33b7f38008)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0af0bf33b7f38008)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0af0bf33b7f38008)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0af0bf33b7f38008)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0af0bf33b7f38008)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0af0bf33b7f38008)]
    fn reference_0af0bf33b7f38008(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0af0bf33b7f38008"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_55e8ba682563b6ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_55E8BA682563B6CE,
        GROUP_NAME,
        "count_rust_i_s_s_5_55e8ba682563b6ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_55e8ba682563b6ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_55e8ba682563b6ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_55e8ba682563b6ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_55e8ba682563b6ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_55e8ba682563b6ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_55e8ba682563b6ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_55e8ba682563b6ce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_55e8ba682563b6ce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_55e8ba682563b6ce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_55e8ba682563b6ce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_55e8ba682563b6ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_55e8ba682563b6ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_55e8ba682563b6ce)]
    fn rust_55e8ba682563b6ce(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_55e8ba682563b6ce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_55e8ba682563b6ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_55E8BA682563B6CE,
        GROUP_NAME,
        "count_rust_i_s_s_5_55e8ba682563b6ce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_55e8ba682563b6ce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_55e8ba682563b6ce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_55e8ba682563b6ce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_55e8ba682563b6ce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_55e8ba682563b6ce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_55e8ba682563b6ce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_55e8ba682563b6ce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_55e8ba682563b6ce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_55e8ba682563b6ce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_55e8ba682563b6ce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_55e8ba682563b6ce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_55e8ba682563b6ce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_55e8ba682563b6ce)]
    fn reference_55e8ba682563b6ce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_55e8ba682563b6ce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_158a8cb6d579fc1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_158A8CB6D579FC1A,
        GROUP_NAME,
        "count_rust_yaml_yml_json_jsonnet_158a8cb6d579fc1a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_158a8cb6d579fc1a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_158a8cb6d579fc1a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_158a8cb6d579fc1a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_158a8cb6d579fc1a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_158a8cb6d579fc1a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_158a8cb6d579fc1a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_158a8cb6d579fc1a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_158a8cb6d579fc1a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_158a8cb6d579fc1a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_158a8cb6d579fc1a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_158a8cb6d579fc1a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_158a8cb6d579fc1a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_158a8cb6d579fc1a)]
    fn rust_158a8cb6d579fc1a(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_158a8cb6d579fc1a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_158a8cb6d579fc1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_158A8CB6D579FC1A,
        GROUP_NAME,
        "count_rust_yaml_yml_json_jsonnet_158a8cb6d579fc1a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_158a8cb6d579fc1a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_158a8cb6d579fc1a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_158a8cb6d579fc1a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_158a8cb6d579fc1a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_158a8cb6d579fc1a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_158a8cb6d579fc1a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_158a8cb6d579fc1a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_158a8cb6d579fc1a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_158a8cb6d579fc1a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_158a8cb6d579fc1a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_158a8cb6d579fc1a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_158a8cb6d579fc1a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_158a8cb6d579fc1a)]
    fn reference_158a8cb6d579fc1a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_158a8cb6d579fc1a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_40ab91c5cbbdb9e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_40AB91C5CBBDB9E9,
        GROUP_NAME,
        "count_rust_release_ci_w_40ab91c5cbbdb9e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_40ab91c5cbbdb9e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_40ab91c5cbbdb9e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_40ab91c5cbbdb9e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_40ab91c5cbbdb9e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_40ab91c5cbbdb9e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_40ab91c5cbbdb9e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_40ab91c5cbbdb9e9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_40ab91c5cbbdb9e9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_40ab91c5cbbdb9e9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_40ab91c5cbbdb9e9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_40ab91c5cbbdb9e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_40ab91c5cbbdb9e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_40ab91c5cbbdb9e9)]
    fn rust_40ab91c5cbbdb9e9(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_40ab91c5cbbdb9e9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_40ab91c5cbbdb9e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_40AB91C5CBBDB9E9,
        GROUP_NAME,
        "count_rust_release_ci_w_40ab91c5cbbdb9e9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_40ab91c5cbbdb9e9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_40ab91c5cbbdb9e9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_40ab91c5cbbdb9e9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_40ab91c5cbbdb9e9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_40ab91c5cbbdb9e9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_40ab91c5cbbdb9e9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_40ab91c5cbbdb9e9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_40ab91c5cbbdb9e9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_40ab91c5cbbdb9e9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_40ab91c5cbbdb9e9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_40ab91c5cbbdb9e9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_40ab91c5cbbdb9e9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_40ab91c5cbbdb9e9)]
    fn reference_40ab91c5cbbdb9e9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_40ab91c5cbbdb9e9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b782ca8ea2d6b837(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B782CA8EA2D6B837,
        GROUP_NAME,
        "count_rust_error_error_validating_error_b782ca8ea2d6b837"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b782ca8ea2d6b837)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b782ca8ea2d6b837)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b782ca8ea2d6b837)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b782ca8ea2d6b837)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b782ca8ea2d6b837)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b782ca8ea2d6b837)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b782ca8ea2d6b837)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b782ca8ea2d6b837)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b782ca8ea2d6b837)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b782ca8ea2d6b837)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b782ca8ea2d6b837)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b782ca8ea2d6b837)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b782ca8ea2d6b837)]
    fn rust_b782ca8ea2d6b837(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b782ca8ea2d6b837"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b782ca8ea2d6b837(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B782CA8EA2D6B837,
        GROUP_NAME,
        "count_rust_error_error_validating_error_b782ca8ea2d6b837"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b782ca8ea2d6b837)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b782ca8ea2d6b837)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b782ca8ea2d6b837)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b782ca8ea2d6b837)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b782ca8ea2d6b837)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b782ca8ea2d6b837)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b782ca8ea2d6b837)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b782ca8ea2d6b837)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b782ca8ea2d6b837)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b782ca8ea2d6b837)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b782ca8ea2d6b837)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b782ca8ea2d6b837)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b782ca8ea2d6b837)]
    fn reference_b782ca8ea2d6b837(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b782ca8ea2d6b837"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_32600582a7a113ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_32600582A7A113AE,
        GROUP_NAME,
        "count_rust_src_src_meta_inf_32600582a7a113ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_32600582a7a113ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_32600582a7a113ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_32600582a7a113ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_32600582a7a113ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_32600582a7a113ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_32600582a7a113ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_32600582a7a113ae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_32600582a7a113ae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_32600582a7a113ae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_32600582a7a113ae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_32600582a7a113ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_32600582a7a113ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_32600582a7a113ae)]
    fn rust_32600582a7a113ae(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_32600582a7a113ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_32600582a7a113ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_32600582A7A113AE,
        GROUP_NAME,
        "count_rust_src_src_meta_inf_32600582a7a113ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_32600582a7a113ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_32600582a7a113ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_32600582a7a113ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_32600582a7a113ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_32600582a7a113ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_32600582a7a113ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_32600582a7a113ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_32600582a7a113ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_32600582a7a113ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_32600582a7a113ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_32600582a7a113ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_32600582a7a113ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_32600582a7a113ae)]
    fn reference_32600582a7a113ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_32600582a7a113ae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a3bccf98789a8e6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A3BCCF98789A8E6A,
        GROUP_NAME,
        "count_rust_s_0_9_0_a3bccf98789a8e6a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a3bccf98789a8e6a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a3bccf98789a8e6a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a3bccf98789a8e6a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a3bccf98789a8e6a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a3bccf98789a8e6a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a3bccf98789a8e6a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a3bccf98789a8e6a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a3bccf98789a8e6a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a3bccf98789a8e6a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a3bccf98789a8e6a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a3bccf98789a8e6a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a3bccf98789a8e6a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a3bccf98789a8e6a)]
    fn rust_a3bccf98789a8e6a(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a3bccf98789a8e6a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a3bccf98789a8e6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A3BCCF98789A8E6A,
        GROUP_NAME,
        "count_rust_s_0_9_0_a3bccf98789a8e6a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a3bccf98789a8e6a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a3bccf98789a8e6a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a3bccf98789a8e6a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a3bccf98789a8e6a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a3bccf98789a8e6a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a3bccf98789a8e6a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a3bccf98789a8e6a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a3bccf98789a8e6a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a3bccf98789a8e6a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a3bccf98789a8e6a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a3bccf98789a8e6a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a3bccf98789a8e6a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a3bccf98789a8e6a)]
    fn reference_a3bccf98789a8e6a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a3bccf98789a8e6a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fcefce9dd1dab2a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FCEFCE9DD1DAB2A9,
        GROUP_NAME,
        "count_rust_i_show_s_create_fcefce9dd1dab2a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fcefce9dd1dab2a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fcefce9dd1dab2a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fcefce9dd1dab2a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fcefce9dd1dab2a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fcefce9dd1dab2a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fcefce9dd1dab2a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fcefce9dd1dab2a9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fcefce9dd1dab2a9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fcefce9dd1dab2a9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fcefce9dd1dab2a9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fcefce9dd1dab2a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fcefce9dd1dab2a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fcefce9dd1dab2a9)]
    fn rust_fcefce9dd1dab2a9(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fcefce9dd1dab2a9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fcefce9dd1dab2a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FCEFCE9DD1DAB2A9,
        GROUP_NAME,
        "count_rust_i_show_s_create_fcefce9dd1dab2a9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fcefce9dd1dab2a9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fcefce9dd1dab2a9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fcefce9dd1dab2a9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fcefce9dd1dab2a9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fcefce9dd1dab2a9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fcefce9dd1dab2a9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fcefce9dd1dab2a9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fcefce9dd1dab2a9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fcefce9dd1dab2a9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fcefce9dd1dab2a9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fcefce9dd1dab2a9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fcefce9dd1dab2a9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fcefce9dd1dab2a9)]
    fn reference_fcefce9dd1dab2a9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fcefce9dd1dab2a9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_33785a3215bfe3ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_33785A3215BFE3CE,
        GROUP_NAME,
        "count_rust_issues_pull_d_33785a3215bfe3ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_33785a3215bfe3ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_33785a3215bfe3ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_33785a3215bfe3ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_33785a3215bfe3ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_33785a3215bfe3ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_33785a3215bfe3ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_33785a3215bfe3ce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_33785a3215bfe3ce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_33785a3215bfe3ce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_33785a3215bfe3ce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_33785a3215bfe3ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_33785a3215bfe3ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_33785a3215bfe3ce)]
    fn rust_33785a3215bfe3ce(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_33785a3215bfe3ce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_33785a3215bfe3ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_33785A3215BFE3CE,
        GROUP_NAME,
        "count_rust_issues_pull_d_33785a3215bfe3ce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_33785a3215bfe3ce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_33785a3215bfe3ce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_33785a3215bfe3ce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_33785a3215bfe3ce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_33785a3215bfe3ce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_33785a3215bfe3ce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_33785a3215bfe3ce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_33785a3215bfe3ce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_33785a3215bfe3ce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_33785a3215bfe3ce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_33785a3215bfe3ce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_33785a3215bfe3ce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_33785a3215bfe3ce)]
    fn reference_33785a3215bfe3ce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_33785a3215bfe3ce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5cdb531ba5ede397(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5CDB531BA5EDE397,
        GROUP_NAME,
        "count_rust_remote_create_a_pull_5cdb531ba5ede397"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5cdb531ba5ede397)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5cdb531ba5ede397)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5cdb531ba5ede397)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5cdb531ba5ede397)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5cdb531ba5ede397)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5cdb531ba5ede397)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5cdb531ba5ede397)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5cdb531ba5ede397)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5cdb531ba5ede397)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5cdb531ba5ede397)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5cdb531ba5ede397)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5cdb531ba5ede397)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5cdb531ba5ede397)]
    fn rust_5cdb531ba5ede397(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5cdb531ba5ede397"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5cdb531ba5ede397(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5CDB531BA5EDE397,
        GROUP_NAME,
        "count_rust_remote_create_a_pull_5cdb531ba5ede397"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5cdb531ba5ede397)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5cdb531ba5ede397)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5cdb531ba5ede397)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5cdb531ba5ede397)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5cdb531ba5ede397)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5cdb531ba5ede397)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5cdb531ba5ede397)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5cdb531ba5ede397)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5cdb531ba5ede397)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5cdb531ba5ede397)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5cdb531ba5ede397)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5cdb531ba5ede397)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5cdb531ba5ede397)]
    fn reference_5cdb531ba5ede397(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5cdb531ba5ede397"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_656de044fdd8970e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_656DE044FDD8970E, GROUP_NAME, "count_rust_d_s_656de044fdd8970e")]
    #[bench::empty(args = (0usize), setup = setup_rust_656de044fdd8970e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_656de044fdd8970e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_656de044fdd8970e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_656de044fdd8970e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_656de044fdd8970e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_656de044fdd8970e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_656de044fdd8970e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_656de044fdd8970e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_656de044fdd8970e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_656de044fdd8970e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_656de044fdd8970e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_656de044fdd8970e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_656de044fdd8970e)]
    fn rust_656de044fdd8970e(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_656de044fdd8970e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_656de044fdd8970e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_656DE044FDD8970E,
        GROUP_NAME,
        "count_rust_d_s_656de044fdd8970e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_656de044fdd8970e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_656de044fdd8970e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_656de044fdd8970e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_656de044fdd8970e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_656de044fdd8970e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_656de044fdd8970e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_656de044fdd8970e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_656de044fdd8970e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_656de044fdd8970e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_656de044fdd8970e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_656de044fdd8970e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_656de044fdd8970e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_656de044fdd8970e)]
    fn reference_656de044fdd8970e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_656de044fdd8970e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1973eafe43d961ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1973EAFE43D961EE,
        GROUP_NAME,
        "count_rust_da_fa_f_3_1973eafe43d961ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1973eafe43d961ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1973eafe43d961ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1973eafe43d961ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1973eafe43d961ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1973eafe43d961ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1973eafe43d961ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1973eafe43d961ee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1973eafe43d961ee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1973eafe43d961ee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1973eafe43d961ee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1973eafe43d961ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1973eafe43d961ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1973eafe43d961ee)]
    fn rust_1973eafe43d961ee(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1973eafe43d961ee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1973eafe43d961ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1973EAFE43D961EE,
        GROUP_NAME,
        "count_rust_da_fa_f_3_1973eafe43d961ee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1973eafe43d961ee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1973eafe43d961ee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1973eafe43d961ee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1973eafe43d961ee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1973eafe43d961ee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1973eafe43d961ee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1973eafe43d961ee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1973eafe43d961ee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1973eafe43d961ee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1973eafe43d961ee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1973eafe43d961ee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1973eafe43d961ee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1973eafe43d961ee)]
    fn reference_1973eafe43d961ee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1973eafe43d961ee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0e61c88bd891fe3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0E61C88BD891FE3B,
        GROUP_NAME,
        "count_rust_up_less_than_a_0e61c88bd891fe3b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0e61c88bd891fe3b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0e61c88bd891fe3b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0e61c88bd891fe3b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0e61c88bd891fe3b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0e61c88bd891fe3b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0e61c88bd891fe3b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0e61c88bd891fe3b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0e61c88bd891fe3b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0e61c88bd891fe3b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0e61c88bd891fe3b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0e61c88bd891fe3b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0e61c88bd891fe3b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0e61c88bd891fe3b)]
    fn rust_0e61c88bd891fe3b(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0e61c88bd891fe3b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0e61c88bd891fe3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0E61C88BD891FE3B,
        GROUP_NAME,
        "count_rust_up_less_than_a_0e61c88bd891fe3b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0e61c88bd891fe3b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0e61c88bd891fe3b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0e61c88bd891fe3b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0e61c88bd891fe3b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0e61c88bd891fe3b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0e61c88bd891fe3b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0e61c88bd891fe3b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0e61c88bd891fe3b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0e61c88bd891fe3b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0e61c88bd891fe3b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0e61c88bd891fe3b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0e61c88bd891fe3b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0e61c88bd891fe3b)]
    fn reference_0e61c88bd891fe3b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0e61c88bd891fe3b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e353586141557282(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E353586141557282,
        GROUP_NAME,
        "count_rust_bench_skip_fail_s_e353586141557282"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e353586141557282)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e353586141557282)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e353586141557282)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e353586141557282)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e353586141557282)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e353586141557282)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e353586141557282)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e353586141557282)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e353586141557282)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e353586141557282)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e353586141557282)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e353586141557282)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e353586141557282)]
    fn rust_e353586141557282(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e353586141557282"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e353586141557282(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E353586141557282,
        GROUP_NAME,
        "count_rust_bench_skip_fail_s_e353586141557282"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e353586141557282)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e353586141557282)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e353586141557282)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e353586141557282)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e353586141557282)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e353586141557282)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e353586141557282)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e353586141557282)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e353586141557282)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e353586141557282)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e353586141557282)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e353586141557282)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e353586141557282)]
    fn reference_e353586141557282(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e353586141557282"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6311c42607d5d9c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6311C42607D5D9C4,
        GROUP_NAME,
        "count_rust_cache_monitor_name_vcpus_6311c42607d5d9c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6311c42607d5d9c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6311c42607d5d9c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6311c42607d5d9c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6311c42607d5d9c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6311c42607d5d9c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6311c42607d5d9c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6311c42607d5d9c4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6311c42607d5d9c4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6311c42607d5d9c4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6311c42607d5d9c4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6311c42607d5d9c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6311c42607d5d9c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6311c42607d5d9c4)]
    fn rust_6311c42607d5d9c4(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6311c42607d5d9c4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6311c42607d5d9c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6311C42607D5D9C4,
        GROUP_NAME,
        "count_rust_cache_monitor_name_vcpus_6311c42607d5d9c4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6311c42607d5d9c4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6311c42607d5d9c4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6311c42607d5d9c4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6311c42607d5d9c4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6311c42607d5d9c4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6311c42607d5d9c4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6311c42607d5d9c4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6311c42607d5d9c4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6311c42607d5d9c4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6311c42607d5d9c4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6311c42607d5d9c4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6311c42607d5d9c4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6311c42607d5d9c4)]
    fn reference_6311c42607d5d9c4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6311c42607d5d9c4"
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
                criterion::BenchmarkId::new(RUST_1CD720850BE869BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1cd720850be869bc(regime);
                    bencher.iter(|| rust_1cd720850be869bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1CD720850BE869BC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1cd720850be869bc(regime);
                    bencher.iter(|| reference_1cd720850be869bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_63B64EFDA80F54C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_63b64efda80f54c0(regime);
                    bencher.iter(|| rust_63b64efda80f54c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_63B64EFDA80F54C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_63b64efda80f54c0(regime);
                    bencher.iter(|| reference_63b64efda80f54c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_003CF62411402E6A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_003cf62411402e6a(regime);
                    bencher.iter(|| rust_003cf62411402e6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_003CF62411402E6A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_003cf62411402e6a(regime);
                    bencher.iter(|| reference_003cf62411402e6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D5B11C27479E086F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d5b11c27479e086f(regime);
                    bencher.iter(|| rust_d5b11c27479e086f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D5B11C27479E086F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d5b11c27479e086f(regime);
                    bencher.iter(|| reference_d5b11c27479e086f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_251006177CB9C1C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_251006177cb9c1c2(regime);
                    bencher.iter(|| rust_251006177cb9c1c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_251006177CB9C1C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_251006177cb9c1c2(regime);
                    bencher.iter(|| reference_251006177cb9c1c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E761792E108A08F5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e761792e108a08f5(regime);
                    bencher.iter(|| rust_e761792e108a08f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E761792E108A08F5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e761792e108a08f5(regime);
                    bencher.iter(|| reference_e761792e108a08f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5010606DFF48673B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5010606dff48673b(regime);
                    bencher.iter(|| rust_5010606dff48673b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5010606DFF48673B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5010606dff48673b(regime);
                    bencher.iter(|| reference_5010606dff48673b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D15486D354786087.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d15486d354786087(regime);
                    bencher.iter(|| rust_d15486d354786087(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D15486D354786087.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d15486d354786087(regime);
                    bencher.iter(|| reference_d15486d354786087(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4F1D7E009491CA16.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4f1d7e009491ca16(regime);
                    bencher.iter(|| rust_4f1d7e009491ca16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4F1D7E009491CA16.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4f1d7e009491ca16(regime);
                    bencher.iter(|| reference_4f1d7e009491ca16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CFA0975A89AF662A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cfa0975a89af662a(regime);
                    bencher.iter(|| rust_cfa0975a89af662a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CFA0975A89AF662A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cfa0975a89af662a(regime);
                    bencher.iter(|| reference_cfa0975a89af662a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4C33209AB0552824.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4c33209ab0552824(regime);
                    bencher.iter(|| rust_4c33209ab0552824(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4C33209AB0552824.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4c33209ab0552824(regime);
                    bencher.iter(|| reference_4c33209ab0552824(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3490A27F4DE82D3A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3490a27f4de82d3a(regime);
                    bencher.iter(|| rust_3490a27f4de82d3a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3490A27F4DE82D3A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3490a27f4de82d3a(regime);
                    bencher.iter(|| reference_3490a27f4de82d3a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7F89AD9FB1BA9735.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7f89ad9fb1ba9735(regime);
                    bencher.iter(|| rust_7f89ad9fb1ba9735(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7F89AD9FB1BA9735.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7f89ad9fb1ba9735(regime);
                    bencher.iter(|| reference_7f89ad9fb1ba9735(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F8DBA3076E3EB69F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f8dba3076e3eb69f(regime);
                    bencher.iter(|| rust_f8dba3076e3eb69f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F8DBA3076E3EB69F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f8dba3076e3eb69f(regime);
                    bencher.iter(|| reference_f8dba3076e3eb69f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2711BD97C137F54F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2711bd97c137f54f(regime);
                    bencher.iter(|| rust_2711bd97c137f54f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2711BD97C137F54F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2711bd97c137f54f(regime);
                    bencher.iter(|| reference_2711bd97c137f54f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D96FCC3DCB6A8694.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d96fcc3dcb6a8694(regime);
                    bencher.iter(|| rust_d96fcc3dcb6a8694(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D96FCC3DCB6A8694.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d96fcc3dcb6a8694(regime);
                    bencher.iter(|| reference_d96fcc3dcb6a8694(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D4F503F08034B36E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d4f503f08034b36e(regime);
                    bencher.iter(|| rust_d4f503f08034b36e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D4F503F08034B36E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d4f503f08034b36e(regime);
                    bencher.iter(|| reference_d4f503f08034b36e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0AF0BF33B7F38008.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0af0bf33b7f38008(regime);
                    bencher.iter(|| rust_0af0bf33b7f38008(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0AF0BF33B7F38008.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0af0bf33b7f38008(regime);
                    bencher.iter(|| reference_0af0bf33b7f38008(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_55E8BA682563B6CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_55e8ba682563b6ce(regime);
                    bencher.iter(|| rust_55e8ba682563b6ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_55E8BA682563B6CE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_55e8ba682563b6ce(regime);
                    bencher.iter(|| reference_55e8ba682563b6ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_158A8CB6D579FC1A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_158a8cb6d579fc1a(regime);
                    bencher.iter(|| rust_158a8cb6d579fc1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_158A8CB6D579FC1A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_158a8cb6d579fc1a(regime);
                    bencher.iter(|| reference_158a8cb6d579fc1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_40AB91C5CBBDB9E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_40ab91c5cbbdb9e9(regime);
                    bencher.iter(|| rust_40ab91c5cbbdb9e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_40AB91C5CBBDB9E9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_40ab91c5cbbdb9e9(regime);
                    bencher.iter(|| reference_40ab91c5cbbdb9e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B782CA8EA2D6B837.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b782ca8ea2d6b837(regime);
                    bencher.iter(|| rust_b782ca8ea2d6b837(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B782CA8EA2D6B837.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b782ca8ea2d6b837(regime);
                    bencher.iter(|| reference_b782ca8ea2d6b837(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_32600582A7A113AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_32600582a7a113ae(regime);
                    bencher.iter(|| rust_32600582a7a113ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_32600582A7A113AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_32600582a7a113ae(regime);
                    bencher.iter(|| reference_32600582a7a113ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A3BCCF98789A8E6A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a3bccf98789a8e6a(regime);
                    bencher.iter(|| rust_a3bccf98789a8e6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A3BCCF98789A8E6A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a3bccf98789a8e6a(regime);
                    bencher.iter(|| reference_a3bccf98789a8e6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FCEFCE9DD1DAB2A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fcefce9dd1dab2a9(regime);
                    bencher.iter(|| rust_fcefce9dd1dab2a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FCEFCE9DD1DAB2A9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fcefce9dd1dab2a9(regime);
                    bencher.iter(|| reference_fcefce9dd1dab2a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_33785A3215BFE3CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_33785a3215bfe3ce(regime);
                    bencher.iter(|| rust_33785a3215bfe3ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_33785A3215BFE3CE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_33785a3215bfe3ce(regime);
                    bencher.iter(|| reference_33785a3215bfe3ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5CDB531BA5EDE397.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5cdb531ba5ede397(regime);
                    bencher.iter(|| rust_5cdb531ba5ede397(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5CDB531BA5EDE397.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5cdb531ba5ede397(regime);
                    bencher.iter(|| reference_5cdb531ba5ede397(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_656DE044FDD8970E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_656de044fdd8970e(regime);
                    bencher.iter(|| rust_656de044fdd8970e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_656DE044FDD8970E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_656de044fdd8970e(regime);
                    bencher.iter(|| reference_656de044fdd8970e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1973EAFE43D961EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1973eafe43d961ee(regime);
                    bencher.iter(|| rust_1973eafe43d961ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1973EAFE43D961EE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1973eafe43d961ee(regime);
                    bencher.iter(|| reference_1973eafe43d961ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0E61C88BD891FE3B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0e61c88bd891fe3b(regime);
                    bencher.iter(|| rust_0e61c88bd891fe3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0E61C88BD891FE3B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0e61c88bd891fe3b(regime);
                    bencher.iter(|| reference_0e61c88bd891fe3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E353586141557282.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e353586141557282(regime);
                    bencher.iter(|| rust_e353586141557282(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E353586141557282.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e353586141557282(regime);
                    bencher.iter(|| reference_e353586141557282(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6311C42607D5D9C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6311c42607d5d9c4(regime);
                    bencher.iter(|| rust_6311c42607d5d9c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6311C42607D5D9C4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6311c42607d5d9c4(regime);
                    bencher.iter(|| reference_6311c42607d5d9c4(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_1CD720850BE869BC , REFERENCE_1CD720850BE869BC , RUST_63B64EFDA80F54C0 , REFERENCE_63B64EFDA80F54C0 , RUST_003CF62411402E6A , REFERENCE_003CF62411402E6A , RUST_D5B11C27479E086F , REFERENCE_D5B11C27479E086F , RUST_251006177CB9C1C2 , REFERENCE_251006177CB9C1C2 , RUST_E761792E108A08F5 , REFERENCE_E761792E108A08F5 , RUST_5010606DFF48673B , REFERENCE_5010606DFF48673B , RUST_D15486D354786087 , REFERENCE_D15486D354786087 , RUST_4F1D7E009491CA16 , REFERENCE_4F1D7E009491CA16 , RUST_CFA0975A89AF662A , REFERENCE_CFA0975A89AF662A , RUST_4C33209AB0552824 , REFERENCE_4C33209AB0552824 , RUST_3490A27F4DE82D3A , REFERENCE_3490A27F4DE82D3A , RUST_7F89AD9FB1BA9735 , REFERENCE_7F89AD9FB1BA9735 , RUST_F8DBA3076E3EB69F , REFERENCE_F8DBA3076E3EB69F , RUST_2711BD97C137F54F , REFERENCE_2711BD97C137F54F , RUST_D96FCC3DCB6A8694 , REFERENCE_D96FCC3DCB6A8694 , RUST_D4F503F08034B36E , REFERENCE_D4F503F08034B36E , RUST_0AF0BF33B7F38008 , REFERENCE_0AF0BF33B7F38008 , RUST_55E8BA682563B6CE , REFERENCE_55E8BA682563B6CE , RUST_158A8CB6D579FC1A , REFERENCE_158A8CB6D579FC1A , RUST_40AB91C5CBBDB9E9 , REFERENCE_40AB91C5CBBDB9E9 , RUST_B782CA8EA2D6B837 , REFERENCE_B782CA8EA2D6B837 , RUST_32600582A7A113AE , REFERENCE_32600582A7A113AE , RUST_A3BCCF98789A8E6A , REFERENCE_A3BCCF98789A8E6A , RUST_FCEFCE9DD1DAB2A9 , REFERENCE_FCEFCE9DD1DAB2A9 , RUST_33785A3215BFE3CE , REFERENCE_33785A3215BFE3CE , RUST_5CDB531BA5EDE397 , REFERENCE_5CDB531BA5EDE397 , RUST_656DE044FDD8970E , REFERENCE_656DE044FDD8970E , RUST_1973EAFE43D961EE , REFERENCE_1973EAFE43D961EE , RUST_0E61C88BD891FE3B , REFERENCE_0E61C88BD891FE3B , RUST_E353586141557282 , REFERENCE_E353586141557282 , RUST_6311C42607D5D9C4 , REFERENCE_6311C42607D5D9C4] , } , } ,);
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
