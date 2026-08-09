//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_alternation_unicode_001";
regexity::regex!(Native0, "\\s*(pyyaml|redis)==([\\d.]+)", dialect = Python);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\s*(pyyaml|redis)==([\\d.]+)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "\\s*(?:#|0x)?([0-9a-f])([0-9a-f])([0-9a-f])([0-9a-f])?\\s*",
    dialect = Python
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "\\s*(?:#|0x)?([0-9a-f])([0-9a-f])([0-9a-f])([0-9a-f])?\\s*",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "[-+]?([0-9][-+0-9eE\\.]+|nan|inf)(\\s|,|\\])",
    dialect = Python
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "[-+]?([0-9][-+0-9eE\\.]+|nan|inf)(\\s|,|\\])",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "\\n?\\[(?:HINT|AWAITING_QUESTIONS|BUTTON:START_TASK|BUTTON:CONTINUE_TASK|ASSESSMENT:ADVANCE|ASSESSMENT:REPEAT|ASSESSMENT:SUPPORT|DEBUG:[^\\]]*|ASCII_SHOWN:\\d+|THEORY_DIFFICULTY:\\w+:\\d+)\\]",
    dialect = Python
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "\\n?\\[(?:HINT|AWAITING_QUESTIONS|BUTTON:START_TASK|BUTTON:CONTINUE_TASK|ASSESSMENT:ADVANCE|ASSESSMENT:REPEAT|ASSESSMENT:SUPPORT|DEBUG:[^\\]]*|ASCII_SHOWN:\\d+|THEORY_DIFFICULTY:\\w+:\\d+)\\]",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "\\*{0,2}(?:response|answer|reply|output)\\*{0,2}\\s*:\\s*\\n",
    dialect = Python
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "\\*{0,2}(?:response|answer|reply|output)\\*{0,2}\\s*:\\s*\\n",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "/((home|Users)/\\w*)/", dialect = Python);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "/((home|Users)/\\w*)/", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "\n(\n  \"(?P<key> (\\\\ . | [^\"\\\\])* )\"     # Quoted key\n)\n[ ]* => [ ]*    # Pair operator, optional adjoining whitespace\n(\n    (?P<value_null> NULL )          # NULL value\n  | \"(?P<value> (\\\\ . | [^\"\\\\])* )\" # Quoted value\n)\n",
    dialect = Python
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "\n(\n  \"(?P<key> (\\\\ . | [^\"\\\\])* )\"     # Quoted key\n)\n[ ]* => [ ]*    # Pair operator, optional adjoining whitespace\n(\n    (?P<value_null> NULL )          # NULL value\n  | \"(?P<value> (\\\\ . | [^\"\\\\])* )\" # Quoted value\n)\n",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "\n            (\n                ('[^']*')\n                |\n                (\"[^\"]*\")\n            )\n        ",
    dialect = Python
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "\n            (\n                ('[^']*')\n                |\n                (\"[^\"]*\")\n            )\n        ",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "\n(\n (?:                     # Start of non-capturing group\n  (?:\\r\\n|\\r|\\n)      |  # Match any single newline, or\n  [^\\r\\n'\"]+          |  # Match any character series without quotes or\n                         # newlines, or\n  \"(?:[^\"\\\\]|\\\\.)*\"   |  # Match double-quoted strings, or\n  '(?:[^'\\\\]|\\\\.)*'      # Match single quoted strings\n )\n)\n",
    dialect = Python
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "\n(\n (?:                     # Start of non-capturing group\n  (?:\\r\\n|\\r|\\n)      |  # Match any single newline, or\n  [^\\r\\n'\"]+          |  # Match any character series without quotes or\n                         # newlines, or\n  \"(?:[^\"\\\\]|\\\\.)*\"   |  # Match double-quoted strings, or\n  '(?:[^'\\\\]|\\\\.)*'      # Match single quoted strings\n )\n)\n",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "\\{#((?:sec|fig|tbl|eq|lst|algo?)-[\\w.:-]+)",
    dialect = Python
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "\\{#((?:sec|fig|tbl|eq|lst|algo?)-[\\w.:-]+)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "layers\\.(\\d+)\\.self_attn\\.in_proj_(weight|bias)",
    dialect = Python
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "layers\\.(\\d+)\\.self_attn\\.in_proj_(weight|bias)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "(?i)@(msn\\.com|passport\\.(com|net))",
    dialect = Python
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "(?i)@(msn\\.com|passport\\.(com|net))",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, " lr=(\\d*\\.\\d+|\\d+)", dialect = Python);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, " lr=(\\d*\\.\\d+|\\d+)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "label_smoothing=([-+]?\\d*\\.\\d+|\\d+)",
    dialect = Python
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "label_smoothing=([-+]?\\d*\\.\\d+|\\d+)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "https://(thumbs(\\d+)|api)\\.redgifs\\.com/(?P<id>[a-zA-Z]+)",
    dialect = Python
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "https://(thumbs(\\d+)|api)\\.redgifs\\.com/(?P<id>[a-zA-Z]+)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "&(#(\\d+|x[\\da-fA-F]+)|[\\w.:-]+);?",
    dialect = Python
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "&(#(\\d+|x[\\da-fA-F]+)|[\\w.:-]+);?",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "&(#[0-9]+;?|#[xX][0-9a-fA-F]+;?|[^\\t\\n\\f <&#;]{1,32};?)",
    dialect = Python
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "&(#[0-9]+;?|#[xX][0-9a-fA-F]+;?|[^\\t\\n\\f <&#;]{1,32};?)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "__(T[^0].*q(x|d?[0-9]*_)|T0.*q(z|d?[0-9]*_))",
    dialect = Python
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "__(T[^0].*q(x|d?[0-9]*_)|T0.*q(z|d?[0-9]*_))",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "checkpoint(\\d+|_\\d+_\\d+|_[a-z]+)\\.pt",
    dialect = Python
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "checkpoint(\\d+|_\\d+_\\d+|_[a-z]+)\\.pt",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "\\\\([0-9]{1,3}|u[0-9a-f]{4}|.)",
    dialect = Python
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\\\([0-9]{1,3}|u[0-9a-f]{4}|.)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "/data/(data|user/\\d+)/(.+)/files",
    dialect = Python
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "/data/(data|user/\\d+)/(.+)/files", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "--f(77|90)flags=(.*)", dialect = Python);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "--f(77|90)flags=(.*)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "inline(?P<type>Video|Audio|YouTube)Data\\.push\\((?P<json_data>[^)]+)\\);",
    dialect = Python
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "inline(?P<type>Video|Audio|YouTube)Data\\.push\\((?P<json_data>[^)]+)\\);",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "\\\\(\\'|\\\"|\\\\|[abfnrtv]|x.{0,2}|[0-7]{1,3})",
    dialect = Python
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "\\\\(\\'|\\\"|\\\\|[abfnrtv]|x.{0,2}|[0-7]{1,3})",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "(?i)@hotmail\\.(co|co\\.uk|com|de|dk|eu|fr|it|net|org|se)",
    dialect = Python
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "(?i)@hotmail\\.(co|co\\.uk|com|de|dk|eu|fr|it|net|org|se)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "(?i)@outlook\\.(at|be|cl|co|co\\.(id|il|nz|th)|com|com\\.(ar|au|au|br|gr|pe|tr|vn)|cz|de|de|dk|dk|es|eu|fr|fr|hu|ie|in|it|it|jp|kr|lv|my|org|ph|pt|sa|se|sg|sk)",
    dialect = Python
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "(?i)@outlook\\.(at|be|cl|co|co\\.(id|il|nz|th)|com|com\\.(ar|au|au|br|gr|pe|tr|vn)|cz|de|de|dk|dk|es|eu|fr|fr|hu|ie|in|it|it|jp|kr|lv|my|org|ph|pt|sa|se|sg|sk)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "(?i)@live\\.(co|co.uk|com|de|dk|eu|fr|it|net|org|se|no)",
    dialect = Python
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "(?i)@live\\.(co|co.uk|com|de|dk|eu|fr|it|net|org|se|no)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "testcase\\s+cagent\\s+(\\S+)\\s+(pass|reject)\\s+(\\d+)",
    dialect = Python
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "testcase\\s+cagent\\s+(\\S+)\\s+(pass|reject)\\s+(\\d+)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "you\\s+are\\s+now\\s+(a|an|in)\\s+",
    dialect = Python
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "you\\s+are\\s+now\\s+(a|an|in)\\s+", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "CONSTRAINT\\s+(?:\"(.+?)\"|(\\w+))\\s+PRIMARY\\s+KEY",
    dialect = Python
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "CONSTRAINT\\s+(?:\"(.+?)\"|(\\w+))\\s+PRIMARY\\s+KEY",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "<meta[^>]+(?:property|name)=[\"\\']([^\"\\']+)[\"\\'][^>]+content=[\"\\']([^\"\\']*)[\"\\']",
    dialect = Python
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "<meta[^>]+(?:property|name)=[\"\\']([^\"\\']+)[\"\\'][^>]+content=[\"\\']([^\"\\']*)[\"\\']",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "/mnt/expand/[a-fA-F0-9-]{36}/(data|user/\\d+)/(.+)/files",
    dialect = Python
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "/mnt/expand/[a-fA-F0-9-]{36}/(data|user/\\d+)/(.+)/files",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 15103usize,
        id: "29365e480108902e",
        pattern: "\\s*(pyyaml|redis)==([\\d.]+)",
        engine: "Python re",
        url: "https://github.com/supermhel/fengarde/blob/61ec7674b6986d4768e7be82a2e3e7b0bb3299cf/tools/check_lane_coverage.py#L616",
        dialect: "python",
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
        index: 8180usize,
        id: "da1d30a2f9e7768a",
        pattern: "\\s*(?:#|0x)?([0-9a-f])([0-9a-f])([0-9a-f])([0-9a-f])?\\s*",
        engine: "Python re",
        url: "https://github.com/pydantic/pydantic/blob/952c239fadf1f64e5d29cbf15d1696548d8ac53c/pydantic/color.py#L309",
        dialect: "python",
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
        index: 15543usize,
        id: "947850334c3c492f",
        pattern: "[-+]?([0-9][-+0-9eE\\.]+|nan|inf)(\\s|,|\\])",
        engine: "Python re",
        url: "https://github.com/EnosElinsa/wheeltec-ros-source-reference/blob/f36a76f6da81de698b1adb80729f596744adda7e/ros1/0079-tensorflow-master/tensorflow-master/tensorflow/python/debug/cli/tensor_format.py#L27",
        dialect: "python",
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
        index: 15506usize,
        id: "28f4fd7c2f6fa740",
        pattern: "\\n?\\[(?:HINT|AWAITING_QUESTIONS|BUTTON:START_TASK|BUTTON:CONTINUE_TASK|ASSESSMENT:ADVANCE|ASSESSMENT:REPEAT|ASSESSMENT:SUPPORT|DEBUG:[^\\]]*|ASCII_SHOWN:\\d+|THEORY_DIFFICULTY:\\w+:\\d+)\\]",
        engine: "Python re",
        url: "https://github.com/AnnaKarg/My_Thesis/blob/0c9c8f50ad36c99b7b46fff017e26133fec7365b/api/routes.py#L57",
        dialect: "python",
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
        index: 15296usize,
        id: "ad04ec9bf26baa1f",
        pattern: "\\*{0,2}(?:response|answer|reply|output)\\*{0,2}\\s*:\\s*\\n",
        engine: "Python re",
        url: "https://github.com/loblawbob873-svg/posterchanai/blob/94b1381a0e3a22ff761baeaa42eb0e384f0da242/app/services/text_utils.py#L113",
        dialect: "python",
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
        index: 3565usize,
        id: "5cc5264d51e828de",
        pattern: "/((home|Users)/\\w*)/",
        engine: "Python re",
        url: "https://github.com/locustio/locust/blob/d2a37f6b61600e5646eac61e4263081948c1b6c2/locust/contrib/fasthttp.py#L489",
        dialect: "python",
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
        index: 68usize,
        id: "8e3006680a342a2c",
        pattern: "\n(\n  \"(?P<key> (\\\\ . | [^\"\\\\])* )\"     # Quoted key\n)\n[ ]* => [ ]*    # Pair operator, optional adjoining whitespace\n(\n    (?P<value_null> NULL )          # NULL value\n  | \"(?P<value> (\\\\ . | [^\"\\\\])* )\" # Quoted value\n)\n",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/dialects/postgresql/hstore.py#L319",
        dialect: "python",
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
        index: 19usize,
        id: "9572dd0d9ae9c2db",
        pattern: "\n            (\n                ('[^']*')\n                |\n                (\"[^\"]*\")\n            )\n        ",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/packaging/_tokenizer.py#L51",
        dialect: "python",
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
        index: 15593usize,
        id: "42e55d410ce5ef3a",
        pattern: "\n(\n (?:                     # Start of non-capturing group\n  (?:\\r\\n|\\r|\\n)      |  # Match any single newline, or\n  [^\\r\\n'\"]+          |  # Match any character series without quotes or\n                         # newlines, or\n  \"(?:[^\"\\\\]|\\\\.)*\"   |  # Match double-quoted strings, or\n  '(?:[^'\\\\]|\\\\.)*'      # Match single quoted strings\n )\n)\n",
        engine: "Python re",
        url: "https://github.com/SchillerNguyen/Group-10---IT-Project-Management/blob/9ffac7431cd4b46cbe9293f1cb1a8db517efcd19/virt/Lib/site-packages/sqlparse/utils.py#L21",
        dialect: "python",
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
        index: 15067usize,
        id: "b769ff68d1e14252",
        pattern: "\\{#((?:sec|fig|tbl|eq|lst|algo?)-[\\w.:-]+)",
        engine: "Python re",
        url: "https://github.com/harvard-edge/cs249r_book/blob/2b2b91b900f44476835c24183938dc0f0c617b9e/book/tools/audit/checks/unresolved_xref.py#L55",
        dialect: "python",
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
        index: 13506usize,
        id: "cc8cb996e6ade297",
        pattern: "layers\\.(\\d+)\\.self_attn\\.in_proj_(weight|bias)",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/dab_detr/convert_dab_detr_original_pytorch_checkpoint_to_pytorch.py#L100",
        dialect: "python",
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
        index: 14902usize,
        id: "8d53a2c571ce5b6d",
        pattern: "(?i)@(msn\\.com|passport\\.(com|net))",
        engine: "Python re",
        url: "https://github.com/nyaadevs/nyaa/blob/4fe0ff5b1aa7ec7c9bb2667d97e10ce2a318c676/config.example.py#L69",
        dialect: "python",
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
        index: 14985usize,
        id: "5e4a39b82b80660b",
        pattern: " lr=(\\d*\\.\\d+|\\d+)",
        engine: "Python re",
        url: "https://github.com/sgvaze/osr_closed_set_all_you_need/blob/3258f058d4fd75cb88e23d0bd638d24b629e60d3/utils/logfile_parser.py#L21",
        dialect: "python",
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
        index: 14984usize,
        id: "397a812852c45839",
        pattern: "label_smoothing=([-+]?\\d*\\.\\d+|\\d+)",
        engine: "Python re",
        url: "https://github.com/sgvaze/osr_closed_set_all_you_need/blob/3258f058d4fd75cb88e23d0bd638d24b629e60d3/utils/logfile_parser.py#L20",
        dialect: "python",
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
        index: 14991usize,
        id: "ce43586c7a2633a8",
        pattern: "https://(thumbs(\\d+)|api)\\.redgifs\\.com/(?P<id>[a-zA-Z]+)",
        engine: "Python re",
        url: "https://github.com/scrazzz/redgifs/blob/092fd683d3dd456633eca63c39ff329072d05822/redgifs/const.py#L29",
        dialect: "python",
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
        index: 15542usize,
        id: "0bec7842ae78f5a5",
        pattern: "&(#(\\d+|x[\\da-fA-F]+)|[\\w.:-]+);?",
        engine: "Python re",
        url: "https://github.com/qaisamro/Project2TempMon/blob/b73948b7c6353477bc530dcb938709fa0716e125/.local/share/virtualenv/wheel/3.10/image/1/CopyPipInstall/setuptools-59.6.0-py3-none-any/setuptools/package_index.py#L926",
        dialect: "python",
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
        index: 425usize,
        id: "0a0a9709984728ca",
        pattern: "&(#[0-9]+;?|#[xX][0-9a-fA-F]+;?|[^\\t\\n\\f <&#;]{1,32};?)",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/html/__init__.py#L118",
        dialect: "python",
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
        index: 15437usize,
        id: "0d34faa449856810",
        pattern: "__(T[^0].*q(x|d?[0-9]*_)|T0.*q(z|d?[0-9]*_))",
        engine: "Python re",
        url: "https://github.com/JWIMaster/Swift-5.10.1-for-iOS-6/blob/1f2dccbc1251c6e4d65c054d77b99666a5194de7/utils/cmpcodesize/cmpcodesize/compare.py#L35",
        dialect: "python",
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
        index: 15045usize,
        id: "dea7ee1291e44631",
        pattern: "checkpoint(\\d+|_\\d+_\\d+|_[a-z]+)\\.pt",
        engine: "Python re",
        url: "https://github.com/tencent-ailab/ICML21_OAXE/blob/4184f10427ce28ca056a044960206b87fe7c9d2c/scripts/rm_pt.py#L16",
        dialect: "python",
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
        index: 7479usize,
        id: "bd29dfe29a09c479",
        pattern: "\\\\([0-9]{1,3}|u[0-9a-f]{4}|.)",
        engine: "Python re",
        url: "https://github.com/scikit-learn/scikit-learn/blob/a456b324bc68cf86ef4394f36debe83d829fb124/sklearn/externals/_arff.py#L275",
        dialect: "python",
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
        index: 3628usize,
        id: "4bcfface674b002c",
        pattern: "/data/(data|user/\\d+)/(.+)/files",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/platformdirs/android.py#L198",
        dialect: "python",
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
        index: 3341usize,
        id: "3748b5f2c41abb0e",
        pattern: "--f(77|90)flags=(.*)",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/_backends/_meson.py#L247",
        dialect: "python",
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
        index: 13477usize,
        id: "c88c3a0f49d57d0b",
        pattern: "inline(?P<type>Video|Audio|YouTube)Data\\.push\\((?P<json_data>[^)]+)\\);",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/abc.py#L134",
        dialect: "python",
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
        index: 7493usize,
        id: "41f1eb66ab9ddc32",
        pattern: "\\\\(\\'|\\\"|\\\\|[abfnrtv]|x.{0,2}|[0-7]{1,3})",
        engine: "Python re",
        url: "https://github.com/psf/black/blob/8947c48ef2077c3a301b03c1e814dc2e3f78436e/src/blib2to3/pgen2/literals.py#L52",
        dialect: "python",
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
        index: 14899usize,
        id: "d28ed6e94f808174",
        pattern: "(?i)@hotmail\\.(co|co\\.uk|com|de|dk|eu|fr|it|net|org|se)",
        engine: "Python re",
        url: "https://github.com/nyaadevs/nyaa/blob/4fe0ff5b1aa7ec7c9bb2667d97e10ce2a318c676/config.example.py#L66",
        dialect: "python",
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
        index: 14901usize,
        id: "1d75727428aa0630",
        pattern: "(?i)@outlook\\.(at|be|cl|co|co\\.(id|il|nz|th)|com|com\\.(ar|au|au|br|gr|pe|tr|vn)|cz|de|de|dk|dk|es|eu|fr|fr|hu|ie|in|it|it|jp|kr|lv|my|org|ph|pt|sa|se|sg|sk)",
        engine: "Python re",
        url: "https://github.com/nyaadevs/nyaa/blob/4fe0ff5b1aa7ec7c9bb2667d97e10ce2a318c676/config.example.py#L68",
        dialect: "python",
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
        index: 14900usize,
        id: "403ac90b9cf73aa9",
        pattern: "(?i)@live\\.(co|co.uk|com|de|dk|eu|fr|it|net|org|se|no)",
        engine: "Python re",
        url: "https://github.com/nyaadevs/nyaa/blob/4fe0ff5b1aa7ec7c9bb2667d97e10ce2a318c676/config.example.py#L67",
        dialect: "python",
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
        index: 15018usize,
        id: "b196b2878fe1953f",
        pattern: "testcase\\s+cagent\\s+(\\S+)\\s+(pass|reject)\\s+(\\d+)",
        engine: "Python re",
        url: "https://github.com/oscomp/testsuits-for-oskernel/blob/b5ec6ef8497e1818cbdec3b54bb722f036e57972/judge/judge_cagent-glibc.py#L25",
        dialect: "python",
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
        index: 15583usize,
        id: "e2862baf2364d0ba",
        pattern: "you\\s+are\\s+now\\s+(a|an|in)\\s+",
        engine: "Python re",
        url: "https://github.com/anjijava16/account_check_agentic_orchestrator/blob/82d048c80f59fd885fe496d41f28aa74b8332b60/app/security/guardrails.py#L27",
        dialect: "python",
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
        index: 4745usize,
        id: "be8d92b85f95f3e7",
        pattern: "CONSTRAINT\\s+(?:\"(.+?)\"|(\\w+))\\s+PRIMARY\\s+KEY",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/dialects/sqlite/base.py#L2614",
        dialect: "python",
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
        index: 15472usize,
        id: "78ef92b5ab25ba3e",
        pattern: "<meta[^>]+(?:property|name)=[\"\\']([^\"\\']+)[\"\\'][^>]+content=[\"\\']([^\"\\']*)[\"\\']",
        engine: "Python re",
        url: "https://github.com/SpatariuRares/agente_immobiliare/blob/24694c4113619ebb00c51cba1ec6ecc81284ce4a/plugins/valuta-immobile/core/listing_parser.py#L29",
        dialect: "python",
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
        index: 3640usize,
        id: "782c0770dc68d699",
        pattern: "/mnt/expand/[a-fA-F0-9-]{36}/(data|user/\\d+)/(.+)/files",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/platformdirs/android.py#L208",
        dialect: "python",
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
    fn setup_native_29365e480108902e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_29365E480108902E,
        GROUP_NAME,
        "count_python_s_pyyaml_redis_d_29365e480108902e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_29365e480108902e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_29365e480108902e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_29365e480108902e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_29365e480108902e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_29365e480108902e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_29365e480108902e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_29365e480108902e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_29365e480108902e)]
    #[bench::space_run(args = (8usize), setup = setup_native_29365e480108902e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_29365e480108902e)]
    #[bench::alternating(args = (10usize), setup = setup_native_29365e480108902e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_29365e480108902e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_29365e480108902e)]
    fn native_29365e480108902e(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_29365e480108902e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_29365e480108902e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_29365E480108902E,
        GROUP_NAME,
        "count_rust_s_pyyaml_redis_d_29365e480108902e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_29365e480108902e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_29365e480108902e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_29365e480108902e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_29365e480108902e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_29365e480108902e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_29365e480108902e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_29365e480108902e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_29365e480108902e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_29365e480108902e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_29365e480108902e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_29365e480108902e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_29365e480108902e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_29365e480108902e)]
    fn rust_29365e480108902e(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_29365e480108902e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_29365e480108902e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_29365E480108902E,
        GROUP_NAME,
        "count_rust_s_pyyaml_redis_d_29365e480108902e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_29365e480108902e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_29365e480108902e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_29365e480108902e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_29365e480108902e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_29365e480108902e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_29365e480108902e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_29365e480108902e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_29365e480108902e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_29365e480108902e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_29365e480108902e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_29365e480108902e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_29365e480108902e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_29365e480108902e)]
    fn reference_29365e480108902e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_29365e480108902e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_da1d30a2f9e7768a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DA1D30A2F9E7768A,
        GROUP_NAME,
        "count_python_s_0x_0_9a_da1d30a2f9e7768a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_da1d30a2f9e7768a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_da1d30a2f9e7768a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_da1d30a2f9e7768a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_da1d30a2f9e7768a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_da1d30a2f9e7768a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_da1d30a2f9e7768a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_da1d30a2f9e7768a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_da1d30a2f9e7768a)]
    #[bench::space_run(args = (8usize), setup = setup_native_da1d30a2f9e7768a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_da1d30a2f9e7768a)]
    #[bench::alternating(args = (10usize), setup = setup_native_da1d30a2f9e7768a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_da1d30a2f9e7768a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_da1d30a2f9e7768a)]
    fn native_da1d30a2f9e7768a(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_da1d30a2f9e7768a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_da1d30a2f9e7768a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DA1D30A2F9E7768A,
        GROUP_NAME,
        "count_rust_s_0x_0_9a_da1d30a2f9e7768a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_da1d30a2f9e7768a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_da1d30a2f9e7768a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_da1d30a2f9e7768a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_da1d30a2f9e7768a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_da1d30a2f9e7768a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_da1d30a2f9e7768a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_da1d30a2f9e7768a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_da1d30a2f9e7768a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_da1d30a2f9e7768a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_da1d30a2f9e7768a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_da1d30a2f9e7768a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_da1d30a2f9e7768a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_da1d30a2f9e7768a)]
    fn rust_da1d30a2f9e7768a(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_da1d30a2f9e7768a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_da1d30a2f9e7768a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DA1D30A2F9E7768A,
        GROUP_NAME,
        "count_rust_s_0x_0_9a_da1d30a2f9e7768a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_da1d30a2f9e7768a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_da1d30a2f9e7768a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_da1d30a2f9e7768a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_da1d30a2f9e7768a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_da1d30a2f9e7768a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_da1d30a2f9e7768a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_da1d30a2f9e7768a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_da1d30a2f9e7768a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_da1d30a2f9e7768a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_da1d30a2f9e7768a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_da1d30a2f9e7768a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_da1d30a2f9e7768a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_da1d30a2f9e7768a)]
    fn reference_da1d30a2f9e7768a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_da1d30a2f9e7768a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_947850334c3c492f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_947850334C3C492F,
        GROUP_NAME,
        "count_python_0_9_0_9ee_947850334c3c492f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_947850334c3c492f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_947850334c3c492f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_947850334c3c492f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_947850334c3c492f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_947850334c3c492f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_947850334c3c492f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_947850334c3c492f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_947850334c3c492f)]
    #[bench::space_run(args = (8usize), setup = setup_native_947850334c3c492f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_947850334c3c492f)]
    #[bench::alternating(args = (10usize), setup = setup_native_947850334c3c492f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_947850334c3c492f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_947850334c3c492f)]
    fn native_947850334c3c492f(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_947850334c3c492f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_947850334c3c492f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_947850334C3C492F,
        GROUP_NAME,
        "count_rust_0_9_0_9ee_947850334c3c492f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_947850334c3c492f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_947850334c3c492f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_947850334c3c492f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_947850334c3c492f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_947850334c3c492f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_947850334c3c492f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_947850334c3c492f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_947850334c3c492f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_947850334c3c492f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_947850334c3c492f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_947850334c3c492f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_947850334c3c492f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_947850334c3c492f)]
    fn rust_947850334c3c492f(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_947850334c3c492f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_947850334c3c492f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_947850334C3C492F,
        GROUP_NAME,
        "count_rust_0_9_0_9ee_947850334c3c492f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_947850334c3c492f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_947850334c3c492f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_947850334c3c492f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_947850334c3c492f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_947850334c3c492f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_947850334c3c492f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_947850334c3c492f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_947850334c3c492f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_947850334c3c492f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_947850334c3c492f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_947850334c3c492f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_947850334c3c492f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_947850334c3c492f)]
    fn reference_947850334c3c492f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_947850334c3c492f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_28f4fd7c2f6fa740(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_28F4FD7C2F6FA740,
        GROUP_NAME,
        "count_python_n_hint_awaiting_questions_28f4fd7c2f6fa740"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_28f4fd7c2f6fa740)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_28f4fd7c2f6fa740)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_28f4fd7c2f6fa740)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_28f4fd7c2f6fa740)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_28f4fd7c2f6fa740)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_28f4fd7c2f6fa740)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_28f4fd7c2f6fa740)]
    #[bench::zero_run(args = (7usize), setup = setup_native_28f4fd7c2f6fa740)]
    #[bench::space_run(args = (8usize), setup = setup_native_28f4fd7c2f6fa740)]
    #[bench::newline_run(args = (9usize), setup = setup_native_28f4fd7c2f6fa740)]
    #[bench::alternating(args = (10usize), setup = setup_native_28f4fd7c2f6fa740)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_28f4fd7c2f6fa740)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_28f4fd7c2f6fa740)]
    fn native_28f4fd7c2f6fa740(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_28f4fd7c2f6fa740"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_28f4fd7c2f6fa740(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_28F4FD7C2F6FA740,
        GROUP_NAME,
        "count_rust_n_hint_awaiting_questions_28f4fd7c2f6fa740"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_28f4fd7c2f6fa740)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_28f4fd7c2f6fa740)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_28f4fd7c2f6fa740)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_28f4fd7c2f6fa740)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_28f4fd7c2f6fa740)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_28f4fd7c2f6fa740)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_28f4fd7c2f6fa740)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_28f4fd7c2f6fa740)]
    #[bench::space_run(args = (8usize), setup = setup_rust_28f4fd7c2f6fa740)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_28f4fd7c2f6fa740)]
    #[bench::alternating(args = (10usize), setup = setup_rust_28f4fd7c2f6fa740)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_28f4fd7c2f6fa740)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_28f4fd7c2f6fa740)]
    fn rust_28f4fd7c2f6fa740(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_28f4fd7c2f6fa740"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_28f4fd7c2f6fa740(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_28F4FD7C2F6FA740,
        GROUP_NAME,
        "count_rust_n_hint_awaiting_questions_28f4fd7c2f6fa740"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_28f4fd7c2f6fa740)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_28f4fd7c2f6fa740)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_28f4fd7c2f6fa740)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_28f4fd7c2f6fa740)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_28f4fd7c2f6fa740)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_28f4fd7c2f6fa740)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_28f4fd7c2f6fa740)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_28f4fd7c2f6fa740)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_28f4fd7c2f6fa740)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_28f4fd7c2f6fa740)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_28f4fd7c2f6fa740)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_28f4fd7c2f6fa740)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_28f4fd7c2f6fa740)]
    fn reference_28f4fd7c2f6fa740(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_28f4fd7c2f6fa740"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ad04ec9bf26baa1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AD04EC9BF26BAA1F,
        GROUP_NAME,
        "count_python_0_2_response_answer_ad04ec9bf26baa1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ad04ec9bf26baa1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ad04ec9bf26baa1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ad04ec9bf26baa1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ad04ec9bf26baa1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ad04ec9bf26baa1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ad04ec9bf26baa1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ad04ec9bf26baa1f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ad04ec9bf26baa1f)]
    #[bench::space_run(args = (8usize), setup = setup_native_ad04ec9bf26baa1f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ad04ec9bf26baa1f)]
    #[bench::alternating(args = (10usize), setup = setup_native_ad04ec9bf26baa1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ad04ec9bf26baa1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ad04ec9bf26baa1f)]
    fn native_ad04ec9bf26baa1f(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ad04ec9bf26baa1f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ad04ec9bf26baa1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AD04EC9BF26BAA1F,
        GROUP_NAME,
        "count_rust_0_2_response_answer_ad04ec9bf26baa1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ad04ec9bf26baa1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ad04ec9bf26baa1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ad04ec9bf26baa1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ad04ec9bf26baa1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ad04ec9bf26baa1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ad04ec9bf26baa1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ad04ec9bf26baa1f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ad04ec9bf26baa1f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ad04ec9bf26baa1f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ad04ec9bf26baa1f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ad04ec9bf26baa1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ad04ec9bf26baa1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ad04ec9bf26baa1f)]
    fn rust_ad04ec9bf26baa1f(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ad04ec9bf26baa1f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad04ec9bf26baa1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD04EC9BF26BAA1F,
        GROUP_NAME,
        "count_rust_0_2_response_answer_ad04ec9bf26baa1f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad04ec9bf26baa1f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad04ec9bf26baa1f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad04ec9bf26baa1f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad04ec9bf26baa1f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad04ec9bf26baa1f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad04ec9bf26baa1f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad04ec9bf26baa1f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad04ec9bf26baa1f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad04ec9bf26baa1f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad04ec9bf26baa1f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad04ec9bf26baa1f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad04ec9bf26baa1f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad04ec9bf26baa1f)]
    fn reference_ad04ec9bf26baa1f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad04ec9bf26baa1f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5cc5264d51e828de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5CC5264D51E828DE,
        GROUP_NAME,
        "count_python_home_users_w_5cc5264d51e828de"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5cc5264d51e828de)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5cc5264d51e828de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5cc5264d51e828de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5cc5264d51e828de)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5cc5264d51e828de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5cc5264d51e828de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5cc5264d51e828de)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5cc5264d51e828de)]
    #[bench::space_run(args = (8usize), setup = setup_native_5cc5264d51e828de)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5cc5264d51e828de)]
    #[bench::alternating(args = (10usize), setup = setup_native_5cc5264d51e828de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5cc5264d51e828de)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5cc5264d51e828de)]
    fn native_5cc5264d51e828de(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5cc5264d51e828de"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5cc5264d51e828de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5CC5264D51E828DE,
        GROUP_NAME,
        "count_rust_home_users_w_5cc5264d51e828de"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5cc5264d51e828de)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5cc5264d51e828de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5cc5264d51e828de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5cc5264d51e828de)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5cc5264d51e828de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5cc5264d51e828de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5cc5264d51e828de)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5cc5264d51e828de)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5cc5264d51e828de)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5cc5264d51e828de)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5cc5264d51e828de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5cc5264d51e828de)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5cc5264d51e828de)]
    fn rust_5cc5264d51e828de(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5cc5264d51e828de"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5cc5264d51e828de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5CC5264D51E828DE,
        GROUP_NAME,
        "count_rust_home_users_w_5cc5264d51e828de"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5cc5264d51e828de)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5cc5264d51e828de)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5cc5264d51e828de)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5cc5264d51e828de)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5cc5264d51e828de)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5cc5264d51e828de)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5cc5264d51e828de)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5cc5264d51e828de)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5cc5264d51e828de)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5cc5264d51e828de)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5cc5264d51e828de)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5cc5264d51e828de)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5cc5264d51e828de)]
    fn reference_5cc5264d51e828de(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5cc5264d51e828de"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8e3006680a342a2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8E3006680A342A2C,
        GROUP_NAME,
        "count_rust_p_key_quoted_key_8e3006680a342a2c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8e3006680a342a2c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8e3006680a342a2c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8e3006680a342a2c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8e3006680a342a2c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8e3006680a342a2c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8e3006680a342a2c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8e3006680a342a2c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8e3006680a342a2c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8e3006680a342a2c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8e3006680a342a2c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8e3006680a342a2c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8e3006680a342a2c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8e3006680a342a2c)]
    fn rust_8e3006680a342a2c(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8e3006680a342a2c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8e3006680a342a2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8E3006680A342A2C,
        GROUP_NAME,
        "count_rust_p_key_quoted_key_8e3006680a342a2c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8e3006680a342a2c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8e3006680a342a2c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8e3006680a342a2c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8e3006680a342a2c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8e3006680a342a2c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8e3006680a342a2c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8e3006680a342a2c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8e3006680a342a2c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8e3006680a342a2c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8e3006680a342a2c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8e3006680a342a2c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8e3006680a342a2c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8e3006680a342a2c)]
    fn reference_8e3006680a342a2c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8e3006680a342a2c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9572dd0d9ae9c2db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9572DD0D9AE9C2DB,
        GROUP_NAME,
        "count_rust_pattern_9572dd0d9ae9c2db"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9572dd0d9ae9c2db)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9572dd0d9ae9c2db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9572dd0d9ae9c2db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9572dd0d9ae9c2db)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9572dd0d9ae9c2db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9572dd0d9ae9c2db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9572dd0d9ae9c2db)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9572dd0d9ae9c2db)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9572dd0d9ae9c2db)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9572dd0d9ae9c2db)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9572dd0d9ae9c2db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9572dd0d9ae9c2db)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9572dd0d9ae9c2db)]
    fn rust_9572dd0d9ae9c2db(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9572dd0d9ae9c2db"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9572dd0d9ae9c2db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9572DD0D9AE9C2DB,
        GROUP_NAME,
        "count_rust_pattern_9572dd0d9ae9c2db"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9572dd0d9ae9c2db)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9572dd0d9ae9c2db)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9572dd0d9ae9c2db)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9572dd0d9ae9c2db)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9572dd0d9ae9c2db)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9572dd0d9ae9c2db)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9572dd0d9ae9c2db)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9572dd0d9ae9c2db)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9572dd0d9ae9c2db)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9572dd0d9ae9c2db)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9572dd0d9ae9c2db)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9572dd0d9ae9c2db)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9572dd0d9ae9c2db)]
    fn reference_9572dd0d9ae9c2db(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9572dd0d9ae9c2db"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_42e55d410ce5ef3a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_42E55D410CE5EF3A,
        GROUP_NAME,
        "count_rust_start_of_non_capturing_42e55d410ce5ef3a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_42e55d410ce5ef3a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_42e55d410ce5ef3a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_42e55d410ce5ef3a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_42e55d410ce5ef3a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_42e55d410ce5ef3a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_42e55d410ce5ef3a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_42e55d410ce5ef3a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_42e55d410ce5ef3a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_42e55d410ce5ef3a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_42e55d410ce5ef3a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_42e55d410ce5ef3a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_42e55d410ce5ef3a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_42e55d410ce5ef3a)]
    fn rust_42e55d410ce5ef3a(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_42e55d410ce5ef3a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_42e55d410ce5ef3a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_42E55D410CE5EF3A,
        GROUP_NAME,
        "count_rust_start_of_non_capturing_42e55d410ce5ef3a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_42e55d410ce5ef3a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_42e55d410ce5ef3a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_42e55d410ce5ef3a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_42e55d410ce5ef3a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_42e55d410ce5ef3a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_42e55d410ce5ef3a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_42e55d410ce5ef3a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_42e55d410ce5ef3a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_42e55d410ce5ef3a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_42e55d410ce5ef3a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_42e55d410ce5ef3a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_42e55d410ce5ef3a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_42e55d410ce5ef3a)]
    fn reference_42e55d410ce5ef3a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_42e55d410ce5ef3a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b769ff68d1e14252(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B769FF68D1E14252,
        GROUP_NAME,
        "count_python_sec_fig_tbl_eq_b769ff68d1e14252"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b769ff68d1e14252)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b769ff68d1e14252)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b769ff68d1e14252)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b769ff68d1e14252)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b769ff68d1e14252)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b769ff68d1e14252)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b769ff68d1e14252)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b769ff68d1e14252)]
    #[bench::space_run(args = (8usize), setup = setup_native_b769ff68d1e14252)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b769ff68d1e14252)]
    #[bench::alternating(args = (10usize), setup = setup_native_b769ff68d1e14252)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b769ff68d1e14252)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b769ff68d1e14252)]
    fn native_b769ff68d1e14252(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b769ff68d1e14252"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b769ff68d1e14252(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B769FF68D1E14252,
        GROUP_NAME,
        "count_rust_sec_fig_tbl_eq_b769ff68d1e14252"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b769ff68d1e14252)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b769ff68d1e14252)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b769ff68d1e14252)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b769ff68d1e14252)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b769ff68d1e14252)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b769ff68d1e14252)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b769ff68d1e14252)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b769ff68d1e14252)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b769ff68d1e14252)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b769ff68d1e14252)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b769ff68d1e14252)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b769ff68d1e14252)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b769ff68d1e14252)]
    fn rust_b769ff68d1e14252(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b769ff68d1e14252"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b769ff68d1e14252(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B769FF68D1E14252,
        GROUP_NAME,
        "count_rust_sec_fig_tbl_eq_b769ff68d1e14252"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b769ff68d1e14252)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b769ff68d1e14252)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b769ff68d1e14252)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b769ff68d1e14252)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b769ff68d1e14252)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b769ff68d1e14252)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b769ff68d1e14252)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b769ff68d1e14252)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b769ff68d1e14252)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b769ff68d1e14252)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b769ff68d1e14252)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b769ff68d1e14252)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b769ff68d1e14252)]
    fn reference_b769ff68d1e14252(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b769ff68d1e14252"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cc8cb996e6ade297(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CC8CB996E6ADE297,
        GROUP_NAME,
        "count_python_layers_d_self_attn_cc8cb996e6ade297"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cc8cb996e6ade297)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cc8cb996e6ade297)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cc8cb996e6ade297)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cc8cb996e6ade297)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cc8cb996e6ade297)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cc8cb996e6ade297)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cc8cb996e6ade297)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cc8cb996e6ade297)]
    #[bench::space_run(args = (8usize), setup = setup_native_cc8cb996e6ade297)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cc8cb996e6ade297)]
    #[bench::alternating(args = (10usize), setup = setup_native_cc8cb996e6ade297)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cc8cb996e6ade297)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cc8cb996e6ade297)]
    fn native_cc8cb996e6ade297(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cc8cb996e6ade297"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc8cb996e6ade297(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC8CB996E6ADE297,
        GROUP_NAME,
        "count_rust_layers_d_self_attn_cc8cb996e6ade297"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc8cb996e6ade297)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc8cb996e6ade297)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc8cb996e6ade297)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc8cb996e6ade297)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc8cb996e6ade297)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc8cb996e6ade297)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc8cb996e6ade297)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc8cb996e6ade297)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc8cb996e6ade297)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc8cb996e6ade297)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc8cb996e6ade297)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc8cb996e6ade297)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc8cb996e6ade297)]
    fn rust_cc8cb996e6ade297(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc8cb996e6ade297"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc8cb996e6ade297(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC8CB996E6ADE297,
        GROUP_NAME,
        "count_rust_layers_d_self_attn_cc8cb996e6ade297"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc8cb996e6ade297)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc8cb996e6ade297)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc8cb996e6ade297)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc8cb996e6ade297)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc8cb996e6ade297)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc8cb996e6ade297)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc8cb996e6ade297)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc8cb996e6ade297)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc8cb996e6ade297)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc8cb996e6ade297)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc8cb996e6ade297)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc8cb996e6ade297)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc8cb996e6ade297)]
    fn reference_cc8cb996e6ade297(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc8cb996e6ade297"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8d53a2c571ce5b6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8D53A2C571CE5B6D,
        GROUP_NAME,
        "count_python_i_msn_com_passport_8d53a2c571ce5b6d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8d53a2c571ce5b6d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8d53a2c571ce5b6d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8d53a2c571ce5b6d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8d53a2c571ce5b6d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8d53a2c571ce5b6d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8d53a2c571ce5b6d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8d53a2c571ce5b6d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8d53a2c571ce5b6d)]
    #[bench::space_run(args = (8usize), setup = setup_native_8d53a2c571ce5b6d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8d53a2c571ce5b6d)]
    #[bench::alternating(args = (10usize), setup = setup_native_8d53a2c571ce5b6d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8d53a2c571ce5b6d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8d53a2c571ce5b6d)]
    fn native_8d53a2c571ce5b6d(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8d53a2c571ce5b6d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8d53a2c571ce5b6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8D53A2C571CE5B6D,
        GROUP_NAME,
        "count_rust_i_msn_com_passport_8d53a2c571ce5b6d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8d53a2c571ce5b6d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8d53a2c571ce5b6d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8d53a2c571ce5b6d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8d53a2c571ce5b6d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8d53a2c571ce5b6d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8d53a2c571ce5b6d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8d53a2c571ce5b6d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8d53a2c571ce5b6d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8d53a2c571ce5b6d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8d53a2c571ce5b6d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8d53a2c571ce5b6d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8d53a2c571ce5b6d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8d53a2c571ce5b6d)]
    fn rust_8d53a2c571ce5b6d(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8d53a2c571ce5b6d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8d53a2c571ce5b6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8D53A2C571CE5B6D,
        GROUP_NAME,
        "count_rust_i_msn_com_passport_8d53a2c571ce5b6d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8d53a2c571ce5b6d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8d53a2c571ce5b6d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8d53a2c571ce5b6d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8d53a2c571ce5b6d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8d53a2c571ce5b6d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8d53a2c571ce5b6d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8d53a2c571ce5b6d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8d53a2c571ce5b6d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8d53a2c571ce5b6d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8d53a2c571ce5b6d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8d53a2c571ce5b6d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8d53a2c571ce5b6d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8d53a2c571ce5b6d)]
    fn reference_8d53a2c571ce5b6d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8d53a2c571ce5b6d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5e4a39b82b80660b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5E4A39B82B80660B,
        GROUP_NAME,
        "count_python_lr_d_d_d_5e4a39b82b80660b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5e4a39b82b80660b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5e4a39b82b80660b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5e4a39b82b80660b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5e4a39b82b80660b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5e4a39b82b80660b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5e4a39b82b80660b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5e4a39b82b80660b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5e4a39b82b80660b)]
    #[bench::space_run(args = (8usize), setup = setup_native_5e4a39b82b80660b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5e4a39b82b80660b)]
    #[bench::alternating(args = (10usize), setup = setup_native_5e4a39b82b80660b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5e4a39b82b80660b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5e4a39b82b80660b)]
    fn native_5e4a39b82b80660b(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5e4a39b82b80660b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5e4a39b82b80660b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5E4A39B82B80660B,
        GROUP_NAME,
        "count_rust_lr_d_d_d_5e4a39b82b80660b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5e4a39b82b80660b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5e4a39b82b80660b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5e4a39b82b80660b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5e4a39b82b80660b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5e4a39b82b80660b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5e4a39b82b80660b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5e4a39b82b80660b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5e4a39b82b80660b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5e4a39b82b80660b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5e4a39b82b80660b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5e4a39b82b80660b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5e4a39b82b80660b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5e4a39b82b80660b)]
    fn rust_5e4a39b82b80660b(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5e4a39b82b80660b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5e4a39b82b80660b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5E4A39B82B80660B,
        GROUP_NAME,
        "count_rust_lr_d_d_d_5e4a39b82b80660b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5e4a39b82b80660b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5e4a39b82b80660b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5e4a39b82b80660b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5e4a39b82b80660b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5e4a39b82b80660b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5e4a39b82b80660b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5e4a39b82b80660b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5e4a39b82b80660b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5e4a39b82b80660b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5e4a39b82b80660b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5e4a39b82b80660b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5e4a39b82b80660b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5e4a39b82b80660b)]
    fn reference_5e4a39b82b80660b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5e4a39b82b80660b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_397a812852c45839(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_397A812852C45839,
        GROUP_NAME,
        "count_python_label_smoothing_d_d_397a812852c45839"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_397a812852c45839)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_397a812852c45839)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_397a812852c45839)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_397a812852c45839)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_397a812852c45839)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_397a812852c45839)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_397a812852c45839)]
    #[bench::zero_run(args = (7usize), setup = setup_native_397a812852c45839)]
    #[bench::space_run(args = (8usize), setup = setup_native_397a812852c45839)]
    #[bench::newline_run(args = (9usize), setup = setup_native_397a812852c45839)]
    #[bench::alternating(args = (10usize), setup = setup_native_397a812852c45839)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_397a812852c45839)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_397a812852c45839)]
    fn native_397a812852c45839(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_397a812852c45839"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_397a812852c45839(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_397A812852C45839,
        GROUP_NAME,
        "count_rust_label_smoothing_d_d_397a812852c45839"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_397a812852c45839)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_397a812852c45839)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_397a812852c45839)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_397a812852c45839)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_397a812852c45839)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_397a812852c45839)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_397a812852c45839)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_397a812852c45839)]
    #[bench::space_run(args = (8usize), setup = setup_rust_397a812852c45839)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_397a812852c45839)]
    #[bench::alternating(args = (10usize), setup = setup_rust_397a812852c45839)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_397a812852c45839)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_397a812852c45839)]
    fn rust_397a812852c45839(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_397a812852c45839"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_397a812852c45839(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_397A812852C45839,
        GROUP_NAME,
        "count_rust_label_smoothing_d_d_397a812852c45839"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_397a812852c45839)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_397a812852c45839)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_397a812852c45839)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_397a812852c45839)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_397a812852c45839)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_397a812852c45839)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_397a812852c45839)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_397a812852c45839)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_397a812852c45839)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_397a812852c45839)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_397a812852c45839)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_397a812852c45839)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_397a812852c45839)]
    fn reference_397a812852c45839(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_397a812852c45839"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ce43586c7a2633a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CE43586C7A2633A8,
        GROUP_NAME,
        "count_python_https_thumbs_d_api_ce43586c7a2633a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ce43586c7a2633a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ce43586c7a2633a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ce43586c7a2633a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ce43586c7a2633a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ce43586c7a2633a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ce43586c7a2633a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ce43586c7a2633a8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ce43586c7a2633a8)]
    #[bench::space_run(args = (8usize), setup = setup_native_ce43586c7a2633a8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ce43586c7a2633a8)]
    #[bench::alternating(args = (10usize), setup = setup_native_ce43586c7a2633a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ce43586c7a2633a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ce43586c7a2633a8)]
    fn native_ce43586c7a2633a8(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ce43586c7a2633a8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ce43586c7a2633a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CE43586C7A2633A8,
        GROUP_NAME,
        "count_rust_https_thumbs_d_api_ce43586c7a2633a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ce43586c7a2633a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ce43586c7a2633a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ce43586c7a2633a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ce43586c7a2633a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ce43586c7a2633a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ce43586c7a2633a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ce43586c7a2633a8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ce43586c7a2633a8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ce43586c7a2633a8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ce43586c7a2633a8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ce43586c7a2633a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ce43586c7a2633a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ce43586c7a2633a8)]
    fn rust_ce43586c7a2633a8(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ce43586c7a2633a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ce43586c7a2633a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CE43586C7A2633A8,
        GROUP_NAME,
        "count_rust_https_thumbs_d_api_ce43586c7a2633a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ce43586c7a2633a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ce43586c7a2633a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ce43586c7a2633a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ce43586c7a2633a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ce43586c7a2633a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ce43586c7a2633a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ce43586c7a2633a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ce43586c7a2633a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ce43586c7a2633a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ce43586c7a2633a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ce43586c7a2633a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ce43586c7a2633a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ce43586c7a2633a8)]
    fn reference_ce43586c7a2633a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ce43586c7a2633a8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0bec7842ae78f5a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0BEC7842AE78F5A5,
        GROUP_NAME,
        "count_python_d_x_da_fa_0bec7842ae78f5a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0bec7842ae78f5a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0bec7842ae78f5a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0bec7842ae78f5a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0bec7842ae78f5a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0bec7842ae78f5a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0bec7842ae78f5a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0bec7842ae78f5a5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0bec7842ae78f5a5)]
    #[bench::space_run(args = (8usize), setup = setup_native_0bec7842ae78f5a5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0bec7842ae78f5a5)]
    #[bench::alternating(args = (10usize), setup = setup_native_0bec7842ae78f5a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0bec7842ae78f5a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0bec7842ae78f5a5)]
    fn native_0bec7842ae78f5a5(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0bec7842ae78f5a5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0bec7842ae78f5a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0BEC7842AE78F5A5,
        GROUP_NAME,
        "count_rust_d_x_da_fa_0bec7842ae78f5a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0bec7842ae78f5a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0bec7842ae78f5a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0bec7842ae78f5a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0bec7842ae78f5a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0bec7842ae78f5a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0bec7842ae78f5a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0bec7842ae78f5a5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0bec7842ae78f5a5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0bec7842ae78f5a5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0bec7842ae78f5a5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0bec7842ae78f5a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0bec7842ae78f5a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0bec7842ae78f5a5)]
    fn rust_0bec7842ae78f5a5(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0bec7842ae78f5a5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0bec7842ae78f5a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0BEC7842AE78F5A5,
        GROUP_NAME,
        "count_rust_d_x_da_fa_0bec7842ae78f5a5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0bec7842ae78f5a5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0bec7842ae78f5a5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0bec7842ae78f5a5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0bec7842ae78f5a5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0bec7842ae78f5a5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0bec7842ae78f5a5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0bec7842ae78f5a5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0bec7842ae78f5a5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0bec7842ae78f5a5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0bec7842ae78f5a5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0bec7842ae78f5a5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0bec7842ae78f5a5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0bec7842ae78f5a5)]
    fn reference_0bec7842ae78f5a5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0bec7842ae78f5a5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0a0a9709984728ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0A0A9709984728CA,
        GROUP_NAME,
        "count_python_0_9_xx_0_0a0a9709984728ca"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0a0a9709984728ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0a0a9709984728ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0a0a9709984728ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0a0a9709984728ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0a0a9709984728ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0a0a9709984728ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0a0a9709984728ca)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0a0a9709984728ca)]
    #[bench::space_run(args = (8usize), setup = setup_native_0a0a9709984728ca)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0a0a9709984728ca)]
    #[bench::alternating(args = (10usize), setup = setup_native_0a0a9709984728ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0a0a9709984728ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0a0a9709984728ca)]
    fn native_0a0a9709984728ca(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0a0a9709984728ca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0a0a9709984728ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0A0A9709984728CA,
        GROUP_NAME,
        "count_rust_0_9_xx_0_0a0a9709984728ca"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0a0a9709984728ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0a0a9709984728ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0a0a9709984728ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0a0a9709984728ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0a0a9709984728ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0a0a9709984728ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0a0a9709984728ca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0a0a9709984728ca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0a0a9709984728ca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0a0a9709984728ca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0a0a9709984728ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0a0a9709984728ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0a0a9709984728ca)]
    fn rust_0a0a9709984728ca(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0a0a9709984728ca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0a0a9709984728ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0A0A9709984728CA,
        GROUP_NAME,
        "count_rust_0_9_xx_0_0a0a9709984728ca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0a0a9709984728ca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0a0a9709984728ca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0a0a9709984728ca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0a0a9709984728ca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0a0a9709984728ca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0a0a9709984728ca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0a0a9709984728ca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0a0a9709984728ca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0a0a9709984728ca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0a0a9709984728ca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0a0a9709984728ca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0a0a9709984728ca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0a0a9709984728ca)]
    fn reference_0a0a9709984728ca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0a0a9709984728ca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0d34faa449856810(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0D34FAA449856810,
        GROUP_NAME,
        "count_rust_t_0_q_x_0d34faa449856810"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0d34faa449856810)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0d34faa449856810)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0d34faa449856810)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0d34faa449856810)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0d34faa449856810)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0d34faa449856810)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0d34faa449856810)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0d34faa449856810)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0d34faa449856810)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0d34faa449856810)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0d34faa449856810)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0d34faa449856810)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0d34faa449856810)]
    fn rust_0d34faa449856810(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0d34faa449856810"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0d34faa449856810(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0D34FAA449856810,
        GROUP_NAME,
        "count_rust_t_0_q_x_0d34faa449856810"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0d34faa449856810)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0d34faa449856810)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0d34faa449856810)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0d34faa449856810)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0d34faa449856810)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0d34faa449856810)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0d34faa449856810)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0d34faa449856810)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0d34faa449856810)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0d34faa449856810)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0d34faa449856810)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0d34faa449856810)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0d34faa449856810)]
    fn reference_0d34faa449856810(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0d34faa449856810"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dea7ee1291e44631(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DEA7EE1291E44631,
        GROUP_NAME,
        "count_python_checkpoint_d_d_d_dea7ee1291e44631"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dea7ee1291e44631)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dea7ee1291e44631)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dea7ee1291e44631)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dea7ee1291e44631)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dea7ee1291e44631)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dea7ee1291e44631)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dea7ee1291e44631)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dea7ee1291e44631)]
    #[bench::space_run(args = (8usize), setup = setup_native_dea7ee1291e44631)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dea7ee1291e44631)]
    #[bench::alternating(args = (10usize), setup = setup_native_dea7ee1291e44631)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dea7ee1291e44631)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dea7ee1291e44631)]
    fn native_dea7ee1291e44631(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dea7ee1291e44631"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dea7ee1291e44631(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DEA7EE1291E44631,
        GROUP_NAME,
        "count_rust_checkpoint_d_d_d_dea7ee1291e44631"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dea7ee1291e44631)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dea7ee1291e44631)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dea7ee1291e44631)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dea7ee1291e44631)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dea7ee1291e44631)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dea7ee1291e44631)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dea7ee1291e44631)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dea7ee1291e44631)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dea7ee1291e44631)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dea7ee1291e44631)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dea7ee1291e44631)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dea7ee1291e44631)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dea7ee1291e44631)]
    fn rust_dea7ee1291e44631(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dea7ee1291e44631"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dea7ee1291e44631(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DEA7EE1291E44631,
        GROUP_NAME,
        "count_rust_checkpoint_d_d_d_dea7ee1291e44631"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dea7ee1291e44631)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dea7ee1291e44631)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dea7ee1291e44631)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dea7ee1291e44631)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dea7ee1291e44631)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dea7ee1291e44631)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dea7ee1291e44631)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dea7ee1291e44631)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dea7ee1291e44631)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dea7ee1291e44631)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dea7ee1291e44631)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dea7ee1291e44631)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dea7ee1291e44631)]
    fn reference_dea7ee1291e44631(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dea7ee1291e44631"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bd29dfe29a09c479(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BD29DFE29A09C479,
        GROUP_NAME,
        "count_python_0_9_1_3_bd29dfe29a09c479"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bd29dfe29a09c479)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bd29dfe29a09c479)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bd29dfe29a09c479)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bd29dfe29a09c479)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bd29dfe29a09c479)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bd29dfe29a09c479)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bd29dfe29a09c479)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bd29dfe29a09c479)]
    #[bench::space_run(args = (8usize), setup = setup_native_bd29dfe29a09c479)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bd29dfe29a09c479)]
    #[bench::alternating(args = (10usize), setup = setup_native_bd29dfe29a09c479)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bd29dfe29a09c479)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bd29dfe29a09c479)]
    fn native_bd29dfe29a09c479(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bd29dfe29a09c479"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bd29dfe29a09c479(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BD29DFE29A09C479,
        GROUP_NAME,
        "count_rust_0_9_1_3_bd29dfe29a09c479"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bd29dfe29a09c479)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bd29dfe29a09c479)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bd29dfe29a09c479)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bd29dfe29a09c479)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bd29dfe29a09c479)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bd29dfe29a09c479)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bd29dfe29a09c479)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bd29dfe29a09c479)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bd29dfe29a09c479)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bd29dfe29a09c479)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bd29dfe29a09c479)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bd29dfe29a09c479)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bd29dfe29a09c479)]
    fn rust_bd29dfe29a09c479(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bd29dfe29a09c479"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd29dfe29a09c479(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD29DFE29A09C479,
        GROUP_NAME,
        "count_rust_0_9_1_3_bd29dfe29a09c479"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd29dfe29a09c479)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd29dfe29a09c479)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd29dfe29a09c479)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd29dfe29a09c479)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd29dfe29a09c479)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd29dfe29a09c479)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd29dfe29a09c479)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd29dfe29a09c479)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd29dfe29a09c479)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd29dfe29a09c479)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd29dfe29a09c479)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd29dfe29a09c479)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd29dfe29a09c479)]
    fn reference_bd29dfe29a09c479(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd29dfe29a09c479"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4bcfface674b002c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4BCFFACE674B002C,
        GROUP_NAME,
        "count_python_data_data_user_d_4bcfface674b002c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4bcfface674b002c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4bcfface674b002c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4bcfface674b002c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4bcfface674b002c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4bcfface674b002c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4bcfface674b002c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4bcfface674b002c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4bcfface674b002c)]
    #[bench::space_run(args = (8usize), setup = setup_native_4bcfface674b002c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4bcfface674b002c)]
    #[bench::alternating(args = (10usize), setup = setup_native_4bcfface674b002c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4bcfface674b002c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4bcfface674b002c)]
    fn native_4bcfface674b002c(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4bcfface674b002c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4bcfface674b002c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4BCFFACE674B002C,
        GROUP_NAME,
        "count_rust_data_data_user_d_4bcfface674b002c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4bcfface674b002c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4bcfface674b002c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4bcfface674b002c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4bcfface674b002c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4bcfface674b002c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4bcfface674b002c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4bcfface674b002c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4bcfface674b002c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4bcfface674b002c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4bcfface674b002c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4bcfface674b002c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4bcfface674b002c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4bcfface674b002c)]
    fn rust_4bcfface674b002c(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4bcfface674b002c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4bcfface674b002c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4BCFFACE674B002C,
        GROUP_NAME,
        "count_rust_data_data_user_d_4bcfface674b002c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4bcfface674b002c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4bcfface674b002c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4bcfface674b002c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4bcfface674b002c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4bcfface674b002c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4bcfface674b002c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4bcfface674b002c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4bcfface674b002c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4bcfface674b002c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4bcfface674b002c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4bcfface674b002c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4bcfface674b002c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4bcfface674b002c)]
    fn reference_4bcfface674b002c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4bcfface674b002c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3748b5f2c41abb0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3748B5F2C41ABB0E,
        GROUP_NAME,
        "count_rust_f_77_90_flags_3748b5f2c41abb0e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3748b5f2c41abb0e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3748b5f2c41abb0e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3748b5f2c41abb0e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3748b5f2c41abb0e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3748b5f2c41abb0e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3748b5f2c41abb0e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3748b5f2c41abb0e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3748b5f2c41abb0e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3748b5f2c41abb0e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3748b5f2c41abb0e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3748b5f2c41abb0e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3748b5f2c41abb0e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3748b5f2c41abb0e)]
    fn rust_3748b5f2c41abb0e(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3748b5f2c41abb0e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3748b5f2c41abb0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3748B5F2C41ABB0E,
        GROUP_NAME,
        "count_rust_f_77_90_flags_3748b5f2c41abb0e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3748b5f2c41abb0e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3748b5f2c41abb0e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3748b5f2c41abb0e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3748b5f2c41abb0e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3748b5f2c41abb0e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3748b5f2c41abb0e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3748b5f2c41abb0e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3748b5f2c41abb0e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3748b5f2c41abb0e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3748b5f2c41abb0e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3748b5f2c41abb0e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3748b5f2c41abb0e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3748b5f2c41abb0e)]
    fn reference_3748b5f2c41abb0e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3748b5f2c41abb0e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c88c3a0f49d57d0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C88C3A0F49D57D0B,
        GROUP_NAME,
        "count_rust_inline_p_type_video_c88c3a0f49d57d0b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c88c3a0f49d57d0b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c88c3a0f49d57d0b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c88c3a0f49d57d0b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c88c3a0f49d57d0b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c88c3a0f49d57d0b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c88c3a0f49d57d0b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c88c3a0f49d57d0b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c88c3a0f49d57d0b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c88c3a0f49d57d0b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c88c3a0f49d57d0b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c88c3a0f49d57d0b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c88c3a0f49d57d0b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c88c3a0f49d57d0b)]
    fn rust_c88c3a0f49d57d0b(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c88c3a0f49d57d0b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c88c3a0f49d57d0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C88C3A0F49D57D0B,
        GROUP_NAME,
        "count_rust_inline_p_type_video_c88c3a0f49d57d0b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c88c3a0f49d57d0b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c88c3a0f49d57d0b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c88c3a0f49d57d0b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c88c3a0f49d57d0b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c88c3a0f49d57d0b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c88c3a0f49d57d0b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c88c3a0f49d57d0b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c88c3a0f49d57d0b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c88c3a0f49d57d0b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c88c3a0f49d57d0b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c88c3a0f49d57d0b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c88c3a0f49d57d0b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c88c3a0f49d57d0b)]
    fn reference_c88c3a0f49d57d0b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c88c3a0f49d57d0b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_41f1eb66ab9ddc32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_41F1EB66AB9DDC32,
        GROUP_NAME,
        "count_python_abfnrtv_x_0_2_41f1eb66ab9ddc32"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_41f1eb66ab9ddc32)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_41f1eb66ab9ddc32)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_41f1eb66ab9ddc32)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_41f1eb66ab9ddc32)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_41f1eb66ab9ddc32)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_41f1eb66ab9ddc32)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_41f1eb66ab9ddc32)]
    #[bench::zero_run(args = (7usize), setup = setup_native_41f1eb66ab9ddc32)]
    #[bench::space_run(args = (8usize), setup = setup_native_41f1eb66ab9ddc32)]
    #[bench::newline_run(args = (9usize), setup = setup_native_41f1eb66ab9ddc32)]
    #[bench::alternating(args = (10usize), setup = setup_native_41f1eb66ab9ddc32)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_41f1eb66ab9ddc32)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_41f1eb66ab9ddc32)]
    fn native_41f1eb66ab9ddc32(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_41f1eb66ab9ddc32"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_41f1eb66ab9ddc32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_41F1EB66AB9DDC32,
        GROUP_NAME,
        "count_rust_abfnrtv_x_0_2_41f1eb66ab9ddc32"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_41f1eb66ab9ddc32)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_41f1eb66ab9ddc32)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_41f1eb66ab9ddc32)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_41f1eb66ab9ddc32)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_41f1eb66ab9ddc32)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_41f1eb66ab9ddc32)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_41f1eb66ab9ddc32)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_41f1eb66ab9ddc32)]
    #[bench::space_run(args = (8usize), setup = setup_rust_41f1eb66ab9ddc32)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_41f1eb66ab9ddc32)]
    #[bench::alternating(args = (10usize), setup = setup_rust_41f1eb66ab9ddc32)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_41f1eb66ab9ddc32)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_41f1eb66ab9ddc32)]
    fn rust_41f1eb66ab9ddc32(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_41f1eb66ab9ddc32"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_41f1eb66ab9ddc32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_41F1EB66AB9DDC32,
        GROUP_NAME,
        "count_rust_abfnrtv_x_0_2_41f1eb66ab9ddc32"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_41f1eb66ab9ddc32)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_41f1eb66ab9ddc32)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_41f1eb66ab9ddc32)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_41f1eb66ab9ddc32)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_41f1eb66ab9ddc32)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_41f1eb66ab9ddc32)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_41f1eb66ab9ddc32)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_41f1eb66ab9ddc32)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_41f1eb66ab9ddc32)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_41f1eb66ab9ddc32)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_41f1eb66ab9ddc32)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_41f1eb66ab9ddc32)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_41f1eb66ab9ddc32)]
    fn reference_41f1eb66ab9ddc32(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_41f1eb66ab9ddc32"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d28ed6e94f808174(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D28ED6E94F808174,
        GROUP_NAME,
        "count_python_i_hotmail_co_co_d28ed6e94f808174"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d28ed6e94f808174)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d28ed6e94f808174)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d28ed6e94f808174)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d28ed6e94f808174)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d28ed6e94f808174)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d28ed6e94f808174)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d28ed6e94f808174)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d28ed6e94f808174)]
    #[bench::space_run(args = (8usize), setup = setup_native_d28ed6e94f808174)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d28ed6e94f808174)]
    #[bench::alternating(args = (10usize), setup = setup_native_d28ed6e94f808174)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d28ed6e94f808174)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d28ed6e94f808174)]
    fn native_d28ed6e94f808174(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d28ed6e94f808174"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d28ed6e94f808174(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D28ED6E94F808174,
        GROUP_NAME,
        "count_rust_i_hotmail_co_co_d28ed6e94f808174"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d28ed6e94f808174)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d28ed6e94f808174)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d28ed6e94f808174)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d28ed6e94f808174)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d28ed6e94f808174)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d28ed6e94f808174)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d28ed6e94f808174)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d28ed6e94f808174)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d28ed6e94f808174)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d28ed6e94f808174)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d28ed6e94f808174)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d28ed6e94f808174)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d28ed6e94f808174)]
    fn rust_d28ed6e94f808174(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d28ed6e94f808174"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d28ed6e94f808174(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D28ED6E94F808174,
        GROUP_NAME,
        "count_rust_i_hotmail_co_co_d28ed6e94f808174"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d28ed6e94f808174)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d28ed6e94f808174)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d28ed6e94f808174)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d28ed6e94f808174)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d28ed6e94f808174)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d28ed6e94f808174)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d28ed6e94f808174)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d28ed6e94f808174)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d28ed6e94f808174)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d28ed6e94f808174)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d28ed6e94f808174)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d28ed6e94f808174)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d28ed6e94f808174)]
    fn reference_d28ed6e94f808174(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d28ed6e94f808174"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1d75727428aa0630(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1D75727428AA0630,
        GROUP_NAME,
        "count_python_i_outlook_at_be_1d75727428aa0630"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1d75727428aa0630)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1d75727428aa0630)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1d75727428aa0630)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1d75727428aa0630)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1d75727428aa0630)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1d75727428aa0630)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1d75727428aa0630)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1d75727428aa0630)]
    #[bench::space_run(args = (8usize), setup = setup_native_1d75727428aa0630)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1d75727428aa0630)]
    #[bench::alternating(args = (10usize), setup = setup_native_1d75727428aa0630)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1d75727428aa0630)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1d75727428aa0630)]
    fn native_1d75727428aa0630(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1d75727428aa0630"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1d75727428aa0630(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1D75727428AA0630,
        GROUP_NAME,
        "count_rust_i_outlook_at_be_1d75727428aa0630"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1d75727428aa0630)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1d75727428aa0630)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1d75727428aa0630)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1d75727428aa0630)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1d75727428aa0630)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1d75727428aa0630)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1d75727428aa0630)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1d75727428aa0630)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1d75727428aa0630)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1d75727428aa0630)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1d75727428aa0630)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1d75727428aa0630)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1d75727428aa0630)]
    fn rust_1d75727428aa0630(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1d75727428aa0630"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1d75727428aa0630(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1D75727428AA0630,
        GROUP_NAME,
        "count_rust_i_outlook_at_be_1d75727428aa0630"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1d75727428aa0630)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1d75727428aa0630)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1d75727428aa0630)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1d75727428aa0630)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1d75727428aa0630)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1d75727428aa0630)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1d75727428aa0630)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1d75727428aa0630)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1d75727428aa0630)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1d75727428aa0630)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1d75727428aa0630)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1d75727428aa0630)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1d75727428aa0630)]
    fn reference_1d75727428aa0630(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1d75727428aa0630"
        );
        std::hint::black_box(result)
    }
    fn setup_native_403ac90b9cf73aa9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_403AC90B9CF73AA9,
        GROUP_NAME,
        "count_python_i_live_co_co_403ac90b9cf73aa9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_403ac90b9cf73aa9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_403ac90b9cf73aa9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_403ac90b9cf73aa9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_403ac90b9cf73aa9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_403ac90b9cf73aa9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_403ac90b9cf73aa9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_403ac90b9cf73aa9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_403ac90b9cf73aa9)]
    #[bench::space_run(args = (8usize), setup = setup_native_403ac90b9cf73aa9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_403ac90b9cf73aa9)]
    #[bench::alternating(args = (10usize), setup = setup_native_403ac90b9cf73aa9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_403ac90b9cf73aa9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_403ac90b9cf73aa9)]
    fn native_403ac90b9cf73aa9(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_403ac90b9cf73aa9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_403ac90b9cf73aa9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_403AC90B9CF73AA9,
        GROUP_NAME,
        "count_rust_i_live_co_co_403ac90b9cf73aa9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_403ac90b9cf73aa9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_403ac90b9cf73aa9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_403ac90b9cf73aa9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_403ac90b9cf73aa9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_403ac90b9cf73aa9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_403ac90b9cf73aa9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_403ac90b9cf73aa9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_403ac90b9cf73aa9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_403ac90b9cf73aa9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_403ac90b9cf73aa9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_403ac90b9cf73aa9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_403ac90b9cf73aa9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_403ac90b9cf73aa9)]
    fn rust_403ac90b9cf73aa9(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_403ac90b9cf73aa9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_403ac90b9cf73aa9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_403AC90B9CF73AA9,
        GROUP_NAME,
        "count_rust_i_live_co_co_403ac90b9cf73aa9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_403ac90b9cf73aa9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_403ac90b9cf73aa9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_403ac90b9cf73aa9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_403ac90b9cf73aa9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_403ac90b9cf73aa9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_403ac90b9cf73aa9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_403ac90b9cf73aa9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_403ac90b9cf73aa9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_403ac90b9cf73aa9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_403ac90b9cf73aa9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_403ac90b9cf73aa9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_403ac90b9cf73aa9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_403ac90b9cf73aa9)]
    fn reference_403ac90b9cf73aa9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_403ac90b9cf73aa9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b196b2878fe1953f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B196B2878FE1953F,
        GROUP_NAME,
        "count_python_testcase_s_cagent_s_b196b2878fe1953f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b196b2878fe1953f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b196b2878fe1953f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b196b2878fe1953f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b196b2878fe1953f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b196b2878fe1953f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b196b2878fe1953f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b196b2878fe1953f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b196b2878fe1953f)]
    #[bench::space_run(args = (8usize), setup = setup_native_b196b2878fe1953f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b196b2878fe1953f)]
    #[bench::alternating(args = (10usize), setup = setup_native_b196b2878fe1953f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b196b2878fe1953f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b196b2878fe1953f)]
    fn native_b196b2878fe1953f(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b196b2878fe1953f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b196b2878fe1953f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B196B2878FE1953F,
        GROUP_NAME,
        "count_rust_testcase_s_cagent_s_b196b2878fe1953f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b196b2878fe1953f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b196b2878fe1953f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b196b2878fe1953f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b196b2878fe1953f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b196b2878fe1953f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b196b2878fe1953f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b196b2878fe1953f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b196b2878fe1953f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b196b2878fe1953f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b196b2878fe1953f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b196b2878fe1953f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b196b2878fe1953f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b196b2878fe1953f)]
    fn rust_b196b2878fe1953f(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b196b2878fe1953f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b196b2878fe1953f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B196B2878FE1953F,
        GROUP_NAME,
        "count_rust_testcase_s_cagent_s_b196b2878fe1953f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b196b2878fe1953f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b196b2878fe1953f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b196b2878fe1953f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b196b2878fe1953f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b196b2878fe1953f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b196b2878fe1953f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b196b2878fe1953f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b196b2878fe1953f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b196b2878fe1953f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b196b2878fe1953f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b196b2878fe1953f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b196b2878fe1953f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b196b2878fe1953f)]
    fn reference_b196b2878fe1953f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b196b2878fe1953f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e2862baf2364d0ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E2862BAF2364D0BA,
        GROUP_NAME,
        "count_python_you_s_are_s_e2862baf2364d0ba"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e2862baf2364d0ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e2862baf2364d0ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e2862baf2364d0ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e2862baf2364d0ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e2862baf2364d0ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e2862baf2364d0ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e2862baf2364d0ba)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e2862baf2364d0ba)]
    #[bench::space_run(args = (8usize), setup = setup_native_e2862baf2364d0ba)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e2862baf2364d0ba)]
    #[bench::alternating(args = (10usize), setup = setup_native_e2862baf2364d0ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e2862baf2364d0ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e2862baf2364d0ba)]
    fn native_e2862baf2364d0ba(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e2862baf2364d0ba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e2862baf2364d0ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E2862BAF2364D0BA,
        GROUP_NAME,
        "count_rust_you_s_are_s_e2862baf2364d0ba"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e2862baf2364d0ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e2862baf2364d0ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e2862baf2364d0ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e2862baf2364d0ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e2862baf2364d0ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e2862baf2364d0ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e2862baf2364d0ba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e2862baf2364d0ba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e2862baf2364d0ba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e2862baf2364d0ba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e2862baf2364d0ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e2862baf2364d0ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e2862baf2364d0ba)]
    fn rust_e2862baf2364d0ba(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e2862baf2364d0ba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e2862baf2364d0ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E2862BAF2364D0BA,
        GROUP_NAME,
        "count_rust_you_s_are_s_e2862baf2364d0ba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e2862baf2364d0ba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e2862baf2364d0ba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e2862baf2364d0ba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e2862baf2364d0ba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e2862baf2364d0ba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e2862baf2364d0ba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e2862baf2364d0ba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e2862baf2364d0ba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e2862baf2364d0ba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e2862baf2364d0ba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e2862baf2364d0ba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e2862baf2364d0ba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e2862baf2364d0ba)]
    fn reference_e2862baf2364d0ba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e2862baf2364d0ba"
        );
        std::hint::black_box(result)
    }
    fn setup_native_be8d92b85f95f3e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BE8D92B85F95F3E7,
        GROUP_NAME,
        "count_python_constraint_s_w_s_be8d92b85f95f3e7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_be8d92b85f95f3e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_be8d92b85f95f3e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_be8d92b85f95f3e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_be8d92b85f95f3e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_be8d92b85f95f3e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_be8d92b85f95f3e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_be8d92b85f95f3e7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_be8d92b85f95f3e7)]
    #[bench::space_run(args = (8usize), setup = setup_native_be8d92b85f95f3e7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_be8d92b85f95f3e7)]
    #[bench::alternating(args = (10usize), setup = setup_native_be8d92b85f95f3e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_be8d92b85f95f3e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_be8d92b85f95f3e7)]
    fn native_be8d92b85f95f3e7(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_be8d92b85f95f3e7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_be8d92b85f95f3e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BE8D92B85F95F3E7,
        GROUP_NAME,
        "count_rust_constraint_s_w_s_be8d92b85f95f3e7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_be8d92b85f95f3e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_be8d92b85f95f3e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_be8d92b85f95f3e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_be8d92b85f95f3e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_be8d92b85f95f3e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_be8d92b85f95f3e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_be8d92b85f95f3e7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_be8d92b85f95f3e7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_be8d92b85f95f3e7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_be8d92b85f95f3e7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_be8d92b85f95f3e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_be8d92b85f95f3e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_be8d92b85f95f3e7)]
    fn rust_be8d92b85f95f3e7(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_be8d92b85f95f3e7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be8d92b85f95f3e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE8D92B85F95F3E7,
        GROUP_NAME,
        "count_rust_constraint_s_w_s_be8d92b85f95f3e7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be8d92b85f95f3e7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be8d92b85f95f3e7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be8d92b85f95f3e7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be8d92b85f95f3e7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be8d92b85f95f3e7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be8d92b85f95f3e7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be8d92b85f95f3e7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be8d92b85f95f3e7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be8d92b85f95f3e7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be8d92b85f95f3e7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be8d92b85f95f3e7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be8d92b85f95f3e7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be8d92b85f95f3e7)]
    fn reference_be8d92b85f95f3e7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be8d92b85f95f3e7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_78ef92b5ab25ba3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_78EF92B5AB25BA3E,
        GROUP_NAME,
        "count_python_meta_property_name_content_78ef92b5ab25ba3e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_78ef92b5ab25ba3e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_78ef92b5ab25ba3e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_78ef92b5ab25ba3e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_78ef92b5ab25ba3e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_78ef92b5ab25ba3e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_78ef92b5ab25ba3e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_78ef92b5ab25ba3e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_78ef92b5ab25ba3e)]
    #[bench::space_run(args = (8usize), setup = setup_native_78ef92b5ab25ba3e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_78ef92b5ab25ba3e)]
    #[bench::alternating(args = (10usize), setup = setup_native_78ef92b5ab25ba3e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_78ef92b5ab25ba3e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_78ef92b5ab25ba3e)]
    fn native_78ef92b5ab25ba3e(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_78ef92b5ab25ba3e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_78ef92b5ab25ba3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_78EF92B5AB25BA3E,
        GROUP_NAME,
        "count_rust_meta_property_name_content_78ef92b5ab25ba3e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_78ef92b5ab25ba3e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_78ef92b5ab25ba3e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_78ef92b5ab25ba3e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_78ef92b5ab25ba3e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_78ef92b5ab25ba3e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_78ef92b5ab25ba3e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_78ef92b5ab25ba3e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_78ef92b5ab25ba3e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_78ef92b5ab25ba3e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_78ef92b5ab25ba3e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_78ef92b5ab25ba3e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_78ef92b5ab25ba3e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_78ef92b5ab25ba3e)]
    fn rust_78ef92b5ab25ba3e(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_78ef92b5ab25ba3e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_78ef92b5ab25ba3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_78EF92B5AB25BA3E,
        GROUP_NAME,
        "count_rust_meta_property_name_content_78ef92b5ab25ba3e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_78ef92b5ab25ba3e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_78ef92b5ab25ba3e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_78ef92b5ab25ba3e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_78ef92b5ab25ba3e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_78ef92b5ab25ba3e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_78ef92b5ab25ba3e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_78ef92b5ab25ba3e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_78ef92b5ab25ba3e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_78ef92b5ab25ba3e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_78ef92b5ab25ba3e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_78ef92b5ab25ba3e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_78ef92b5ab25ba3e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_78ef92b5ab25ba3e)]
    fn reference_78ef92b5ab25ba3e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_78ef92b5ab25ba3e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_782c0770dc68d699(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_782C0770DC68D699,
        GROUP_NAME,
        "count_python_mnt_expand_a_fa_782c0770dc68d699"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_782c0770dc68d699)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_782c0770dc68d699)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_782c0770dc68d699)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_782c0770dc68d699)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_782c0770dc68d699)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_782c0770dc68d699)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_782c0770dc68d699)]
    #[bench::zero_run(args = (7usize), setup = setup_native_782c0770dc68d699)]
    #[bench::space_run(args = (8usize), setup = setup_native_782c0770dc68d699)]
    #[bench::newline_run(args = (9usize), setup = setup_native_782c0770dc68d699)]
    #[bench::alternating(args = (10usize), setup = setup_native_782c0770dc68d699)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_782c0770dc68d699)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_782c0770dc68d699)]
    fn native_782c0770dc68d699(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_782c0770dc68d699"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_782c0770dc68d699(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_782C0770DC68D699,
        GROUP_NAME,
        "count_rust_mnt_expand_a_fa_782c0770dc68d699"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_782c0770dc68d699)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_782c0770dc68d699)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_782c0770dc68d699)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_782c0770dc68d699)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_782c0770dc68d699)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_782c0770dc68d699)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_782c0770dc68d699)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_782c0770dc68d699)]
    #[bench::space_run(args = (8usize), setup = setup_rust_782c0770dc68d699)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_782c0770dc68d699)]
    #[bench::alternating(args = (10usize), setup = setup_rust_782c0770dc68d699)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_782c0770dc68d699)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_782c0770dc68d699)]
    fn rust_782c0770dc68d699(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_782c0770dc68d699"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_782c0770dc68d699(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_782C0770DC68D699,
        GROUP_NAME,
        "count_rust_mnt_expand_a_fa_782c0770dc68d699"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_782c0770dc68d699)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_782c0770dc68d699)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_782c0770dc68d699)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_782c0770dc68d699)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_782c0770dc68d699)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_782c0770dc68d699)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_782c0770dc68d699)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_782c0770dc68d699)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_782c0770dc68d699)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_782c0770dc68d699)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_782c0770dc68d699)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_782c0770dc68d699)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_782c0770dc68d699)]
    fn reference_782c0770dc68d699(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_782c0770dc68d699"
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
                criterion::BenchmarkId::new(NATIVE_29365E480108902E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_29365e480108902e(regime);
                    bencher.iter(|| native_29365e480108902e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_29365E480108902E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_29365e480108902e(regime);
                    bencher.iter(|| rust_29365e480108902e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_29365E480108902E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_29365e480108902e(regime);
                    bencher.iter(|| reference_29365e480108902e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DA1D30A2F9E7768A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_da1d30a2f9e7768a(regime);
                    bencher.iter(|| native_da1d30a2f9e7768a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DA1D30A2F9E7768A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_da1d30a2f9e7768a(regime);
                    bencher.iter(|| rust_da1d30a2f9e7768a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DA1D30A2F9E7768A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_da1d30a2f9e7768a(regime);
                    bencher.iter(|| reference_da1d30a2f9e7768a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_947850334C3C492F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_947850334c3c492f(regime);
                    bencher.iter(|| native_947850334c3c492f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_947850334C3C492F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_947850334c3c492f(regime);
                    bencher.iter(|| rust_947850334c3c492f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_947850334C3C492F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_947850334c3c492f(regime);
                    bencher.iter(|| reference_947850334c3c492f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_28F4FD7C2F6FA740.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_28f4fd7c2f6fa740(regime);
                    bencher.iter(|| native_28f4fd7c2f6fa740(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_28F4FD7C2F6FA740.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_28f4fd7c2f6fa740(regime);
                    bencher.iter(|| rust_28f4fd7c2f6fa740(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_28F4FD7C2F6FA740.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_28f4fd7c2f6fa740(regime);
                    bencher.iter(|| reference_28f4fd7c2f6fa740(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AD04EC9BF26BAA1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ad04ec9bf26baa1f(regime);
                    bencher.iter(|| native_ad04ec9bf26baa1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AD04EC9BF26BAA1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ad04ec9bf26baa1f(regime);
                    bencher.iter(|| rust_ad04ec9bf26baa1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD04EC9BF26BAA1F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad04ec9bf26baa1f(regime);
                    bencher.iter(|| reference_ad04ec9bf26baa1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5CC5264D51E828DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5cc5264d51e828de(regime);
                    bencher.iter(|| native_5cc5264d51e828de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5CC5264D51E828DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5cc5264d51e828de(regime);
                    bencher.iter(|| rust_5cc5264d51e828de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5CC5264D51E828DE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5cc5264d51e828de(regime);
                    bencher.iter(|| reference_5cc5264d51e828de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8E3006680A342A2C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8e3006680a342a2c(regime);
                    bencher.iter(|| rust_8e3006680a342a2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8E3006680A342A2C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8e3006680a342a2c(regime);
                    bencher.iter(|| reference_8e3006680a342a2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9572DD0D9AE9C2DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9572dd0d9ae9c2db(regime);
                    bencher.iter(|| rust_9572dd0d9ae9c2db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9572DD0D9AE9C2DB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9572dd0d9ae9c2db(regime);
                    bencher.iter(|| reference_9572dd0d9ae9c2db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_42E55D410CE5EF3A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_42e55d410ce5ef3a(regime);
                    bencher.iter(|| rust_42e55d410ce5ef3a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_42E55D410CE5EF3A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_42e55d410ce5ef3a(regime);
                    bencher.iter(|| reference_42e55d410ce5ef3a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B769FF68D1E14252.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b769ff68d1e14252(regime);
                    bencher.iter(|| native_b769ff68d1e14252(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B769FF68D1E14252.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b769ff68d1e14252(regime);
                    bencher.iter(|| rust_b769ff68d1e14252(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B769FF68D1E14252.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b769ff68d1e14252(regime);
                    bencher.iter(|| reference_b769ff68d1e14252(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CC8CB996E6ADE297.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cc8cb996e6ade297(regime);
                    bencher.iter(|| native_cc8cb996e6ade297(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC8CB996E6ADE297.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc8cb996e6ade297(regime);
                    bencher.iter(|| rust_cc8cb996e6ade297(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC8CB996E6ADE297.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc8cb996e6ade297(regime);
                    bencher.iter(|| reference_cc8cb996e6ade297(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8D53A2C571CE5B6D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8d53a2c571ce5b6d(regime);
                    bencher.iter(|| native_8d53a2c571ce5b6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8D53A2C571CE5B6D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8d53a2c571ce5b6d(regime);
                    bencher.iter(|| rust_8d53a2c571ce5b6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8D53A2C571CE5B6D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8d53a2c571ce5b6d(regime);
                    bencher.iter(|| reference_8d53a2c571ce5b6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5E4A39B82B80660B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5e4a39b82b80660b(regime);
                    bencher.iter(|| native_5e4a39b82b80660b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5E4A39B82B80660B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5e4a39b82b80660b(regime);
                    bencher.iter(|| rust_5e4a39b82b80660b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5E4A39B82B80660B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5e4a39b82b80660b(regime);
                    bencher.iter(|| reference_5e4a39b82b80660b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_397A812852C45839.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_397a812852c45839(regime);
                    bencher.iter(|| native_397a812852c45839(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_397A812852C45839.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_397a812852c45839(regime);
                    bencher.iter(|| rust_397a812852c45839(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_397A812852C45839.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_397a812852c45839(regime);
                    bencher.iter(|| reference_397a812852c45839(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CE43586C7A2633A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ce43586c7a2633a8(regime);
                    bencher.iter(|| native_ce43586c7a2633a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CE43586C7A2633A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ce43586c7a2633a8(regime);
                    bencher.iter(|| rust_ce43586c7a2633a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CE43586C7A2633A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ce43586c7a2633a8(regime);
                    bencher.iter(|| reference_ce43586c7a2633a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0BEC7842AE78F5A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0bec7842ae78f5a5(regime);
                    bencher.iter(|| native_0bec7842ae78f5a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0BEC7842AE78F5A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0bec7842ae78f5a5(regime);
                    bencher.iter(|| rust_0bec7842ae78f5a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0BEC7842AE78F5A5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0bec7842ae78f5a5(regime);
                    bencher.iter(|| reference_0bec7842ae78f5a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0A0A9709984728CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0a0a9709984728ca(regime);
                    bencher.iter(|| native_0a0a9709984728ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0A0A9709984728CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0a0a9709984728ca(regime);
                    bencher.iter(|| rust_0a0a9709984728ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0A0A9709984728CA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0a0a9709984728ca(regime);
                    bencher.iter(|| reference_0a0a9709984728ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0D34FAA449856810.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0d34faa449856810(regime);
                    bencher.iter(|| rust_0d34faa449856810(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0D34FAA449856810.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0d34faa449856810(regime);
                    bencher.iter(|| reference_0d34faa449856810(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DEA7EE1291E44631.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dea7ee1291e44631(regime);
                    bencher.iter(|| native_dea7ee1291e44631(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DEA7EE1291E44631.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dea7ee1291e44631(regime);
                    bencher.iter(|| rust_dea7ee1291e44631(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DEA7EE1291E44631.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dea7ee1291e44631(regime);
                    bencher.iter(|| reference_dea7ee1291e44631(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BD29DFE29A09C479.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bd29dfe29a09c479(regime);
                    bencher.iter(|| native_bd29dfe29a09c479(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BD29DFE29A09C479.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bd29dfe29a09c479(regime);
                    bencher.iter(|| rust_bd29dfe29a09c479(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD29DFE29A09C479.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd29dfe29a09c479(regime);
                    bencher.iter(|| reference_bd29dfe29a09c479(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4BCFFACE674B002C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4bcfface674b002c(regime);
                    bencher.iter(|| native_4bcfface674b002c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4BCFFACE674B002C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4bcfface674b002c(regime);
                    bencher.iter(|| rust_4bcfface674b002c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4BCFFACE674B002C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4bcfface674b002c(regime);
                    bencher.iter(|| reference_4bcfface674b002c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3748B5F2C41ABB0E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3748b5f2c41abb0e(regime);
                    bencher.iter(|| rust_3748b5f2c41abb0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3748B5F2C41ABB0E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3748b5f2c41abb0e(regime);
                    bencher.iter(|| reference_3748b5f2c41abb0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C88C3A0F49D57D0B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c88c3a0f49d57d0b(regime);
                    bencher.iter(|| rust_c88c3a0f49d57d0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C88C3A0F49D57D0B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c88c3a0f49d57d0b(regime);
                    bencher.iter(|| reference_c88c3a0f49d57d0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_41F1EB66AB9DDC32.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_41f1eb66ab9ddc32(regime);
                    bencher.iter(|| native_41f1eb66ab9ddc32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_41F1EB66AB9DDC32.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_41f1eb66ab9ddc32(regime);
                    bencher.iter(|| rust_41f1eb66ab9ddc32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_41F1EB66AB9DDC32.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_41f1eb66ab9ddc32(regime);
                    bencher.iter(|| reference_41f1eb66ab9ddc32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D28ED6E94F808174.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d28ed6e94f808174(regime);
                    bencher.iter(|| native_d28ed6e94f808174(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D28ED6E94F808174.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d28ed6e94f808174(regime);
                    bencher.iter(|| rust_d28ed6e94f808174(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D28ED6E94F808174.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d28ed6e94f808174(regime);
                    bencher.iter(|| reference_d28ed6e94f808174(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1D75727428AA0630.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1d75727428aa0630(regime);
                    bencher.iter(|| native_1d75727428aa0630(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1D75727428AA0630.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1d75727428aa0630(regime);
                    bencher.iter(|| rust_1d75727428aa0630(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1D75727428AA0630.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1d75727428aa0630(regime);
                    bencher.iter(|| reference_1d75727428aa0630(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_403AC90B9CF73AA9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_403ac90b9cf73aa9(regime);
                    bencher.iter(|| native_403ac90b9cf73aa9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_403AC90B9CF73AA9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_403ac90b9cf73aa9(regime);
                    bencher.iter(|| rust_403ac90b9cf73aa9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_403AC90B9CF73AA9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_403ac90b9cf73aa9(regime);
                    bencher.iter(|| reference_403ac90b9cf73aa9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B196B2878FE1953F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b196b2878fe1953f(regime);
                    bencher.iter(|| native_b196b2878fe1953f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B196B2878FE1953F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b196b2878fe1953f(regime);
                    bencher.iter(|| rust_b196b2878fe1953f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B196B2878FE1953F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b196b2878fe1953f(regime);
                    bencher.iter(|| reference_b196b2878fe1953f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E2862BAF2364D0BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e2862baf2364d0ba(regime);
                    bencher.iter(|| native_e2862baf2364d0ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E2862BAF2364D0BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e2862baf2364d0ba(regime);
                    bencher.iter(|| rust_e2862baf2364d0ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E2862BAF2364D0BA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e2862baf2364d0ba(regime);
                    bencher.iter(|| reference_e2862baf2364d0ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BE8D92B85F95F3E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_be8d92b85f95f3e7(regime);
                    bencher.iter(|| native_be8d92b85f95f3e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BE8D92B85F95F3E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_be8d92b85f95f3e7(regime);
                    bencher.iter(|| rust_be8d92b85f95f3e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE8D92B85F95F3E7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be8d92b85f95f3e7(regime);
                    bencher.iter(|| reference_be8d92b85f95f3e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_78EF92B5AB25BA3E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_78ef92b5ab25ba3e(regime);
                    bencher.iter(|| native_78ef92b5ab25ba3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_78EF92B5AB25BA3E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_78ef92b5ab25ba3e(regime);
                    bencher.iter(|| rust_78ef92b5ab25ba3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_78EF92B5AB25BA3E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_78ef92b5ab25ba3e(regime);
                    bencher.iter(|| reference_78ef92b5ab25ba3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_782C0770DC68D699.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_782c0770dc68d699(regime);
                    bencher.iter(|| native_782c0770dc68d699(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_782C0770DC68D699.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_782c0770dc68d699(regime);
                    bencher.iter(|| rust_782c0770dc68d699(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_782C0770DC68D699.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_782c0770dc68d699(regime);
                    bencher.iter(|| reference_782c0770dc68d699(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_29365E480108902E , RUST_29365E480108902E , REFERENCE_29365E480108902E , NATIVE_DA1D30A2F9E7768A , RUST_DA1D30A2F9E7768A , REFERENCE_DA1D30A2F9E7768A , NATIVE_947850334C3C492F , RUST_947850334C3C492F , REFERENCE_947850334C3C492F , NATIVE_28F4FD7C2F6FA740 , RUST_28F4FD7C2F6FA740 , REFERENCE_28F4FD7C2F6FA740 , NATIVE_AD04EC9BF26BAA1F , RUST_AD04EC9BF26BAA1F , REFERENCE_AD04EC9BF26BAA1F , NATIVE_5CC5264D51E828DE , RUST_5CC5264D51E828DE , REFERENCE_5CC5264D51E828DE , RUST_8E3006680A342A2C , REFERENCE_8E3006680A342A2C , RUST_9572DD0D9AE9C2DB , REFERENCE_9572DD0D9AE9C2DB , RUST_42E55D410CE5EF3A , REFERENCE_42E55D410CE5EF3A , NATIVE_B769FF68D1E14252 , RUST_B769FF68D1E14252 , REFERENCE_B769FF68D1E14252 , NATIVE_CC8CB996E6ADE297 , RUST_CC8CB996E6ADE297 , REFERENCE_CC8CB996E6ADE297 , NATIVE_8D53A2C571CE5B6D , RUST_8D53A2C571CE5B6D , REFERENCE_8D53A2C571CE5B6D , NATIVE_5E4A39B82B80660B , RUST_5E4A39B82B80660B , REFERENCE_5E4A39B82B80660B , NATIVE_397A812852C45839 , RUST_397A812852C45839 , REFERENCE_397A812852C45839 , NATIVE_CE43586C7A2633A8 , RUST_CE43586C7A2633A8 , REFERENCE_CE43586C7A2633A8 , NATIVE_0BEC7842AE78F5A5 , RUST_0BEC7842AE78F5A5 , REFERENCE_0BEC7842AE78F5A5 , NATIVE_0A0A9709984728CA , RUST_0A0A9709984728CA , REFERENCE_0A0A9709984728CA , RUST_0D34FAA449856810 , REFERENCE_0D34FAA449856810 , NATIVE_DEA7EE1291E44631 , RUST_DEA7EE1291E44631 , REFERENCE_DEA7EE1291E44631 , NATIVE_BD29DFE29A09C479 , RUST_BD29DFE29A09C479 , REFERENCE_BD29DFE29A09C479 , NATIVE_4BCFFACE674B002C , RUST_4BCFFACE674B002C , REFERENCE_4BCFFACE674B002C , RUST_3748B5F2C41ABB0E , REFERENCE_3748B5F2C41ABB0E , RUST_C88C3A0F49D57D0B , REFERENCE_C88C3A0F49D57D0B , NATIVE_41F1EB66AB9DDC32 , RUST_41F1EB66AB9DDC32 , REFERENCE_41F1EB66AB9DDC32 , NATIVE_D28ED6E94F808174 , RUST_D28ED6E94F808174 , REFERENCE_D28ED6E94F808174 , NATIVE_1D75727428AA0630 , RUST_1D75727428AA0630 , REFERENCE_1D75727428AA0630 , NATIVE_403AC90B9CF73AA9 , RUST_403AC90B9CF73AA9 , REFERENCE_403AC90B9CF73AA9 , NATIVE_B196B2878FE1953F , RUST_B196B2878FE1953F , REFERENCE_B196B2878FE1953F , NATIVE_E2862BAF2364D0BA , RUST_E2862BAF2364D0BA , REFERENCE_E2862BAF2364D0BA , NATIVE_BE8D92B85F95F3E7 , RUST_BE8D92B85F95F3E7 , REFERENCE_BE8D92B85F95F3E7 , NATIVE_78EF92B5AB25BA3E , RUST_78EF92B5AB25BA3E , REFERENCE_78EF92B5AB25BA3E , NATIVE_782C0770DC68D699 , RUST_782C0770DC68D699 , REFERENCE_782C0770DC68D699] , } , } ,);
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
