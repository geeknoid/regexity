//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_repeat_unicode_006";
regexity::regex!(Native0, "CUDA Version (\\d+)\\.(\\d+)", dialect = Python);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "CUDA Version (\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "Version (\\d+)\\.(\\d+)", dialect = Python);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "Version (\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "fact: (.+) is (.+)", dialect = Python);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "fact: (.+) is (.+)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "plugins/(?P<plugin_type>\\w+)/(?P<plugin_name>\\w+)",
    dialect = Python
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "plugins/(?P<plugin_type>\\w+)/(?P<plugin_name>\\w+)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "https://osf\\.io/([^/]+)/wiki/([^\\s)\\\"]+)",
    dialect = Python
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "https://osf\\.io/([^/]+)/wiki/([^\\s)\\\"]+)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "  (\\w+) (\\w+) (\\S+)\\s+(\\S+)\\s+\\((\\S+)\\)",
    dialect = Python
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "  (\\w+) (\\w+) (\\S+)\\s+(\\S+)\\s+\\((\\S+)\\)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "/ansible_collections/(?P<ns>\\w+)/(?P<coll>\\w+)/plugins/(?P<plugin_type>\\w+)/(?P<plugin_name>\\w+)",
    dialect = Python
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "/ansible_collections/(?P<ns>\\w+)/(?P<coll>\\w+)/plugins/(?P<plugin_type>\\w+)/(?P<plugin_name>\\w+)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "darwin-(\\d+)\\.(\\d+)\\.(\\d+)-(.*)",
    dialect = Python
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "darwin-(\\d+)\\.(\\d+)\\.(\\d+)-(.*)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "PatternMonitor:: Read pattern (\\d+) with pattern size (\\d+) \\( (\\d+) on rank \\)",
    dialect = Python
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "PatternMonitor:: Read pattern (\\d+) with pattern size (\\d+) \\( (\\d+) on rank \\)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "macosx-(\\d+)\\.(\\d+)-(.*)", dialect = Python);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "macosx-(\\d+)\\.(\\d+)-(.*)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\[([^\\]]+)\\]\\(([^)]+)\\)", dialect = Python);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\[([^\\]]+)\\]\\(([^)]+)\\)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "<a href=\"([^\"#]+)\">([^<]+)</a>\\n\\s+\\(<a (?:title=\"MD5 hash\"\\n\\s+)href=\"[^?]+\\?:action=show_md5&amp;digest=([0-9a-f]{32})\">md5</a>\\)",
    dialect = Python
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "<a href=\"([^\"#]+)\">([^<]+)</a>\\n\\s+\\(<a (?:title=\"MD5 hash\"\\n\\s+)href=\"[^?]+\\?:action=show_md5&amp;digest=([0-9a-f]{32})\">md5</a>\\)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "docs/([^/]+)/docs/(.*)", dialect = Python);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "docs/([^/]+)/docs/(.*)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\"skill\":\"([^\"]+)\"", dialect = Python);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\"skill\":\"([^\"]+)\"", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\{(\\w+)\\}", dialect = Python);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\{(\\w+)\\}", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\((\\w+)\\)", dialect = Python);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\((\\w+)\\)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "\\]\\(/([^)\\s]+)\\)", dialect = Python);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\]\\(/([^)\\s]+)\\)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "href=\"/raw/(\\w+)\"", dialect = Python);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "href=\"/raw/(\\w+)\"", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "url=\"([^\"]+)\"", dialect = Python);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "url=\"([^\"]+)\"", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "model\\.layers\\.(?P<bid>\\d+)\\.mlp\\.experts\\.gate_up_proj",
    dialect = Python
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "model\\.layers\\.(?P<bid>\\d+)\\.mlp\\.experts\\.gate_up_proj",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "WildDot\\('(\\w+)'\\)", dialect = Python);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "WildDot\\('(\\w+)'\\)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "userContext([^\\.]+)\\.label", dialect = Python);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "userContext([^\\.]+)\\.label", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "/v(\\d+)\\.json", dialect = Python);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "/v(\\d+)\\.json", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "-(\\d+)\\.m4s\\?", dialect = Python);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "-(\\d+)\\.m4s\\?", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\$\\{(\\w+)\\}", dialect = Python);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\$\\{(\\w+)\\}", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "<c=r>([^<]+)</c>", dialect = Python);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "<c=r>([^<]+)</c>", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "checkpoint(\\d+)\\.pt", dialect = Python);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "checkpoint(\\d+)\\.pt", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "AWS (?P<access_key>\\w+):", dialect = Python);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "AWS (?P<access_key>\\w+):", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "<([^>]+)>", dialect = Python);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "<([^>]+)>", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "C\\(([^)]+)\\)", dialect = Python);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "C\\(([^)]+)\\)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "committed-rev=\"(\\d+)\"", dialect = Python);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "committed-rev=\"(\\d+)\"", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "&([^;]+);", dialect = Python);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "&([^;]+);", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 4752usize,
        id: "54af15ad6da81574",
        pattern: "CUDA Version (\\d+)\\.(\\d+)",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/integrations/deepgemm.py#L122",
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
        index: 5231usize,
        id: "8d63f4f1c12afddf",
        pattern: "Version (\\d+)\\.(\\d+)",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/packaging/_musllinux.py#L30",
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
        index: 13265usize,
        id: "b09022891f8f4f39",
        pattern: "fact: (.+) is (.+)",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/puzzle/provider.py#L892",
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
        index: 13646usize,
        id: "b8685deadd2fb338",
        pattern: "plugins/(?P<plugin_type>\\w+)/(?P<plugin_name>\\w+)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/_internal/_deprecator.py#L60",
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
        index: 14954usize,
        id: "c869e61c49d3f8f0",
        pattern: "https://osf\\.io/([^/]+)/wiki/([^\\s)\\\"]+)",
        engine: "Python re",
        url: "https://github.com/SigProfilerSuite/SigProfilerMatrixGenerator/blob/c790cd11f3e3b652552111048d3202008bf0afc1/mkdocs_hooks.py#L13",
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
        index: 15010usize,
        id: "6932a878a7ca8221",
        pattern: "  (\\w+) (\\w+) (\\S+)\\s+(\\S+)\\s+\\((\\S+)\\)",
        engine: "Python re",
        url: "https://github.com/crowded-street/3s-decomp/blob/be9b9bc69dc19822a8eca9ce3e72ba560d5a3835/tools/analyze_xmap.py#L39",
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
        index: 3615usize,
        id: "34c4baf393cde887",
        pattern: "/ansible_collections/(?P<ns>\\w+)/(?P<coll>\\w+)/plugins/(?P<plugin_type>\\w+)/(?P<plugin_name>\\w+)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/_internal/_deprecator.py#L94",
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
        index: 13177usize,
        id: "321aa3ef2907fa39",
        pattern: "darwin-(\\d+)\\.(\\d+)\\.(\\d+)-(.*)",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/pkg_resources/__init__.py#L477",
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
        index: 15361usize,
        id: "e07d99aac13b18c2",
        pattern: "PatternMonitor:: Read pattern (\\d+) with pattern size (\\d+) \\( (\\d+) on rank \\)",
        engine: "Python re",
        url: "https://github.com/kaancngz/CA3_Attractor_Model_v1.0/blob/9865afd811bb7f75a6b9862f7d17f9686d425b41/analysis/verify_zenke_fig3.py#L101",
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
        index: 13534usize,
        id: "6402a3112b9cadad",
        pattern: "macosx-(\\d+)\\.(\\d+)-(.*)",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/pkg_resources/__init__.py#L476",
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
        index: 15520usize,
        id: "bedd1205bc269af6",
        pattern: "\\[([^\\]]+)\\]\\(([^)]+)\\)",
        engine: "Python re",
        url: "https://github.com/AlexBramall/claude-code-skills/blob/e8affef3cb029267859e24c4538a78adc6f45caa/business-operations/skills/knowledge-ops/scripts/kb_ingester.py#L34",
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
        index: 15538usize,
        id: "921ce7a436c3fd30",
        pattern: "<a href=\"([^\"#]+)\">([^<]+)</a>\\n\\s+\\(<a (?:title=\"MD5 hash\"\\n\\s+)href=\"[^?]+\\?:action=show_md5&amp;digest=([0-9a-f]{32})\">md5</a>\\)",
        engine: "Python re",
        url: "https://github.com/qaisamro/Project2TempMon/blob/b73948b7c6353477bc530dcb938709fa0716e125/.local/share/virtualenv/wheel/3.10/image/1/CopyPipInstall/setuptools-59.6.0-py3-none-any/setuptools/package_index.py#L35",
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
        index: 13219usize,
        id: "6889705b5fbb3f8c",
        pattern: "docs/([^/]+)/docs/(.*)",
        engine: "Python re",
        url: "https://github.com/fastapi/fastapi/blob/9a8a13f50f710c2f31845182a277a0b6dba8e146/scripts/deploy_docs_status.py#L83",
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
        index: 15447usize,
        id: "0092d0c9a53d2826",
        pattern: "\"skill\":\"([^\"]+)\"",
        engine: "Python re",
        url: "https://github.com/kuhyx/testsAndMisc/blob/d255288e06eb9df3b71eb05a13ab70350a34fecc/python_pkg/token_audit/unused.py#L23",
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
        index: 15281usize,
        id: "00d540eab2e1f6e2",
        pattern: "\\{(\\w+)\\}",
        engine: "Python re",
        url: "https://github.com/privacyidea/privacyidea/blob/339baaddbbea5fdb0cae96d0c1abbd04eaa85d40/privacyidea/lib/tokens/passkeytoken.py#L70",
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
        index: 6400usize,
        id: "02ed32a2caa59879",
        pattern: "\\((\\w+)\\)",
        engine: "Python re",
        url: "https://github.com/celery/celery/blob/8d2bccca0478cad48f31a75eaebc0ce389f65425/celery/loaders/base.py#L162",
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
        index: 15355usize,
        id: "182f42aa22611792",
        pattern: "\\]\\(/([^)\\s]+)\\)",
        engine: "Python re",
        url: "https://github.com/CSalcedoDataBI/dax-for-agents/blob/1df40774fb1814232af16338d54612ade4b09c59/skills/dax-reference/scripts/sync_query_docs.py#L654",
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
        index: 13361usize,
        id: "191aef4d5d80b94e",
        pattern: "href=\"/raw/(\\w+)\"",
        engine: "Python re",
        url: "https://github.com/pytest-dev/pytest/blob/6a30f9e5764d106ce5a37e5bb706e797d46e318f/src/_pytest/pastebin.py#L98",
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
        index: 13846usize,
        id: "23fed8b86b3f0837",
        pattern: "url=\"([^\"]+)\"",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_internal/vcs/subversion.py#L25",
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
        index: 13553usize,
        id: "5d14f369e37ad9dd",
        pattern: "model\\.layers\\.(?P<bid>\\d+)\\.mlp\\.experts\\.gate_up_proj",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/modeling_gguf_pytorch_utils.py#L120",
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
        index: 5240usize,
        id: "790bc660d15a93d0",
        pattern: "WildDot\\('(\\w+)'\\)",
        engine: "Python re",
        url: "https://github.com/sympy/sympy/blob/5746517ff8774ae6a1de9c4addd23be77161c7f8/sympy/utilities/matchpy_connector.py#L196",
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
        index: 13862usize,
        id: "7a5a223d015e72d5",
        pattern: "userContext([^\\.]+)\\.label",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/cookies.py#L158",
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
        index: 15325usize,
        id: "7df3894348586510",
        pattern: "/v(\\d+)\\.json",
        engine: "Python re",
        url: "https://github.com/Agenticstiger/forge-cli/blob/21af04556ad9a06dae2f7d44f92b7e90edc83929/fluid_build/cli/import_workflow/dbt.py#L61",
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
        index: 3303usize,
        id: "7fa11978c2eda5c5",
        pattern: "-(\\d+)\\.m4s\\?",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/bilibili.py#L51",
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
        index: 6315usize,
        id: "8794835cf8f771da",
        pattern: "\\$\\{(\\w+)\\}",
        engine: "Python re",
        url: "https://github.com/sympy/sympy/blob/5746517ff8774ae6a1de9c4addd23be77161c7f8/sympy/utilities/_compilation/runners.py#L173",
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
        index: 15470usize,
        id: "90fd0c37758f77f3",
        pattern: "<c=r>([^<]+)</c>",
        engine: "Python re",
        url: "https://github.com/iallemege/f22adf-zh-locale/blob/e0ed06fc5bff54e8f4767540c827b82441934c76/render_briefing_cards.py#L20",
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
        index: 15046usize,
        id: "9d7d6617b8b1fd7f",
        pattern: "checkpoint(\\d+)\\.pt",
        engine: "Python re",
        url: "https://github.com/tencent-ailab/ICML21_OAXE/blob/4184f10427ce28ca056a044960206b87fe7c9d2c/scripts/rm_pt.py#L17",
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
        index: 4597usize,
        id: "acdcfb53ec2a321e",
        pattern: "AWS (?P<access_key>\\w+):",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/botocore/monitoring.py#L339",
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
        index: 4253usize,
        id: "b2b77ca8f331183d",
        pattern: "<([^>]+)>",
        engine: "Python re",
        url: "https://github.com/pallets/werkzeug/blob/0005c79e09bae5f4cc2bd8ccd468d7dafe24a455/src/werkzeug/routing/rules.py#L67",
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
        index: 4753usize,
        id: "b321ac88242a3872",
        pattern: "C\\(([^)]+)\\)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/cli/galaxy.py#L938",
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
        index: 13157usize,
        id: "bd53e5bb4c59b298",
        pattern: "committed-rev=\"(\\d+)\"",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_internal/vcs/subversion.py#L26",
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
        index: 437usize,
        id: "be42296009732a57",
        pattern: "&([^;]+);",
        engine: "Python re",
        url: "https://github.com/pallets/werkzeug/blob/0005c79e09bae5f4cc2bd8ccd468d7dafe24a455/src/werkzeug/utils.py#L36",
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
    fn setup_native_54af15ad6da81574(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_54AF15AD6DA81574,
        GROUP_NAME,
        "count_python_cuda_version_d_d_54af15ad6da81574"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_54af15ad6da81574)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_54af15ad6da81574)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_54af15ad6da81574)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_54af15ad6da81574)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_54af15ad6da81574)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_54af15ad6da81574)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_54af15ad6da81574)]
    #[bench::zero_run(args = (7usize), setup = setup_native_54af15ad6da81574)]
    #[bench::space_run(args = (8usize), setup = setup_native_54af15ad6da81574)]
    #[bench::newline_run(args = (9usize), setup = setup_native_54af15ad6da81574)]
    #[bench::alternating(args = (10usize), setup = setup_native_54af15ad6da81574)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_54af15ad6da81574)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_54af15ad6da81574)]
    fn native_54af15ad6da81574(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_54af15ad6da81574"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_54af15ad6da81574(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_54AF15AD6DA81574,
        GROUP_NAME,
        "count_rust_cuda_version_d_d_54af15ad6da81574"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_54af15ad6da81574)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_54af15ad6da81574)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_54af15ad6da81574)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_54af15ad6da81574)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_54af15ad6da81574)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_54af15ad6da81574)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_54af15ad6da81574)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_54af15ad6da81574)]
    #[bench::space_run(args = (8usize), setup = setup_rust_54af15ad6da81574)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_54af15ad6da81574)]
    #[bench::alternating(args = (10usize), setup = setup_rust_54af15ad6da81574)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_54af15ad6da81574)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_54af15ad6da81574)]
    fn rust_54af15ad6da81574(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_54af15ad6da81574"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_54af15ad6da81574(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_54AF15AD6DA81574,
        GROUP_NAME,
        "count_rust_cuda_version_d_d_54af15ad6da81574"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_54af15ad6da81574)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_54af15ad6da81574)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_54af15ad6da81574)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_54af15ad6da81574)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_54af15ad6da81574)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_54af15ad6da81574)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_54af15ad6da81574)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_54af15ad6da81574)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_54af15ad6da81574)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_54af15ad6da81574)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_54af15ad6da81574)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_54af15ad6da81574)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_54af15ad6da81574)]
    fn reference_54af15ad6da81574(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_54af15ad6da81574"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8d63f4f1c12afddf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8D63F4F1C12AFDDF,
        GROUP_NAME,
        "count_python_version_d_d_8d63f4f1c12afddf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8d63f4f1c12afddf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8d63f4f1c12afddf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8d63f4f1c12afddf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8d63f4f1c12afddf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8d63f4f1c12afddf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8d63f4f1c12afddf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8d63f4f1c12afddf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8d63f4f1c12afddf)]
    #[bench::space_run(args = (8usize), setup = setup_native_8d63f4f1c12afddf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8d63f4f1c12afddf)]
    #[bench::alternating(args = (10usize), setup = setup_native_8d63f4f1c12afddf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8d63f4f1c12afddf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8d63f4f1c12afddf)]
    fn native_8d63f4f1c12afddf(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8d63f4f1c12afddf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8d63f4f1c12afddf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8D63F4F1C12AFDDF,
        GROUP_NAME,
        "count_rust_version_d_d_8d63f4f1c12afddf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8d63f4f1c12afddf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8d63f4f1c12afddf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8d63f4f1c12afddf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8d63f4f1c12afddf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8d63f4f1c12afddf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8d63f4f1c12afddf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8d63f4f1c12afddf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8d63f4f1c12afddf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8d63f4f1c12afddf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8d63f4f1c12afddf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8d63f4f1c12afddf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8d63f4f1c12afddf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8d63f4f1c12afddf)]
    fn rust_8d63f4f1c12afddf(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8d63f4f1c12afddf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8d63f4f1c12afddf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8D63F4F1C12AFDDF,
        GROUP_NAME,
        "count_rust_version_d_d_8d63f4f1c12afddf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8d63f4f1c12afddf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8d63f4f1c12afddf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8d63f4f1c12afddf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8d63f4f1c12afddf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8d63f4f1c12afddf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8d63f4f1c12afddf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8d63f4f1c12afddf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8d63f4f1c12afddf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8d63f4f1c12afddf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8d63f4f1c12afddf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8d63f4f1c12afddf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8d63f4f1c12afddf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8d63f4f1c12afddf)]
    fn reference_8d63f4f1c12afddf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8d63f4f1c12afddf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b09022891f8f4f39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B09022891F8F4F39,
        GROUP_NAME,
        "count_rust_fact_is_b09022891f8f4f39"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b09022891f8f4f39)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b09022891f8f4f39)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b09022891f8f4f39)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b09022891f8f4f39)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b09022891f8f4f39)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b09022891f8f4f39)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b09022891f8f4f39)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b09022891f8f4f39)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b09022891f8f4f39)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b09022891f8f4f39)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b09022891f8f4f39)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b09022891f8f4f39)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b09022891f8f4f39)]
    fn rust_b09022891f8f4f39(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b09022891f8f4f39"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b09022891f8f4f39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B09022891F8F4F39,
        GROUP_NAME,
        "count_rust_fact_is_b09022891f8f4f39"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b09022891f8f4f39)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b09022891f8f4f39)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b09022891f8f4f39)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b09022891f8f4f39)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b09022891f8f4f39)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b09022891f8f4f39)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b09022891f8f4f39)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b09022891f8f4f39)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b09022891f8f4f39)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b09022891f8f4f39)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b09022891f8f4f39)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b09022891f8f4f39)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b09022891f8f4f39)]
    fn reference_b09022891f8f4f39(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b09022891f8f4f39"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b8685deadd2fb338(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B8685DEADD2FB338,
        GROUP_NAME,
        "count_python_plugins_p_plugin_type_b8685deadd2fb338"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b8685deadd2fb338)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b8685deadd2fb338)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b8685deadd2fb338)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b8685deadd2fb338)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b8685deadd2fb338)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b8685deadd2fb338)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b8685deadd2fb338)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b8685deadd2fb338)]
    #[bench::space_run(args = (8usize), setup = setup_native_b8685deadd2fb338)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b8685deadd2fb338)]
    #[bench::alternating(args = (10usize), setup = setup_native_b8685deadd2fb338)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b8685deadd2fb338)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b8685deadd2fb338)]
    fn native_b8685deadd2fb338(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b8685deadd2fb338"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b8685deadd2fb338(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B8685DEADD2FB338,
        GROUP_NAME,
        "count_rust_plugins_p_plugin_type_b8685deadd2fb338"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b8685deadd2fb338)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b8685deadd2fb338)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b8685deadd2fb338)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b8685deadd2fb338)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b8685deadd2fb338)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b8685deadd2fb338)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b8685deadd2fb338)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b8685deadd2fb338)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b8685deadd2fb338)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b8685deadd2fb338)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b8685deadd2fb338)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b8685deadd2fb338)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b8685deadd2fb338)]
    fn rust_b8685deadd2fb338(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b8685deadd2fb338"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b8685deadd2fb338(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B8685DEADD2FB338,
        GROUP_NAME,
        "count_rust_plugins_p_plugin_type_b8685deadd2fb338"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b8685deadd2fb338)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b8685deadd2fb338)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b8685deadd2fb338)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b8685deadd2fb338)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b8685deadd2fb338)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b8685deadd2fb338)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b8685deadd2fb338)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b8685deadd2fb338)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b8685deadd2fb338)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b8685deadd2fb338)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b8685deadd2fb338)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b8685deadd2fb338)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b8685deadd2fb338)]
    fn reference_b8685deadd2fb338(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b8685deadd2fb338"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c869e61c49d3f8f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C869E61C49D3F8F0,
        GROUP_NAME,
        "count_python_https_osf_io_wiki_c869e61c49d3f8f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c869e61c49d3f8f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c869e61c49d3f8f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c869e61c49d3f8f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c869e61c49d3f8f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c869e61c49d3f8f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c869e61c49d3f8f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c869e61c49d3f8f0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c869e61c49d3f8f0)]
    #[bench::space_run(args = (8usize), setup = setup_native_c869e61c49d3f8f0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c869e61c49d3f8f0)]
    #[bench::alternating(args = (10usize), setup = setup_native_c869e61c49d3f8f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c869e61c49d3f8f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c869e61c49d3f8f0)]
    fn native_c869e61c49d3f8f0(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c869e61c49d3f8f0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c869e61c49d3f8f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C869E61C49D3F8F0,
        GROUP_NAME,
        "count_rust_https_osf_io_wiki_c869e61c49d3f8f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c869e61c49d3f8f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c869e61c49d3f8f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c869e61c49d3f8f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c869e61c49d3f8f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c869e61c49d3f8f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c869e61c49d3f8f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c869e61c49d3f8f0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c869e61c49d3f8f0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c869e61c49d3f8f0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c869e61c49d3f8f0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c869e61c49d3f8f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c869e61c49d3f8f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c869e61c49d3f8f0)]
    fn rust_c869e61c49d3f8f0(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c869e61c49d3f8f0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c869e61c49d3f8f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C869E61C49D3F8F0,
        GROUP_NAME,
        "count_rust_https_osf_io_wiki_c869e61c49d3f8f0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c869e61c49d3f8f0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c869e61c49d3f8f0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c869e61c49d3f8f0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c869e61c49d3f8f0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c869e61c49d3f8f0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c869e61c49d3f8f0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c869e61c49d3f8f0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c869e61c49d3f8f0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c869e61c49d3f8f0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c869e61c49d3f8f0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c869e61c49d3f8f0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c869e61c49d3f8f0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c869e61c49d3f8f0)]
    fn reference_c869e61c49d3f8f0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c869e61c49d3f8f0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6932a878a7ca8221(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6932A878A7CA8221,
        GROUP_NAME,
        "count_python_w_w_s_s_6932a878a7ca8221"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6932a878a7ca8221)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6932a878a7ca8221)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6932a878a7ca8221)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6932a878a7ca8221)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6932a878a7ca8221)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6932a878a7ca8221)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6932a878a7ca8221)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6932a878a7ca8221)]
    #[bench::space_run(args = (8usize), setup = setup_native_6932a878a7ca8221)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6932a878a7ca8221)]
    #[bench::alternating(args = (10usize), setup = setup_native_6932a878a7ca8221)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6932a878a7ca8221)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6932a878a7ca8221)]
    fn native_6932a878a7ca8221(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6932a878a7ca8221"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6932a878a7ca8221(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6932A878A7CA8221,
        GROUP_NAME,
        "count_rust_w_w_s_s_6932a878a7ca8221"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6932a878a7ca8221)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6932a878a7ca8221)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6932a878a7ca8221)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6932a878a7ca8221)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6932a878a7ca8221)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6932a878a7ca8221)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6932a878a7ca8221)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6932a878a7ca8221)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6932a878a7ca8221)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6932a878a7ca8221)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6932a878a7ca8221)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6932a878a7ca8221)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6932a878a7ca8221)]
    fn rust_6932a878a7ca8221(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6932a878a7ca8221"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6932a878a7ca8221(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6932A878A7CA8221,
        GROUP_NAME,
        "count_rust_w_w_s_s_6932a878a7ca8221"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6932a878a7ca8221)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6932a878a7ca8221)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6932a878a7ca8221)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6932a878a7ca8221)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6932a878a7ca8221)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6932a878a7ca8221)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6932a878a7ca8221)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6932a878a7ca8221)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6932a878a7ca8221)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6932a878a7ca8221)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6932a878a7ca8221)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6932a878a7ca8221)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6932a878a7ca8221)]
    fn reference_6932a878a7ca8221(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6932a878a7ca8221"
        );
        std::hint::black_box(result)
    }
    fn setup_native_34c4baf393cde887(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_34C4BAF393CDE887,
        GROUP_NAME,
        "count_python_ansible_collections_p_ns_34c4baf393cde887"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_34c4baf393cde887)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_34c4baf393cde887)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_34c4baf393cde887)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_34c4baf393cde887)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_34c4baf393cde887)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_34c4baf393cde887)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_34c4baf393cde887)]
    #[bench::zero_run(args = (7usize), setup = setup_native_34c4baf393cde887)]
    #[bench::space_run(args = (8usize), setup = setup_native_34c4baf393cde887)]
    #[bench::newline_run(args = (9usize), setup = setup_native_34c4baf393cde887)]
    #[bench::alternating(args = (10usize), setup = setup_native_34c4baf393cde887)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_34c4baf393cde887)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_34c4baf393cde887)]
    fn native_34c4baf393cde887(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_34c4baf393cde887"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_34c4baf393cde887(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_34C4BAF393CDE887,
        GROUP_NAME,
        "count_rust_ansible_collections_p_ns_34c4baf393cde887"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_34c4baf393cde887)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_34c4baf393cde887)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_34c4baf393cde887)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_34c4baf393cde887)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_34c4baf393cde887)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_34c4baf393cde887)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_34c4baf393cde887)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_34c4baf393cde887)]
    #[bench::space_run(args = (8usize), setup = setup_rust_34c4baf393cde887)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_34c4baf393cde887)]
    #[bench::alternating(args = (10usize), setup = setup_rust_34c4baf393cde887)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_34c4baf393cde887)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_34c4baf393cde887)]
    fn rust_34c4baf393cde887(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_34c4baf393cde887"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_34c4baf393cde887(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_34C4BAF393CDE887,
        GROUP_NAME,
        "count_rust_ansible_collections_p_ns_34c4baf393cde887"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_34c4baf393cde887)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_34c4baf393cde887)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_34c4baf393cde887)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_34c4baf393cde887)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_34c4baf393cde887)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_34c4baf393cde887)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_34c4baf393cde887)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_34c4baf393cde887)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_34c4baf393cde887)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_34c4baf393cde887)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_34c4baf393cde887)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_34c4baf393cde887)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_34c4baf393cde887)]
    fn reference_34c4baf393cde887(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_34c4baf393cde887"
        );
        std::hint::black_box(result)
    }
    fn setup_native_321aa3ef2907fa39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_321AA3EF2907FA39,
        GROUP_NAME,
        "count_python_darwin_d_d_d_321aa3ef2907fa39"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_321aa3ef2907fa39)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_321aa3ef2907fa39)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_321aa3ef2907fa39)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_321aa3ef2907fa39)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_321aa3ef2907fa39)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_321aa3ef2907fa39)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_321aa3ef2907fa39)]
    #[bench::zero_run(args = (7usize), setup = setup_native_321aa3ef2907fa39)]
    #[bench::space_run(args = (8usize), setup = setup_native_321aa3ef2907fa39)]
    #[bench::newline_run(args = (9usize), setup = setup_native_321aa3ef2907fa39)]
    #[bench::alternating(args = (10usize), setup = setup_native_321aa3ef2907fa39)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_321aa3ef2907fa39)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_321aa3ef2907fa39)]
    fn native_321aa3ef2907fa39(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_321aa3ef2907fa39"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_321aa3ef2907fa39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_321AA3EF2907FA39,
        GROUP_NAME,
        "count_rust_darwin_d_d_d_321aa3ef2907fa39"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_321aa3ef2907fa39)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_321aa3ef2907fa39)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_321aa3ef2907fa39)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_321aa3ef2907fa39)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_321aa3ef2907fa39)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_321aa3ef2907fa39)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_321aa3ef2907fa39)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_321aa3ef2907fa39)]
    #[bench::space_run(args = (8usize), setup = setup_rust_321aa3ef2907fa39)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_321aa3ef2907fa39)]
    #[bench::alternating(args = (10usize), setup = setup_rust_321aa3ef2907fa39)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_321aa3ef2907fa39)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_321aa3ef2907fa39)]
    fn rust_321aa3ef2907fa39(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_321aa3ef2907fa39"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_321aa3ef2907fa39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_321AA3EF2907FA39,
        GROUP_NAME,
        "count_rust_darwin_d_d_d_321aa3ef2907fa39"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_321aa3ef2907fa39)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_321aa3ef2907fa39)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_321aa3ef2907fa39)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_321aa3ef2907fa39)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_321aa3ef2907fa39)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_321aa3ef2907fa39)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_321aa3ef2907fa39)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_321aa3ef2907fa39)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_321aa3ef2907fa39)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_321aa3ef2907fa39)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_321aa3ef2907fa39)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_321aa3ef2907fa39)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_321aa3ef2907fa39)]
    fn reference_321aa3ef2907fa39(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_321aa3ef2907fa39"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e07d99aac13b18c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E07D99AAC13B18C2,
        GROUP_NAME,
        "count_python_patternmonitor_read_pattern_e07d99aac13b18c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e07d99aac13b18c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e07d99aac13b18c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e07d99aac13b18c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e07d99aac13b18c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e07d99aac13b18c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e07d99aac13b18c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e07d99aac13b18c2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e07d99aac13b18c2)]
    #[bench::space_run(args = (8usize), setup = setup_native_e07d99aac13b18c2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e07d99aac13b18c2)]
    #[bench::alternating(args = (10usize), setup = setup_native_e07d99aac13b18c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e07d99aac13b18c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e07d99aac13b18c2)]
    fn native_e07d99aac13b18c2(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e07d99aac13b18c2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e07d99aac13b18c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E07D99AAC13B18C2,
        GROUP_NAME,
        "count_rust_patternmonitor_read_pattern_e07d99aac13b18c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e07d99aac13b18c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e07d99aac13b18c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e07d99aac13b18c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e07d99aac13b18c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e07d99aac13b18c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e07d99aac13b18c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e07d99aac13b18c2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e07d99aac13b18c2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e07d99aac13b18c2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e07d99aac13b18c2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e07d99aac13b18c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e07d99aac13b18c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e07d99aac13b18c2)]
    fn rust_e07d99aac13b18c2(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e07d99aac13b18c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e07d99aac13b18c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E07D99AAC13B18C2,
        GROUP_NAME,
        "count_rust_patternmonitor_read_pattern_e07d99aac13b18c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e07d99aac13b18c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e07d99aac13b18c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e07d99aac13b18c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e07d99aac13b18c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e07d99aac13b18c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e07d99aac13b18c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e07d99aac13b18c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e07d99aac13b18c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e07d99aac13b18c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e07d99aac13b18c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e07d99aac13b18c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e07d99aac13b18c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e07d99aac13b18c2)]
    fn reference_e07d99aac13b18c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e07d99aac13b18c2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6402a3112b9cadad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6402A3112B9CADAD,
        GROUP_NAME,
        "count_python_macosx_d_d_6402a3112b9cadad"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6402a3112b9cadad)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6402a3112b9cadad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6402a3112b9cadad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6402a3112b9cadad)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6402a3112b9cadad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6402a3112b9cadad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6402a3112b9cadad)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6402a3112b9cadad)]
    #[bench::space_run(args = (8usize), setup = setup_native_6402a3112b9cadad)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6402a3112b9cadad)]
    #[bench::alternating(args = (10usize), setup = setup_native_6402a3112b9cadad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6402a3112b9cadad)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6402a3112b9cadad)]
    fn native_6402a3112b9cadad(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6402a3112b9cadad"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6402a3112b9cadad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6402A3112B9CADAD,
        GROUP_NAME,
        "count_rust_macosx_d_d_6402a3112b9cadad"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6402a3112b9cadad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6402a3112b9cadad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6402a3112b9cadad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6402a3112b9cadad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6402a3112b9cadad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6402a3112b9cadad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6402a3112b9cadad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6402a3112b9cadad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6402a3112b9cadad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6402a3112b9cadad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6402a3112b9cadad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6402a3112b9cadad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6402a3112b9cadad)]
    fn rust_6402a3112b9cadad(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6402a3112b9cadad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6402a3112b9cadad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6402A3112B9CADAD,
        GROUP_NAME,
        "count_rust_macosx_d_d_6402a3112b9cadad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6402a3112b9cadad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6402a3112b9cadad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6402a3112b9cadad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6402a3112b9cadad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6402a3112b9cadad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6402a3112b9cadad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6402a3112b9cadad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6402a3112b9cadad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6402a3112b9cadad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6402a3112b9cadad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6402a3112b9cadad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6402a3112b9cadad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6402a3112b9cadad)]
    fn reference_6402a3112b9cadad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6402a3112b9cadad"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bedd1205bc269af6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BEDD1205BC269AF6,
        GROUP_NAME,
        "count_python_pattern_bedd1205bc269af6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bedd1205bc269af6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bedd1205bc269af6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bedd1205bc269af6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bedd1205bc269af6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bedd1205bc269af6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bedd1205bc269af6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bedd1205bc269af6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bedd1205bc269af6)]
    #[bench::space_run(args = (8usize), setup = setup_native_bedd1205bc269af6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bedd1205bc269af6)]
    #[bench::alternating(args = (10usize), setup = setup_native_bedd1205bc269af6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bedd1205bc269af6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bedd1205bc269af6)]
    fn native_bedd1205bc269af6(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bedd1205bc269af6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bedd1205bc269af6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BEDD1205BC269AF6,
        GROUP_NAME,
        "count_rust_pattern_bedd1205bc269af6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bedd1205bc269af6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bedd1205bc269af6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bedd1205bc269af6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bedd1205bc269af6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bedd1205bc269af6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bedd1205bc269af6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bedd1205bc269af6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bedd1205bc269af6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bedd1205bc269af6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bedd1205bc269af6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bedd1205bc269af6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bedd1205bc269af6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bedd1205bc269af6)]
    fn rust_bedd1205bc269af6(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bedd1205bc269af6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bedd1205bc269af6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BEDD1205BC269AF6,
        GROUP_NAME,
        "count_rust_pattern_bedd1205bc269af6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bedd1205bc269af6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bedd1205bc269af6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bedd1205bc269af6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bedd1205bc269af6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bedd1205bc269af6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bedd1205bc269af6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bedd1205bc269af6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bedd1205bc269af6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bedd1205bc269af6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bedd1205bc269af6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bedd1205bc269af6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bedd1205bc269af6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bedd1205bc269af6)]
    fn reference_bedd1205bc269af6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bedd1205bc269af6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_921ce7a436c3fd30(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_921CE7A436C3FD30,
        GROUP_NAME,
        "count_python_a_href_a_n_921ce7a436c3fd30"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_921ce7a436c3fd30)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_921ce7a436c3fd30)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_921ce7a436c3fd30)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_921ce7a436c3fd30)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_921ce7a436c3fd30)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_921ce7a436c3fd30)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_921ce7a436c3fd30)]
    #[bench::zero_run(args = (7usize), setup = setup_native_921ce7a436c3fd30)]
    #[bench::space_run(args = (8usize), setup = setup_native_921ce7a436c3fd30)]
    #[bench::newline_run(args = (9usize), setup = setup_native_921ce7a436c3fd30)]
    #[bench::alternating(args = (10usize), setup = setup_native_921ce7a436c3fd30)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_921ce7a436c3fd30)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_921ce7a436c3fd30)]
    fn native_921ce7a436c3fd30(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_921ce7a436c3fd30"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_921ce7a436c3fd30(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_921CE7A436C3FD30,
        GROUP_NAME,
        "count_rust_a_href_a_n_921ce7a436c3fd30"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_921ce7a436c3fd30)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_921ce7a436c3fd30)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_921ce7a436c3fd30)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_921ce7a436c3fd30)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_921ce7a436c3fd30)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_921ce7a436c3fd30)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_921ce7a436c3fd30)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_921ce7a436c3fd30)]
    #[bench::space_run(args = (8usize), setup = setup_rust_921ce7a436c3fd30)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_921ce7a436c3fd30)]
    #[bench::alternating(args = (10usize), setup = setup_rust_921ce7a436c3fd30)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_921ce7a436c3fd30)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_921ce7a436c3fd30)]
    fn rust_921ce7a436c3fd30(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_921ce7a436c3fd30"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_921ce7a436c3fd30(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_921CE7A436C3FD30,
        GROUP_NAME,
        "count_rust_a_href_a_n_921ce7a436c3fd30"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_921ce7a436c3fd30)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_921ce7a436c3fd30)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_921ce7a436c3fd30)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_921ce7a436c3fd30)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_921ce7a436c3fd30)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_921ce7a436c3fd30)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_921ce7a436c3fd30)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_921ce7a436c3fd30)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_921ce7a436c3fd30)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_921ce7a436c3fd30)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_921ce7a436c3fd30)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_921ce7a436c3fd30)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_921ce7a436c3fd30)]
    fn reference_921ce7a436c3fd30(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_921ce7a436c3fd30"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6889705b5fbb3f8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6889705B5FBB3F8C,
        GROUP_NAME,
        "count_rust_docs_docs_6889705b5fbb3f8c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6889705b5fbb3f8c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6889705b5fbb3f8c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6889705b5fbb3f8c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6889705b5fbb3f8c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6889705b5fbb3f8c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6889705b5fbb3f8c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6889705b5fbb3f8c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6889705b5fbb3f8c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6889705b5fbb3f8c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6889705b5fbb3f8c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6889705b5fbb3f8c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6889705b5fbb3f8c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6889705b5fbb3f8c)]
    fn rust_6889705b5fbb3f8c(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6889705b5fbb3f8c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6889705b5fbb3f8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6889705B5FBB3F8C,
        GROUP_NAME,
        "count_rust_docs_docs_6889705b5fbb3f8c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6889705b5fbb3f8c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6889705b5fbb3f8c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6889705b5fbb3f8c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6889705b5fbb3f8c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6889705b5fbb3f8c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6889705b5fbb3f8c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6889705b5fbb3f8c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6889705b5fbb3f8c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6889705b5fbb3f8c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6889705b5fbb3f8c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6889705b5fbb3f8c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6889705b5fbb3f8c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6889705b5fbb3f8c)]
    fn reference_6889705b5fbb3f8c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6889705b5fbb3f8c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0092d0c9a53d2826(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0092D0C9A53D2826, GROUP_NAME, "count_rust_skill_0092d0c9a53d2826")]
    #[bench::empty(args = (0usize), setup = setup_rust_0092d0c9a53d2826)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0092d0c9a53d2826)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0092d0c9a53d2826)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0092d0c9a53d2826)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0092d0c9a53d2826)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0092d0c9a53d2826)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0092d0c9a53d2826)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0092d0c9a53d2826)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0092d0c9a53d2826)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0092d0c9a53d2826)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0092d0c9a53d2826)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0092d0c9a53d2826)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0092d0c9a53d2826)]
    fn rust_0092d0c9a53d2826(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0092d0c9a53d2826"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0092d0c9a53d2826(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0092D0C9A53D2826,
        GROUP_NAME,
        "count_rust_skill_0092d0c9a53d2826"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0092d0c9a53d2826)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0092d0c9a53d2826)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0092d0c9a53d2826)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0092d0c9a53d2826)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0092d0c9a53d2826)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0092d0c9a53d2826)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0092d0c9a53d2826)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0092d0c9a53d2826)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0092d0c9a53d2826)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0092d0c9a53d2826)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0092d0c9a53d2826)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0092d0c9a53d2826)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0092d0c9a53d2826)]
    fn reference_0092d0c9a53d2826(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0092d0c9a53d2826"
        );
        std::hint::black_box(result)
    }
    fn setup_native_00d540eab2e1f6e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_00D540EAB2E1F6E2, GROUP_NAME, "count_python_w_00d540eab2e1f6e2")]
    #[bench::empty(args = (0usize), setup = setup_native_00d540eab2e1f6e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_00d540eab2e1f6e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_00d540eab2e1f6e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_00d540eab2e1f6e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_00d540eab2e1f6e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_00d540eab2e1f6e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_00d540eab2e1f6e2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_00d540eab2e1f6e2)]
    #[bench::space_run(args = (8usize), setup = setup_native_00d540eab2e1f6e2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_00d540eab2e1f6e2)]
    #[bench::alternating(args = (10usize), setup = setup_native_00d540eab2e1f6e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_00d540eab2e1f6e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_00d540eab2e1f6e2)]
    fn native_00d540eab2e1f6e2(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_00d540eab2e1f6e2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_00d540eab2e1f6e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_00D540EAB2E1F6E2, GROUP_NAME, "count_rust_w_00d540eab2e1f6e2")]
    #[bench::empty(args = (0usize), setup = setup_rust_00d540eab2e1f6e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_00d540eab2e1f6e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_00d540eab2e1f6e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_00d540eab2e1f6e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_00d540eab2e1f6e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_00d540eab2e1f6e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_00d540eab2e1f6e2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_00d540eab2e1f6e2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_00d540eab2e1f6e2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_00d540eab2e1f6e2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_00d540eab2e1f6e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_00d540eab2e1f6e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_00d540eab2e1f6e2)]
    fn rust_00d540eab2e1f6e2(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_00d540eab2e1f6e2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_00d540eab2e1f6e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_00D540EAB2E1F6E2,
        GROUP_NAME,
        "count_rust_w_00d540eab2e1f6e2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_00d540eab2e1f6e2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_00d540eab2e1f6e2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_00d540eab2e1f6e2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_00d540eab2e1f6e2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_00d540eab2e1f6e2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_00d540eab2e1f6e2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_00d540eab2e1f6e2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_00d540eab2e1f6e2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_00d540eab2e1f6e2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_00d540eab2e1f6e2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_00d540eab2e1f6e2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_00d540eab2e1f6e2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_00d540eab2e1f6e2)]
    fn reference_00d540eab2e1f6e2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_00d540eab2e1f6e2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_02ed32a2caa59879(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_02ED32A2CAA59879, GROUP_NAME, "count_python_w_02ed32a2caa59879")]
    #[bench::empty(args = (0usize), setup = setup_native_02ed32a2caa59879)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_02ed32a2caa59879)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_02ed32a2caa59879)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_02ed32a2caa59879)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_02ed32a2caa59879)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_02ed32a2caa59879)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_02ed32a2caa59879)]
    #[bench::zero_run(args = (7usize), setup = setup_native_02ed32a2caa59879)]
    #[bench::space_run(args = (8usize), setup = setup_native_02ed32a2caa59879)]
    #[bench::newline_run(args = (9usize), setup = setup_native_02ed32a2caa59879)]
    #[bench::alternating(args = (10usize), setup = setup_native_02ed32a2caa59879)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_02ed32a2caa59879)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_02ed32a2caa59879)]
    fn native_02ed32a2caa59879(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_02ed32a2caa59879"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_02ed32a2caa59879(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_02ED32A2CAA59879, GROUP_NAME, "count_rust_w_02ed32a2caa59879")]
    #[bench::empty(args = (0usize), setup = setup_rust_02ed32a2caa59879)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_02ed32a2caa59879)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_02ed32a2caa59879)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_02ed32a2caa59879)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_02ed32a2caa59879)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_02ed32a2caa59879)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_02ed32a2caa59879)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_02ed32a2caa59879)]
    #[bench::space_run(args = (8usize), setup = setup_rust_02ed32a2caa59879)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_02ed32a2caa59879)]
    #[bench::alternating(args = (10usize), setup = setup_rust_02ed32a2caa59879)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_02ed32a2caa59879)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_02ed32a2caa59879)]
    fn rust_02ed32a2caa59879(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_02ed32a2caa59879"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_02ed32a2caa59879(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_02ED32A2CAA59879,
        GROUP_NAME,
        "count_rust_w_02ed32a2caa59879"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_02ed32a2caa59879)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_02ed32a2caa59879)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_02ed32a2caa59879)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_02ed32a2caa59879)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_02ed32a2caa59879)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_02ed32a2caa59879)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_02ed32a2caa59879)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_02ed32a2caa59879)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_02ed32a2caa59879)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_02ed32a2caa59879)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_02ed32a2caa59879)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_02ed32a2caa59879)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_02ed32a2caa59879)]
    fn reference_02ed32a2caa59879(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_02ed32a2caa59879"
        );
        std::hint::black_box(result)
    }
    fn setup_native_182f42aa22611792(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_182F42AA22611792, GROUP_NAME, "count_python_s_182f42aa22611792")]
    #[bench::empty(args = (0usize), setup = setup_native_182f42aa22611792)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_182f42aa22611792)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_182f42aa22611792)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_182f42aa22611792)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_182f42aa22611792)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_182f42aa22611792)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_182f42aa22611792)]
    #[bench::zero_run(args = (7usize), setup = setup_native_182f42aa22611792)]
    #[bench::space_run(args = (8usize), setup = setup_native_182f42aa22611792)]
    #[bench::newline_run(args = (9usize), setup = setup_native_182f42aa22611792)]
    #[bench::alternating(args = (10usize), setup = setup_native_182f42aa22611792)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_182f42aa22611792)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_182f42aa22611792)]
    fn native_182f42aa22611792(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_182f42aa22611792"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_182f42aa22611792(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_182F42AA22611792, GROUP_NAME, "count_rust_s_182f42aa22611792")]
    #[bench::empty(args = (0usize), setup = setup_rust_182f42aa22611792)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_182f42aa22611792)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_182f42aa22611792)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_182f42aa22611792)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_182f42aa22611792)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_182f42aa22611792)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_182f42aa22611792)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_182f42aa22611792)]
    #[bench::space_run(args = (8usize), setup = setup_rust_182f42aa22611792)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_182f42aa22611792)]
    #[bench::alternating(args = (10usize), setup = setup_rust_182f42aa22611792)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_182f42aa22611792)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_182f42aa22611792)]
    fn rust_182f42aa22611792(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_182f42aa22611792"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_182f42aa22611792(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_182F42AA22611792,
        GROUP_NAME,
        "count_rust_s_182f42aa22611792"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_182f42aa22611792)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_182f42aa22611792)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_182f42aa22611792)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_182f42aa22611792)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_182f42aa22611792)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_182f42aa22611792)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_182f42aa22611792)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_182f42aa22611792)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_182f42aa22611792)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_182f42aa22611792)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_182f42aa22611792)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_182f42aa22611792)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_182f42aa22611792)]
    fn reference_182f42aa22611792(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_182f42aa22611792"
        );
        std::hint::black_box(result)
    }
    fn setup_native_191aef4d5d80b94e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_191AEF4D5D80B94E,
        GROUP_NAME,
        "count_python_href_raw_w_191aef4d5d80b94e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_191aef4d5d80b94e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_191aef4d5d80b94e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_191aef4d5d80b94e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_191aef4d5d80b94e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_191aef4d5d80b94e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_191aef4d5d80b94e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_191aef4d5d80b94e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_191aef4d5d80b94e)]
    #[bench::space_run(args = (8usize), setup = setup_native_191aef4d5d80b94e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_191aef4d5d80b94e)]
    #[bench::alternating(args = (10usize), setup = setup_native_191aef4d5d80b94e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_191aef4d5d80b94e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_191aef4d5d80b94e)]
    fn native_191aef4d5d80b94e(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_191aef4d5d80b94e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_191aef4d5d80b94e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_191AEF4D5D80B94E,
        GROUP_NAME,
        "count_rust_href_raw_w_191aef4d5d80b94e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_191aef4d5d80b94e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_191aef4d5d80b94e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_191aef4d5d80b94e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_191aef4d5d80b94e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_191aef4d5d80b94e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_191aef4d5d80b94e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_191aef4d5d80b94e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_191aef4d5d80b94e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_191aef4d5d80b94e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_191aef4d5d80b94e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_191aef4d5d80b94e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_191aef4d5d80b94e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_191aef4d5d80b94e)]
    fn rust_191aef4d5d80b94e(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_191aef4d5d80b94e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_191aef4d5d80b94e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_191AEF4D5D80B94E,
        GROUP_NAME,
        "count_rust_href_raw_w_191aef4d5d80b94e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_191aef4d5d80b94e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_191aef4d5d80b94e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_191aef4d5d80b94e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_191aef4d5d80b94e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_191aef4d5d80b94e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_191aef4d5d80b94e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_191aef4d5d80b94e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_191aef4d5d80b94e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_191aef4d5d80b94e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_191aef4d5d80b94e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_191aef4d5d80b94e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_191aef4d5d80b94e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_191aef4d5d80b94e)]
    fn reference_191aef4d5d80b94e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_191aef4d5d80b94e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_23fed8b86b3f0837(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_23FED8B86B3F0837, GROUP_NAME, "count_rust_url_23fed8b86b3f0837")]
    #[bench::empty(args = (0usize), setup = setup_rust_23fed8b86b3f0837)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_23fed8b86b3f0837)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_23fed8b86b3f0837)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_23fed8b86b3f0837)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_23fed8b86b3f0837)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_23fed8b86b3f0837)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_23fed8b86b3f0837)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_23fed8b86b3f0837)]
    #[bench::space_run(args = (8usize), setup = setup_rust_23fed8b86b3f0837)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_23fed8b86b3f0837)]
    #[bench::alternating(args = (10usize), setup = setup_rust_23fed8b86b3f0837)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_23fed8b86b3f0837)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_23fed8b86b3f0837)]
    fn rust_23fed8b86b3f0837(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_23fed8b86b3f0837"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_23fed8b86b3f0837(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_23FED8B86B3F0837,
        GROUP_NAME,
        "count_rust_url_23fed8b86b3f0837"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_23fed8b86b3f0837)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_23fed8b86b3f0837)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_23fed8b86b3f0837)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_23fed8b86b3f0837)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_23fed8b86b3f0837)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_23fed8b86b3f0837)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_23fed8b86b3f0837)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_23fed8b86b3f0837)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_23fed8b86b3f0837)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_23fed8b86b3f0837)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_23fed8b86b3f0837)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_23fed8b86b3f0837)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_23fed8b86b3f0837)]
    fn reference_23fed8b86b3f0837(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_23fed8b86b3f0837"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5d14f369e37ad9dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5D14F369E37AD9DD,
        GROUP_NAME,
        "count_python_model_layers_p_bid_5d14f369e37ad9dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5d14f369e37ad9dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5d14f369e37ad9dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5d14f369e37ad9dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5d14f369e37ad9dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5d14f369e37ad9dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5d14f369e37ad9dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5d14f369e37ad9dd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5d14f369e37ad9dd)]
    #[bench::space_run(args = (8usize), setup = setup_native_5d14f369e37ad9dd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5d14f369e37ad9dd)]
    #[bench::alternating(args = (10usize), setup = setup_native_5d14f369e37ad9dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5d14f369e37ad9dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5d14f369e37ad9dd)]
    fn native_5d14f369e37ad9dd(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5d14f369e37ad9dd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5d14f369e37ad9dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5D14F369E37AD9DD,
        GROUP_NAME,
        "count_rust_model_layers_p_bid_5d14f369e37ad9dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5d14f369e37ad9dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5d14f369e37ad9dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5d14f369e37ad9dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5d14f369e37ad9dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5d14f369e37ad9dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5d14f369e37ad9dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5d14f369e37ad9dd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5d14f369e37ad9dd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5d14f369e37ad9dd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5d14f369e37ad9dd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5d14f369e37ad9dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5d14f369e37ad9dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5d14f369e37ad9dd)]
    fn rust_5d14f369e37ad9dd(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5d14f369e37ad9dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5d14f369e37ad9dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5D14F369E37AD9DD,
        GROUP_NAME,
        "count_rust_model_layers_p_bid_5d14f369e37ad9dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5d14f369e37ad9dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5d14f369e37ad9dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5d14f369e37ad9dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5d14f369e37ad9dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5d14f369e37ad9dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5d14f369e37ad9dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5d14f369e37ad9dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5d14f369e37ad9dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5d14f369e37ad9dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5d14f369e37ad9dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5d14f369e37ad9dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5d14f369e37ad9dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5d14f369e37ad9dd)]
    fn reference_5d14f369e37ad9dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5d14f369e37ad9dd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_790bc660d15a93d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_790BC660D15A93D0,
        GROUP_NAME,
        "count_python_wilddot_w_790bc660d15a93d0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_790bc660d15a93d0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_790bc660d15a93d0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_790bc660d15a93d0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_790bc660d15a93d0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_790bc660d15a93d0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_790bc660d15a93d0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_790bc660d15a93d0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_790bc660d15a93d0)]
    #[bench::space_run(args = (8usize), setup = setup_native_790bc660d15a93d0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_790bc660d15a93d0)]
    #[bench::alternating(args = (10usize), setup = setup_native_790bc660d15a93d0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_790bc660d15a93d0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_790bc660d15a93d0)]
    fn native_790bc660d15a93d0(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_790bc660d15a93d0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_790bc660d15a93d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_790BC660D15A93D0,
        GROUP_NAME,
        "count_rust_wilddot_w_790bc660d15a93d0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_790bc660d15a93d0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_790bc660d15a93d0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_790bc660d15a93d0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_790bc660d15a93d0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_790bc660d15a93d0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_790bc660d15a93d0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_790bc660d15a93d0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_790bc660d15a93d0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_790bc660d15a93d0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_790bc660d15a93d0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_790bc660d15a93d0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_790bc660d15a93d0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_790bc660d15a93d0)]
    fn rust_790bc660d15a93d0(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_790bc660d15a93d0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_790bc660d15a93d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_790BC660D15A93D0,
        GROUP_NAME,
        "count_rust_wilddot_w_790bc660d15a93d0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_790bc660d15a93d0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_790bc660d15a93d0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_790bc660d15a93d0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_790bc660d15a93d0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_790bc660d15a93d0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_790bc660d15a93d0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_790bc660d15a93d0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_790bc660d15a93d0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_790bc660d15a93d0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_790bc660d15a93d0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_790bc660d15a93d0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_790bc660d15a93d0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_790bc660d15a93d0)]
    fn reference_790bc660d15a93d0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_790bc660d15a93d0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a5a223d015e72d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7A5A223D015E72D5,
        GROUP_NAME,
        "count_rust_usercontext_label_7a5a223d015e72d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7a5a223d015e72d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a5a223d015e72d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a5a223d015e72d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a5a223d015e72d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a5a223d015e72d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a5a223d015e72d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a5a223d015e72d5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a5a223d015e72d5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a5a223d015e72d5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a5a223d015e72d5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a5a223d015e72d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a5a223d015e72d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a5a223d015e72d5)]
    fn rust_7a5a223d015e72d5(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a5a223d015e72d5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a5a223d015e72d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A5A223D015E72D5,
        GROUP_NAME,
        "count_rust_usercontext_label_7a5a223d015e72d5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a5a223d015e72d5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a5a223d015e72d5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a5a223d015e72d5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a5a223d015e72d5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a5a223d015e72d5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a5a223d015e72d5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a5a223d015e72d5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a5a223d015e72d5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a5a223d015e72d5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a5a223d015e72d5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a5a223d015e72d5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a5a223d015e72d5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a5a223d015e72d5)]
    fn reference_7a5a223d015e72d5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a5a223d015e72d5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7df3894348586510(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7DF3894348586510,
        GROUP_NAME,
        "count_python_v_d_json_7df3894348586510"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7df3894348586510)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7df3894348586510)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7df3894348586510)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7df3894348586510)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7df3894348586510)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7df3894348586510)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7df3894348586510)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7df3894348586510)]
    #[bench::space_run(args = (8usize), setup = setup_native_7df3894348586510)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7df3894348586510)]
    #[bench::alternating(args = (10usize), setup = setup_native_7df3894348586510)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7df3894348586510)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7df3894348586510)]
    fn native_7df3894348586510(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7df3894348586510"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7df3894348586510(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7DF3894348586510,
        GROUP_NAME,
        "count_rust_v_d_json_7df3894348586510"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7df3894348586510)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7df3894348586510)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7df3894348586510)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7df3894348586510)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7df3894348586510)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7df3894348586510)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7df3894348586510)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7df3894348586510)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7df3894348586510)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7df3894348586510)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7df3894348586510)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7df3894348586510)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7df3894348586510)]
    fn rust_7df3894348586510(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7df3894348586510"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7df3894348586510(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7DF3894348586510,
        GROUP_NAME,
        "count_rust_v_d_json_7df3894348586510"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7df3894348586510)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7df3894348586510)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7df3894348586510)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7df3894348586510)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7df3894348586510)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7df3894348586510)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7df3894348586510)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7df3894348586510)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7df3894348586510)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7df3894348586510)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7df3894348586510)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7df3894348586510)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7df3894348586510)]
    fn reference_7df3894348586510(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7df3894348586510"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7fa11978c2eda5c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7FA11978C2EDA5C5,
        GROUP_NAME,
        "count_python_d_m4s_7fa11978c2eda5c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7fa11978c2eda5c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7fa11978c2eda5c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7fa11978c2eda5c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7fa11978c2eda5c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7fa11978c2eda5c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7fa11978c2eda5c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7fa11978c2eda5c5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7fa11978c2eda5c5)]
    #[bench::space_run(args = (8usize), setup = setup_native_7fa11978c2eda5c5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7fa11978c2eda5c5)]
    #[bench::alternating(args = (10usize), setup = setup_native_7fa11978c2eda5c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7fa11978c2eda5c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7fa11978c2eda5c5)]
    fn native_7fa11978c2eda5c5(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7fa11978c2eda5c5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7fa11978c2eda5c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7FA11978C2EDA5C5, GROUP_NAME, "count_rust_d_m4s_7fa11978c2eda5c5")]
    #[bench::empty(args = (0usize), setup = setup_rust_7fa11978c2eda5c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7fa11978c2eda5c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7fa11978c2eda5c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7fa11978c2eda5c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7fa11978c2eda5c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7fa11978c2eda5c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7fa11978c2eda5c5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7fa11978c2eda5c5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7fa11978c2eda5c5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7fa11978c2eda5c5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7fa11978c2eda5c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7fa11978c2eda5c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7fa11978c2eda5c5)]
    fn rust_7fa11978c2eda5c5(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7fa11978c2eda5c5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7fa11978c2eda5c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7FA11978C2EDA5C5,
        GROUP_NAME,
        "count_rust_d_m4s_7fa11978c2eda5c5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7fa11978c2eda5c5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7fa11978c2eda5c5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7fa11978c2eda5c5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7fa11978c2eda5c5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7fa11978c2eda5c5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7fa11978c2eda5c5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7fa11978c2eda5c5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7fa11978c2eda5c5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7fa11978c2eda5c5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7fa11978c2eda5c5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7fa11978c2eda5c5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7fa11978c2eda5c5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7fa11978c2eda5c5)]
    fn reference_7fa11978c2eda5c5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7fa11978c2eda5c5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8794835cf8f771da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_8794835CF8F771DA, GROUP_NAME, "count_python_w_8794835cf8f771da")]
    #[bench::empty(args = (0usize), setup = setup_native_8794835cf8f771da)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8794835cf8f771da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8794835cf8f771da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8794835cf8f771da)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8794835cf8f771da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8794835cf8f771da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8794835cf8f771da)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8794835cf8f771da)]
    #[bench::space_run(args = (8usize), setup = setup_native_8794835cf8f771da)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8794835cf8f771da)]
    #[bench::alternating(args = (10usize), setup = setup_native_8794835cf8f771da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8794835cf8f771da)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8794835cf8f771da)]
    fn native_8794835cf8f771da(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8794835cf8f771da"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8794835cf8f771da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8794835CF8F771DA, GROUP_NAME, "count_rust_w_8794835cf8f771da")]
    #[bench::empty(args = (0usize), setup = setup_rust_8794835cf8f771da)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8794835cf8f771da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8794835cf8f771da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8794835cf8f771da)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8794835cf8f771da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8794835cf8f771da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8794835cf8f771da)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8794835cf8f771da)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8794835cf8f771da)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8794835cf8f771da)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8794835cf8f771da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8794835cf8f771da)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8794835cf8f771da)]
    fn rust_8794835cf8f771da(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8794835cf8f771da"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8794835cf8f771da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8794835CF8F771DA,
        GROUP_NAME,
        "count_rust_w_8794835cf8f771da"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8794835cf8f771da)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8794835cf8f771da)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8794835cf8f771da)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8794835cf8f771da)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8794835cf8f771da)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8794835cf8f771da)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8794835cf8f771da)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8794835cf8f771da)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8794835cf8f771da)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8794835cf8f771da)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8794835cf8f771da)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8794835cf8f771da)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8794835cf8f771da)]
    fn reference_8794835cf8f771da(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8794835cf8f771da"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_90fd0c37758f77f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_90FD0C37758F77F3, GROUP_NAME, "count_rust_c_r_c_90fd0c37758f77f3")]
    #[bench::empty(args = (0usize), setup = setup_rust_90fd0c37758f77f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_90fd0c37758f77f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_90fd0c37758f77f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_90fd0c37758f77f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_90fd0c37758f77f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_90fd0c37758f77f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_90fd0c37758f77f3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_90fd0c37758f77f3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_90fd0c37758f77f3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_90fd0c37758f77f3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_90fd0c37758f77f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_90fd0c37758f77f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_90fd0c37758f77f3)]
    fn rust_90fd0c37758f77f3(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_90fd0c37758f77f3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_90fd0c37758f77f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_90FD0C37758F77F3,
        GROUP_NAME,
        "count_rust_c_r_c_90fd0c37758f77f3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_90fd0c37758f77f3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_90fd0c37758f77f3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_90fd0c37758f77f3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_90fd0c37758f77f3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_90fd0c37758f77f3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_90fd0c37758f77f3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_90fd0c37758f77f3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_90fd0c37758f77f3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_90fd0c37758f77f3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_90fd0c37758f77f3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_90fd0c37758f77f3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_90fd0c37758f77f3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_90fd0c37758f77f3)]
    fn reference_90fd0c37758f77f3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_90fd0c37758f77f3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9d7d6617b8b1fd7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9D7D6617B8B1FD7F,
        GROUP_NAME,
        "count_python_checkpoint_d_pt_9d7d6617b8b1fd7f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9d7d6617b8b1fd7f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9d7d6617b8b1fd7f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9d7d6617b8b1fd7f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9d7d6617b8b1fd7f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9d7d6617b8b1fd7f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9d7d6617b8b1fd7f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9d7d6617b8b1fd7f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9d7d6617b8b1fd7f)]
    #[bench::space_run(args = (8usize), setup = setup_native_9d7d6617b8b1fd7f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9d7d6617b8b1fd7f)]
    #[bench::alternating(args = (10usize), setup = setup_native_9d7d6617b8b1fd7f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9d7d6617b8b1fd7f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9d7d6617b8b1fd7f)]
    fn native_9d7d6617b8b1fd7f(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9d7d6617b8b1fd7f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9d7d6617b8b1fd7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9D7D6617B8B1FD7F,
        GROUP_NAME,
        "count_rust_checkpoint_d_pt_9d7d6617b8b1fd7f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9d7d6617b8b1fd7f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9d7d6617b8b1fd7f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9d7d6617b8b1fd7f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9d7d6617b8b1fd7f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9d7d6617b8b1fd7f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9d7d6617b8b1fd7f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9d7d6617b8b1fd7f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9d7d6617b8b1fd7f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9d7d6617b8b1fd7f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9d7d6617b8b1fd7f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9d7d6617b8b1fd7f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9d7d6617b8b1fd7f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9d7d6617b8b1fd7f)]
    fn rust_9d7d6617b8b1fd7f(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9d7d6617b8b1fd7f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9d7d6617b8b1fd7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9D7D6617B8B1FD7F,
        GROUP_NAME,
        "count_rust_checkpoint_d_pt_9d7d6617b8b1fd7f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9d7d6617b8b1fd7f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9d7d6617b8b1fd7f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9d7d6617b8b1fd7f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9d7d6617b8b1fd7f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9d7d6617b8b1fd7f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9d7d6617b8b1fd7f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9d7d6617b8b1fd7f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9d7d6617b8b1fd7f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9d7d6617b8b1fd7f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9d7d6617b8b1fd7f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9d7d6617b8b1fd7f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9d7d6617b8b1fd7f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9d7d6617b8b1fd7f)]
    fn reference_9d7d6617b8b1fd7f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9d7d6617b8b1fd7f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_acdcfb53ec2a321e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ACDCFB53EC2A321E,
        GROUP_NAME,
        "count_python_aws_p_access_key_acdcfb53ec2a321e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_acdcfb53ec2a321e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_acdcfb53ec2a321e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_acdcfb53ec2a321e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_acdcfb53ec2a321e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_acdcfb53ec2a321e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_acdcfb53ec2a321e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_acdcfb53ec2a321e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_acdcfb53ec2a321e)]
    #[bench::space_run(args = (8usize), setup = setup_native_acdcfb53ec2a321e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_acdcfb53ec2a321e)]
    #[bench::alternating(args = (10usize), setup = setup_native_acdcfb53ec2a321e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_acdcfb53ec2a321e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_acdcfb53ec2a321e)]
    fn native_acdcfb53ec2a321e(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_acdcfb53ec2a321e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_acdcfb53ec2a321e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ACDCFB53EC2A321E,
        GROUP_NAME,
        "count_rust_aws_p_access_key_acdcfb53ec2a321e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_acdcfb53ec2a321e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_acdcfb53ec2a321e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_acdcfb53ec2a321e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_acdcfb53ec2a321e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_acdcfb53ec2a321e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_acdcfb53ec2a321e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_acdcfb53ec2a321e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_acdcfb53ec2a321e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_acdcfb53ec2a321e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_acdcfb53ec2a321e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_acdcfb53ec2a321e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_acdcfb53ec2a321e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_acdcfb53ec2a321e)]
    fn rust_acdcfb53ec2a321e(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_acdcfb53ec2a321e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_acdcfb53ec2a321e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ACDCFB53EC2A321E,
        GROUP_NAME,
        "count_rust_aws_p_access_key_acdcfb53ec2a321e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_acdcfb53ec2a321e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_acdcfb53ec2a321e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_acdcfb53ec2a321e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_acdcfb53ec2a321e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_acdcfb53ec2a321e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_acdcfb53ec2a321e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_acdcfb53ec2a321e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_acdcfb53ec2a321e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_acdcfb53ec2a321e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_acdcfb53ec2a321e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_acdcfb53ec2a321e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_acdcfb53ec2a321e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_acdcfb53ec2a321e)]
    fn reference_acdcfb53ec2a321e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_acdcfb53ec2a321e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b2b77ca8f331183d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B2B77CA8F331183D,
        GROUP_NAME,
        "count_python_pattern_b2b77ca8f331183d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b2b77ca8f331183d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b2b77ca8f331183d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b2b77ca8f331183d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b2b77ca8f331183d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b2b77ca8f331183d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b2b77ca8f331183d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b2b77ca8f331183d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b2b77ca8f331183d)]
    #[bench::space_run(args = (8usize), setup = setup_native_b2b77ca8f331183d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b2b77ca8f331183d)]
    #[bench::alternating(args = (10usize), setup = setup_native_b2b77ca8f331183d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b2b77ca8f331183d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b2b77ca8f331183d)]
    fn native_b2b77ca8f331183d(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b2b77ca8f331183d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b2b77ca8f331183d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B2B77CA8F331183D,
        GROUP_NAME,
        "count_rust_pattern_b2b77ca8f331183d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b2b77ca8f331183d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b2b77ca8f331183d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b2b77ca8f331183d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b2b77ca8f331183d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b2b77ca8f331183d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b2b77ca8f331183d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b2b77ca8f331183d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b2b77ca8f331183d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b2b77ca8f331183d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b2b77ca8f331183d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b2b77ca8f331183d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b2b77ca8f331183d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b2b77ca8f331183d)]
    fn rust_b2b77ca8f331183d(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b2b77ca8f331183d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b2b77ca8f331183d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B2B77CA8F331183D,
        GROUP_NAME,
        "count_rust_pattern_b2b77ca8f331183d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b2b77ca8f331183d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b2b77ca8f331183d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b2b77ca8f331183d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b2b77ca8f331183d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b2b77ca8f331183d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b2b77ca8f331183d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b2b77ca8f331183d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b2b77ca8f331183d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b2b77ca8f331183d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b2b77ca8f331183d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b2b77ca8f331183d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b2b77ca8f331183d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b2b77ca8f331183d)]
    fn reference_b2b77ca8f331183d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b2b77ca8f331183d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b321ac88242a3872(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B321AC88242A3872, GROUP_NAME, "count_rust_c_b321ac88242a3872")]
    #[bench::empty(args = (0usize), setup = setup_rust_b321ac88242a3872)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b321ac88242a3872)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b321ac88242a3872)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b321ac88242a3872)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b321ac88242a3872)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b321ac88242a3872)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b321ac88242a3872)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b321ac88242a3872)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b321ac88242a3872)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b321ac88242a3872)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b321ac88242a3872)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b321ac88242a3872)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b321ac88242a3872)]
    fn rust_b321ac88242a3872(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b321ac88242a3872"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b321ac88242a3872(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B321AC88242A3872,
        GROUP_NAME,
        "count_rust_c_b321ac88242a3872"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b321ac88242a3872)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b321ac88242a3872)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b321ac88242a3872)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b321ac88242a3872)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b321ac88242a3872)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b321ac88242a3872)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b321ac88242a3872)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b321ac88242a3872)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b321ac88242a3872)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b321ac88242a3872)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b321ac88242a3872)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b321ac88242a3872)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b321ac88242a3872)]
    fn reference_b321ac88242a3872(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b321ac88242a3872"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bd53e5bb4c59b298(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BD53E5BB4C59B298,
        GROUP_NAME,
        "count_python_committed_rev_d_bd53e5bb4c59b298"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bd53e5bb4c59b298)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bd53e5bb4c59b298)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bd53e5bb4c59b298)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bd53e5bb4c59b298)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bd53e5bb4c59b298)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bd53e5bb4c59b298)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bd53e5bb4c59b298)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bd53e5bb4c59b298)]
    #[bench::space_run(args = (8usize), setup = setup_native_bd53e5bb4c59b298)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bd53e5bb4c59b298)]
    #[bench::alternating(args = (10usize), setup = setup_native_bd53e5bb4c59b298)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bd53e5bb4c59b298)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bd53e5bb4c59b298)]
    fn native_bd53e5bb4c59b298(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bd53e5bb4c59b298"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bd53e5bb4c59b298(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BD53E5BB4C59B298,
        GROUP_NAME,
        "count_rust_committed_rev_d_bd53e5bb4c59b298"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bd53e5bb4c59b298)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bd53e5bb4c59b298)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bd53e5bb4c59b298)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bd53e5bb4c59b298)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bd53e5bb4c59b298)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bd53e5bb4c59b298)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bd53e5bb4c59b298)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bd53e5bb4c59b298)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bd53e5bb4c59b298)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bd53e5bb4c59b298)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bd53e5bb4c59b298)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bd53e5bb4c59b298)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bd53e5bb4c59b298)]
    fn rust_bd53e5bb4c59b298(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bd53e5bb4c59b298"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd53e5bb4c59b298(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD53E5BB4C59B298,
        GROUP_NAME,
        "count_rust_committed_rev_d_bd53e5bb4c59b298"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd53e5bb4c59b298)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd53e5bb4c59b298)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd53e5bb4c59b298)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd53e5bb4c59b298)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd53e5bb4c59b298)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd53e5bb4c59b298)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd53e5bb4c59b298)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd53e5bb4c59b298)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd53e5bb4c59b298)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd53e5bb4c59b298)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd53e5bb4c59b298)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd53e5bb4c59b298)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd53e5bb4c59b298)]
    fn reference_bd53e5bb4c59b298(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd53e5bb4c59b298"
        );
        std::hint::black_box(result)
    }
    fn setup_native_be42296009732a57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BE42296009732A57,
        GROUP_NAME,
        "count_python_pattern_be42296009732a57"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_be42296009732a57)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_be42296009732a57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_be42296009732a57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_be42296009732a57)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_be42296009732a57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_be42296009732a57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_be42296009732a57)]
    #[bench::zero_run(args = (7usize), setup = setup_native_be42296009732a57)]
    #[bench::space_run(args = (8usize), setup = setup_native_be42296009732a57)]
    #[bench::newline_run(args = (9usize), setup = setup_native_be42296009732a57)]
    #[bench::alternating(args = (10usize), setup = setup_native_be42296009732a57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_be42296009732a57)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_be42296009732a57)]
    fn native_be42296009732a57(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_be42296009732a57"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_be42296009732a57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BE42296009732A57,
        GROUP_NAME,
        "count_rust_pattern_be42296009732a57"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_be42296009732a57)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_be42296009732a57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_be42296009732a57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_be42296009732a57)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_be42296009732a57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_be42296009732a57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_be42296009732a57)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_be42296009732a57)]
    #[bench::space_run(args = (8usize), setup = setup_rust_be42296009732a57)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_be42296009732a57)]
    #[bench::alternating(args = (10usize), setup = setup_rust_be42296009732a57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_be42296009732a57)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_be42296009732a57)]
    fn rust_be42296009732a57(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_be42296009732a57"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be42296009732a57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE42296009732A57,
        GROUP_NAME,
        "count_rust_pattern_be42296009732a57"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be42296009732a57)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be42296009732a57)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be42296009732a57)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be42296009732a57)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be42296009732a57)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be42296009732a57)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be42296009732a57)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be42296009732a57)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be42296009732a57)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be42296009732a57)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be42296009732a57)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be42296009732a57)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be42296009732a57)]
    fn reference_be42296009732a57(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be42296009732a57"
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
                criterion::BenchmarkId::new(NATIVE_54AF15AD6DA81574.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_54af15ad6da81574(regime);
                    bencher.iter(|| native_54af15ad6da81574(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_54AF15AD6DA81574.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_54af15ad6da81574(regime);
                    bencher.iter(|| rust_54af15ad6da81574(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_54AF15AD6DA81574.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_54af15ad6da81574(regime);
                    bencher.iter(|| reference_54af15ad6da81574(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8D63F4F1C12AFDDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8d63f4f1c12afddf(regime);
                    bencher.iter(|| native_8d63f4f1c12afddf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8D63F4F1C12AFDDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8d63f4f1c12afddf(regime);
                    bencher.iter(|| rust_8d63f4f1c12afddf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8D63F4F1C12AFDDF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8d63f4f1c12afddf(regime);
                    bencher.iter(|| reference_8d63f4f1c12afddf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B09022891F8F4F39.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b09022891f8f4f39(regime);
                    bencher.iter(|| rust_b09022891f8f4f39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B09022891F8F4F39.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b09022891f8f4f39(regime);
                    bencher.iter(|| reference_b09022891f8f4f39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B8685DEADD2FB338.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b8685deadd2fb338(regime);
                    bencher.iter(|| native_b8685deadd2fb338(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B8685DEADD2FB338.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b8685deadd2fb338(regime);
                    bencher.iter(|| rust_b8685deadd2fb338(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B8685DEADD2FB338.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b8685deadd2fb338(regime);
                    bencher.iter(|| reference_b8685deadd2fb338(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C869E61C49D3F8F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c869e61c49d3f8f0(regime);
                    bencher.iter(|| native_c869e61c49d3f8f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C869E61C49D3F8F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c869e61c49d3f8f0(regime);
                    bencher.iter(|| rust_c869e61c49d3f8f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C869E61C49D3F8F0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c869e61c49d3f8f0(regime);
                    bencher.iter(|| reference_c869e61c49d3f8f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6932A878A7CA8221.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6932a878a7ca8221(regime);
                    bencher.iter(|| native_6932a878a7ca8221(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6932A878A7CA8221.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6932a878a7ca8221(regime);
                    bencher.iter(|| rust_6932a878a7ca8221(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6932A878A7CA8221.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6932a878a7ca8221(regime);
                    bencher.iter(|| reference_6932a878a7ca8221(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_34C4BAF393CDE887.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_34c4baf393cde887(regime);
                    bencher.iter(|| native_34c4baf393cde887(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_34C4BAF393CDE887.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_34c4baf393cde887(regime);
                    bencher.iter(|| rust_34c4baf393cde887(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_34C4BAF393CDE887.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_34c4baf393cde887(regime);
                    bencher.iter(|| reference_34c4baf393cde887(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_321AA3EF2907FA39.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_321aa3ef2907fa39(regime);
                    bencher.iter(|| native_321aa3ef2907fa39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_321AA3EF2907FA39.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_321aa3ef2907fa39(regime);
                    bencher.iter(|| rust_321aa3ef2907fa39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_321AA3EF2907FA39.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_321aa3ef2907fa39(regime);
                    bencher.iter(|| reference_321aa3ef2907fa39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E07D99AAC13B18C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e07d99aac13b18c2(regime);
                    bencher.iter(|| native_e07d99aac13b18c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E07D99AAC13B18C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e07d99aac13b18c2(regime);
                    bencher.iter(|| rust_e07d99aac13b18c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E07D99AAC13B18C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e07d99aac13b18c2(regime);
                    bencher.iter(|| reference_e07d99aac13b18c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6402A3112B9CADAD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6402a3112b9cadad(regime);
                    bencher.iter(|| native_6402a3112b9cadad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6402A3112B9CADAD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6402a3112b9cadad(regime);
                    bencher.iter(|| rust_6402a3112b9cadad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6402A3112B9CADAD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6402a3112b9cadad(regime);
                    bencher.iter(|| reference_6402a3112b9cadad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BEDD1205BC269AF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bedd1205bc269af6(regime);
                    bencher.iter(|| native_bedd1205bc269af6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BEDD1205BC269AF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bedd1205bc269af6(regime);
                    bencher.iter(|| rust_bedd1205bc269af6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BEDD1205BC269AF6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bedd1205bc269af6(regime);
                    bencher.iter(|| reference_bedd1205bc269af6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_921CE7A436C3FD30.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_921ce7a436c3fd30(regime);
                    bencher.iter(|| native_921ce7a436c3fd30(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_921CE7A436C3FD30.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_921ce7a436c3fd30(regime);
                    bencher.iter(|| rust_921ce7a436c3fd30(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_921CE7A436C3FD30.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_921ce7a436c3fd30(regime);
                    bencher.iter(|| reference_921ce7a436c3fd30(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6889705B5FBB3F8C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6889705b5fbb3f8c(regime);
                    bencher.iter(|| rust_6889705b5fbb3f8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6889705B5FBB3F8C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6889705b5fbb3f8c(regime);
                    bencher.iter(|| reference_6889705b5fbb3f8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0092D0C9A53D2826.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0092d0c9a53d2826(regime);
                    bencher.iter(|| rust_0092d0c9a53d2826(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0092D0C9A53D2826.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0092d0c9a53d2826(regime);
                    bencher.iter(|| reference_0092d0c9a53d2826(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_00D540EAB2E1F6E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_00d540eab2e1f6e2(regime);
                    bencher.iter(|| native_00d540eab2e1f6e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_00D540EAB2E1F6E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_00d540eab2e1f6e2(regime);
                    bencher.iter(|| rust_00d540eab2e1f6e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_00D540EAB2E1F6E2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_00d540eab2e1f6e2(regime);
                    bencher.iter(|| reference_00d540eab2e1f6e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_02ED32A2CAA59879.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_02ed32a2caa59879(regime);
                    bencher.iter(|| native_02ed32a2caa59879(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_02ED32A2CAA59879.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_02ed32a2caa59879(regime);
                    bencher.iter(|| rust_02ed32a2caa59879(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_02ED32A2CAA59879.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_02ed32a2caa59879(regime);
                    bencher.iter(|| reference_02ed32a2caa59879(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_182F42AA22611792.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_182f42aa22611792(regime);
                    bencher.iter(|| native_182f42aa22611792(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_182F42AA22611792.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_182f42aa22611792(regime);
                    bencher.iter(|| rust_182f42aa22611792(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_182F42AA22611792.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_182f42aa22611792(regime);
                    bencher.iter(|| reference_182f42aa22611792(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_191AEF4D5D80B94E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_191aef4d5d80b94e(regime);
                    bencher.iter(|| native_191aef4d5d80b94e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_191AEF4D5D80B94E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_191aef4d5d80b94e(regime);
                    bencher.iter(|| rust_191aef4d5d80b94e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_191AEF4D5D80B94E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_191aef4d5d80b94e(regime);
                    bencher.iter(|| reference_191aef4d5d80b94e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_23FED8B86B3F0837.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_23fed8b86b3f0837(regime);
                    bencher.iter(|| rust_23fed8b86b3f0837(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_23FED8B86B3F0837.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_23fed8b86b3f0837(regime);
                    bencher.iter(|| reference_23fed8b86b3f0837(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5D14F369E37AD9DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5d14f369e37ad9dd(regime);
                    bencher.iter(|| native_5d14f369e37ad9dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5D14F369E37AD9DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5d14f369e37ad9dd(regime);
                    bencher.iter(|| rust_5d14f369e37ad9dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5D14F369E37AD9DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5d14f369e37ad9dd(regime);
                    bencher.iter(|| reference_5d14f369e37ad9dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_790BC660D15A93D0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_790bc660d15a93d0(regime);
                    bencher.iter(|| native_790bc660d15a93d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_790BC660D15A93D0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_790bc660d15a93d0(regime);
                    bencher.iter(|| rust_790bc660d15a93d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_790BC660D15A93D0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_790bc660d15a93d0(regime);
                    bencher.iter(|| reference_790bc660d15a93d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A5A223D015E72D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a5a223d015e72d5(regime);
                    bencher.iter(|| rust_7a5a223d015e72d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A5A223D015E72D5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a5a223d015e72d5(regime);
                    bencher.iter(|| reference_7a5a223d015e72d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7DF3894348586510.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7df3894348586510(regime);
                    bencher.iter(|| native_7df3894348586510(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7DF3894348586510.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7df3894348586510(regime);
                    bencher.iter(|| rust_7df3894348586510(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7DF3894348586510.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7df3894348586510(regime);
                    bencher.iter(|| reference_7df3894348586510(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7FA11978C2EDA5C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7fa11978c2eda5c5(regime);
                    bencher.iter(|| native_7fa11978c2eda5c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7FA11978C2EDA5C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7fa11978c2eda5c5(regime);
                    bencher.iter(|| rust_7fa11978c2eda5c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7FA11978C2EDA5C5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7fa11978c2eda5c5(regime);
                    bencher.iter(|| reference_7fa11978c2eda5c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8794835CF8F771DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8794835cf8f771da(regime);
                    bencher.iter(|| native_8794835cf8f771da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8794835CF8F771DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8794835cf8f771da(regime);
                    bencher.iter(|| rust_8794835cf8f771da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8794835CF8F771DA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8794835cf8f771da(regime);
                    bencher.iter(|| reference_8794835cf8f771da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_90FD0C37758F77F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_90fd0c37758f77f3(regime);
                    bencher.iter(|| rust_90fd0c37758f77f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_90FD0C37758F77F3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_90fd0c37758f77f3(regime);
                    bencher.iter(|| reference_90fd0c37758f77f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9D7D6617B8B1FD7F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9d7d6617b8b1fd7f(regime);
                    bencher.iter(|| native_9d7d6617b8b1fd7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9D7D6617B8B1FD7F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9d7d6617b8b1fd7f(regime);
                    bencher.iter(|| rust_9d7d6617b8b1fd7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9D7D6617B8B1FD7F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9d7d6617b8b1fd7f(regime);
                    bencher.iter(|| reference_9d7d6617b8b1fd7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ACDCFB53EC2A321E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_acdcfb53ec2a321e(regime);
                    bencher.iter(|| native_acdcfb53ec2a321e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ACDCFB53EC2A321E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_acdcfb53ec2a321e(regime);
                    bencher.iter(|| rust_acdcfb53ec2a321e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ACDCFB53EC2A321E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_acdcfb53ec2a321e(regime);
                    bencher.iter(|| reference_acdcfb53ec2a321e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B2B77CA8F331183D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b2b77ca8f331183d(regime);
                    bencher.iter(|| native_b2b77ca8f331183d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B2B77CA8F331183D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b2b77ca8f331183d(regime);
                    bencher.iter(|| rust_b2b77ca8f331183d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B2B77CA8F331183D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b2b77ca8f331183d(regime);
                    bencher.iter(|| reference_b2b77ca8f331183d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B321AC88242A3872.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b321ac88242a3872(regime);
                    bencher.iter(|| rust_b321ac88242a3872(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B321AC88242A3872.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b321ac88242a3872(regime);
                    bencher.iter(|| reference_b321ac88242a3872(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BD53E5BB4C59B298.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bd53e5bb4c59b298(regime);
                    bencher.iter(|| native_bd53e5bb4c59b298(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BD53E5BB4C59B298.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bd53e5bb4c59b298(regime);
                    bencher.iter(|| rust_bd53e5bb4c59b298(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD53E5BB4C59B298.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd53e5bb4c59b298(regime);
                    bencher.iter(|| reference_bd53e5bb4c59b298(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BE42296009732A57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_be42296009732a57(regime);
                    bencher.iter(|| native_be42296009732a57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BE42296009732A57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_be42296009732a57(regime);
                    bencher.iter(|| rust_be42296009732a57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE42296009732A57.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be42296009732a57(regime);
                    bencher.iter(|| reference_be42296009732a57(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_54AF15AD6DA81574 , RUST_54AF15AD6DA81574 , REFERENCE_54AF15AD6DA81574 , NATIVE_8D63F4F1C12AFDDF , RUST_8D63F4F1C12AFDDF , REFERENCE_8D63F4F1C12AFDDF , RUST_B09022891F8F4F39 , REFERENCE_B09022891F8F4F39 , NATIVE_B8685DEADD2FB338 , RUST_B8685DEADD2FB338 , REFERENCE_B8685DEADD2FB338 , NATIVE_C869E61C49D3F8F0 , RUST_C869E61C49D3F8F0 , REFERENCE_C869E61C49D3F8F0 , NATIVE_6932A878A7CA8221 , RUST_6932A878A7CA8221 , REFERENCE_6932A878A7CA8221 , NATIVE_34C4BAF393CDE887 , RUST_34C4BAF393CDE887 , REFERENCE_34C4BAF393CDE887 , NATIVE_321AA3EF2907FA39 , RUST_321AA3EF2907FA39 , REFERENCE_321AA3EF2907FA39 , NATIVE_E07D99AAC13B18C2 , RUST_E07D99AAC13B18C2 , REFERENCE_E07D99AAC13B18C2 , NATIVE_6402A3112B9CADAD , RUST_6402A3112B9CADAD , REFERENCE_6402A3112B9CADAD , NATIVE_BEDD1205BC269AF6 , RUST_BEDD1205BC269AF6 , REFERENCE_BEDD1205BC269AF6 , NATIVE_921CE7A436C3FD30 , RUST_921CE7A436C3FD30 , REFERENCE_921CE7A436C3FD30 , RUST_6889705B5FBB3F8C , REFERENCE_6889705B5FBB3F8C , RUST_0092D0C9A53D2826 , REFERENCE_0092D0C9A53D2826 , NATIVE_00D540EAB2E1F6E2 , RUST_00D540EAB2E1F6E2 , REFERENCE_00D540EAB2E1F6E2 , NATIVE_02ED32A2CAA59879 , RUST_02ED32A2CAA59879 , REFERENCE_02ED32A2CAA59879 , NATIVE_182F42AA22611792 , RUST_182F42AA22611792 , REFERENCE_182F42AA22611792 , NATIVE_191AEF4D5D80B94E , RUST_191AEF4D5D80B94E , REFERENCE_191AEF4D5D80B94E , RUST_23FED8B86B3F0837 , REFERENCE_23FED8B86B3F0837 , NATIVE_5D14F369E37AD9DD , RUST_5D14F369E37AD9DD , REFERENCE_5D14F369E37AD9DD , NATIVE_790BC660D15A93D0 , RUST_790BC660D15A93D0 , REFERENCE_790BC660D15A93D0 , RUST_7A5A223D015E72D5 , REFERENCE_7A5A223D015E72D5 , NATIVE_7DF3894348586510 , RUST_7DF3894348586510 , REFERENCE_7DF3894348586510 , NATIVE_7FA11978C2EDA5C5 , RUST_7FA11978C2EDA5C5 , REFERENCE_7FA11978C2EDA5C5 , NATIVE_8794835CF8F771DA , RUST_8794835CF8F771DA , REFERENCE_8794835CF8F771DA , RUST_90FD0C37758F77F3 , REFERENCE_90FD0C37758F77F3 , NATIVE_9D7D6617B8B1FD7F , RUST_9D7D6617B8B1FD7F , REFERENCE_9D7D6617B8B1FD7F , NATIVE_ACDCFB53EC2A321E , RUST_ACDCFB53EC2A321E , REFERENCE_ACDCFB53EC2A321E , NATIVE_B2B77CA8F331183D , RUST_B2B77CA8F331183D , REFERENCE_B2B77CA8F331183D , RUST_B321AC88242A3872 , REFERENCE_B321AC88242A3872 , NATIVE_BD53E5BB4C59B298 , RUST_BD53E5BB4C59B298 , REFERENCE_BD53E5BB4C59B298 , NATIVE_BE42296009732A57 , RUST_BE42296009732A57 , REFERENCE_BE42296009732A57] , } , } ,);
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
