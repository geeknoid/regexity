//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_alternation_ascii_anchored_001";
regexity::regex!(
    Native0,
    "^(?:CURRENT ROW|GROUP|TIES|NO OTHERS)$",
    dialect = Python
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "^(?:CURRENT ROW|GROUP|TIES|NO OTHERS)$",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^(?:RESTRICT|CASCADE|SET NULL|NO ACTION|SET DEFAULT)$",
    dialect = Python
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^(?:RESTRICT|CASCADE|SET NULL|NO ACTION|SET DEFAULT)$",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^(?:if |elif |for |def |inherit |default |py:)",
    dialect = Python
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^(?:if |elif |for |def |inherit |default |py:)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\b(or|and)\\b", dialect = Python);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\b(or|and)\\b", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\b(a|an|the)\\b", dialect = Python);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\b(a|an|the)\\b", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "\\b(public|private|protected)\\b",
    dialect = Python
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\b(public|private|protected)\\b", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "\\b(sk|rk|pk)_(live|test)_[A-Za-z0-9]{16,}",
    dialect = Python
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "\\b(sk|rk|pk)_(live|test)_[A-Za-z0-9]{16,}",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "\\bsk-(ant|proj|or|live|test)-[A-Za-z0-9_\\-]{8,}",
    dialect = Python
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "\\bsk-(ant|proj|or|live|test)-[A-Za-z0-9_\\-]{8,}",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "\\bno (?:meaningful )?branch(?:es|ing)?\\b",
    dialect = Python
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "\\bno (?:meaningful )?branch(?:es|ing)?\\b",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\bhello\\b|\\bhi\\b|\\bhey\\b", dialect = Python);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\bhello\\b|\\bhi\\b|\\bhey\\b", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "\\bcannot (?:normally )?(?:enter|travel|walk|go)\\b|\\bnever (?:enter|reach)\\b",
    dialect = Python
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "\\bcannot (?:normally )?(?:enter|travel|walk|go)\\b|\\bnever (?:enter|reach)\\b",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "\\b(?:no lateral|lateral (?:level )?traversal|escape sideways|no lateral movement|sideways)\\b",
    dialect = Python
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "\\b(?:no lateral|lateral (?:level )?traversal|escape sideways|no lateral movement|sideways)\\b",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "\\b(?:predict|perceive|memori[sz]e|remember|see|visual|visibility|receive|understand|navigate|know|locate|feel|expect)\\b",
    dialect = Python
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "\\b(?:predict|perceive|memori[sz]e|remember|see|visual|visibility|receive|understand|navigate|know|locate|feel|expect)\\b",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "(?P<end>--)?(?P<ws>[ \\t]*)(?P<linesep>\\r\\n|\\r|\\n)?$",
    dialect = Python
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "(?P<end>--)?(?P<ws>[ \\t]*)(?P<linesep>\\r\\n|\\r|\\n)?$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "--role-file($|=)", dialect = Python);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "--role-file($|=)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "\n            ^\n            (\n                [a-z]:\\\\\n                | \\\\\\\\\n            )\n            ",
    dialect = Python
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "\n            ^\n            (\n                [a-z]:\\\\\n                | \\\\\\\\\n            )\n            ",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "\n    ^\n    [ \\t]*\n    (?: while\n    |   else\n    |   def\n    |   return\n    |   assert\n    |   break\n    |   class\n    |   continue\n    |   elif\n    |   try\n    |   except\n    |   raise\n    |   import\n    |   yield\n    )\n    \\b\n",
    dialect = Python
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "\n    ^\n    [ \\t]*\n    (?: while\n    |   else\n    |   def\n    |   return\n    |   assert\n    |   break\n    |   class\n    |   continue\n    |   elif\n    |   try\n    |   except\n    |   raise\n    |   import\n    |   yield\n    )\n    \\b\n",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "\n            \\b(\n                python_version\n                |python_full_version\n                |os[._]name\n                |sys[._]platform\n                |platform_(release|system)\n                |platform[._](version|machine|python_implementation)\n                |python_implementation\n                |implementation_(name|version)\n                |extras?\n                |dependency_groups\n            )\\b\n        ",
    dialect = Python
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "\n            \\b(\n                python_version\n                |python_full_version\n                |os[._]name\n                |sys[._]platform\n                |platform_(release|system)\n                |platform[._](version|machine|python_implementation)\n                |python_implementation\n                |implementation_(name|version)\n                |extras?\n                |dependency_groups\n            )\\b\n        ",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "\n    \\b(\n    auto|void|bool\n    |signed|unsigned\n    |short|long\n    |char|wchar_t|char(8|16|32)_t\n    |int\n    |__int(64|128)  # extension\n    |float|double\n    |__float80|_Float64x|__float128|_Float128  # extension\n    |_Complex|_Imaginary  # extension\n    )\\b\n    ",
    dialect = Python
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "\n    \\b(\n    auto|void|bool\n    |signed|unsigned\n    |short|long\n    |char|wchar_t|char(8|16|32)_t\n    |int\n    |__int(64|128)  # extension\n    |float|double\n    |__float80|_Float64x|__float128|_Float128  # extension\n    |_Complex|_Imaginary  # extension\n    )\\b\n    ",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "\n    \\b(\n    void|_Bool\n    |signed|unsigned\n    |short|long\n    |char\n    |int\n    |__uint128|__int128\n    |__int(8|16|32|64|128)  # extension\n    |float|double\n    |_Decimal(32|64|128)\n    |_Complex|_Imaginary\n    |__float80|_Float64x|__float128|_Float128|__ibm128  # extension\n    |__fp16  # extension\n    |_Sat|_Fract|fract|_Accum|accum  # extension\n    )\\b\n    ",
    dialect = Python
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "\n    \\b(\n    void|_Bool\n    |signed|unsigned\n    |short|long\n    |char\n    |int\n    |__uint128|__int128\n    |__int(8|16|32|64|128)  # extension\n    |float|double\n    |_Decimal(32|64|128)\n    |_Complex|_Imaginary\n    |__float80|_Float64x|__float128|_Float128|__ibm128  # extension\n    |__fp16  # extension\n    |_Sat|_Fract|fract|_Accum|accum  # extension\n    )\\b\n    ",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "\\.Map(?:Get|Post|Put|Delete|Patch|Methods)\\b",
    dialect = Python
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "\\.Map(?:Get|Post|Put|Delete|Patch|Methods)\\b",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "\\\\(?:times|frac|approx|alpha|beta|gamma|delta|sigma|mu|eta|lambda|theta|sqrt|sum|int|cdot|leq|geq|neq|partial|nabla|infty|log|ln|exp|min|max|pm|mp|forall|exists|in|notin|to|gets|mapsto|rightarrow|Rightarrow|prod|equiv|sim|propto|land|lor|neg|text|mathbf|mathit|mathcal|mathbb)\\b",
    dialect = Python
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "\\\\(?:times|frac|approx|alpha|beta|gamma|delta|sigma|mu|eta|lambda|theta|sqrt|sum|int|cdot|leq|geq|neq|partial|nabla|infty|log|ln|exp|min|max|pm|mp|forall|exists|in|notin|to|gets|mapsto|rightarrow|Rightarrow|prod|equiv|sim|propto|land|lor|neg|text|mathbf|mathit|mathcal|mathbb)\\b",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "(?:^|\\b)(?:lint(?:ing)?|misc|format(?:ting)?|fixes)(?:\\b|$)",
    dialect = Python
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "(?:^|\\b)(?:lint(?:ing)?|misc|format(?:ting)?|fixes)(?:\\b|$)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^[\\\"\\[`\\']|[\\\"\\]`\\']$", dialect = Python);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^[\\\"\\[`\\']|[\\\"\\]`\\']$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^[A-Za-z0-9_\\.]+(weight)|(bias)$",
    dialect = Python
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^[A-Za-z0-9_\\.]+(weight)|(bias)$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^[-0-9._]+|-+$", dialect = Python);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^[-0-9._]+|-+$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^true$|false$", dialect = Python);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^true$|false$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "\\bno alternate route|no other route|only one route\\b",
    dialect = Python
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "\\bno alternate route|no other route|only one route\\b",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "widget$|input$", dialect = Python);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "widget$|input$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
static ENTRIES: [support::Entry; 29usize] = [
    support::Entry {
        local: 0usize,
        index: 9093usize,
        id: "5cbb1fd97df60040",
        pattern: "^(?:CURRENT ROW|GROUP|TIES|NO OTHERS)$",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/sql/compiler.py#L266",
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
        index: 9115usize,
        id: "0ee0664ad692084e",
        pattern: "^(?:RESTRICT|CASCADE|SET NULL|NO ACTION|SET DEFAULT)$",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/sql/compiler.py#L259",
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
        index: 9284usize,
        id: "fd7a9f9b381b300b",
        pattern: "^(?:if |elif |for |def |inherit |default |py:)",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/_build_utils/tempita/_tempita.py#L630",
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
        index: 7728usize,
        id: "4b6ee9f6b2e2fa6e",
        pattern: "\\b(or|and)\\b",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/packaging/_tokenizer.py#L62",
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
        index: 7677usize,
        id: "5addc979ba13a351",
        pattern: "\\b(a|an|the)\\b",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/data/metrics/squad_metrics.py#L40",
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
        index: 7737usize,
        id: "e5f6ed93423687ee",
        pattern: "\\b(public|private|protected)\\b",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/domains/cpp/_ids.py#L268",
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
        index: 14996usize,
        id: "c80b170cc2aa775c",
        pattern: "\\b(sk|rk|pk)_(live|test)_[A-Za-z0-9]{16,}",
        engine: "Python re",
        url: "https://github.com/HarnessLab/claw-code-agent/blob/167571da895b2a1a9e36ecfae2876984cef65e0d/src/agent_session.py#L19",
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
        index: 14995usize,
        id: "f6328ab5a3415811",
        pattern: "\\bsk-(ant|proj|or|live|test)-[A-Za-z0-9_\\-]{8,}",
        engine: "Python re",
        url: "https://github.com/HarnessLab/claw-code-agent/blob/167571da895b2a1a9e36ecfae2876984cef65e0d/src/agent_session.py#L17",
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
        index: 15286usize,
        id: "3f77a52a1603b84c",
        pattern: "\\bno (?:meaningful )?branch(?:es|ing)?\\b",
        engine: "Python re",
        url: "https://github.com/SegfaultEvan/goldeneye-native/blob/1b79448a1a3e28c77e56501c2c5054b8a01a9dc7/tools/audit_constraints_vs_geometry.py#L53",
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
        index: 15205usize,
        id: "5677abc66739e34c",
        pattern: "\\bhello\\b|\\bhi\\b|\\bhey\\b",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L63",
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
        index: 15288usize,
        id: "23aba0f8c56cee8b",
        pattern: "\\bcannot (?:normally )?(?:enter|travel|walk|go)\\b|\\bnever (?:enter|reach)\\b",
        engine: "Python re",
        url: "https://github.com/SegfaultEvan/goldeneye-native/blob/1b79448a1a3e28c77e56501c2c5054b8a01a9dc7/tools/audit_constraints_vs_geometry.py#L56",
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
        index: 15285usize,
        id: "c131fdf0374b53e9",
        pattern: "\\b(?:no lateral|lateral (?:level )?traversal|escape sideways|no lateral movement|sideways)\\b",
        engine: "Python re",
        url: "https://github.com/SegfaultEvan/goldeneye-native/blob/1b79448a1a3e28c77e56501c2c5054b8a01a9dc7/tools/audit_constraints_vs_geometry.py#L50",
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
        index: 15290usize,
        id: "dbee844cc73914ac",
        pattern: "\\b(?:predict|perceive|memori[sz]e|remember|see|visual|visibility|receive|understand|navigate|know|locate|feel|expect)\\b",
        engine: "Python re",
        url: "https://github.com/SegfaultEvan/goldeneye-native/blob/1b79448a1a3e28c77e56501c2c5054b8a01a9dc7/tools/audit_constraints_vs_geometry.py#L70",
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
        index: 1394usize,
        id: "058f78c394e299e8",
        pattern: "(?P<end>--)?(?P<ws>[ \\t]*)(?P<linesep>\\r\\n|\\r|\\n)?$",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/email/feedparser.py#L40",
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
        index: 3342usize,
        id: "0cea93371faa3b26",
        pattern: "--role-file($|=)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/cli/galaxy.py#L571",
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
        index: 26usize,
        id: "914c0b463686b974",
        pattern: "\n            ^\n            (\n                [a-z]:\\\\\n                | \\\\\\\\\n            )\n            ",
        engine: "Python re",
        url: "https://github.com/scrapy/scrapy/blob/eb778e639bef8a497264201f41bc61d014296820/scrapy/utils/url.py#L82",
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
        index: 62usize,
        id: "f2844c226660a612",
        pattern: "\n    ^\n    [ \\t]*\n    (?: while\n    |   else\n    |   def\n    |   return\n    |   assert\n    |   break\n    |   class\n    |   continue\n    |   elif\n    |   try\n    |   except\n    |   raise\n    |   import\n    |   yield\n    )\n    \\b\n",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/idlelib/pyparse.py#L21",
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
        index: 25usize,
        id: "40f93361a4da7da7",
        pattern: "\n            \\b(\n                python_version\n                |python_full_version\n                |os[._]name\n                |sys[._]platform\n                |platform_(release|system)\n                |platform[._](version|machine|python_implementation)\n                |python_implementation\n                |implementation_(name|version)\n                |extras?\n                |dependency_groups\n            )\\b\n        ",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/packaging/_tokenizer.py#L65",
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
        index: 56usize,
        id: "57f313a7184ebbc2",
        pattern: "\n    \\b(\n    auto|void|bool\n    |signed|unsigned\n    |short|long\n    |char|wchar_t|char(8|16|32)_t\n    |int\n    |__int(64|128)  # extension\n    |float|double\n    |__float80|_Float64x|__float128|_Float128  # extension\n    |_Complex|_Imaginary  # extension\n    )\\b\n    ",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/domains/cpp/_ids.py#L320",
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
        index: 57usize,
        id: "d8afa8526975babd",
        pattern: "\n    \\b(\n    void|_Bool\n    |signed|unsigned\n    |short|long\n    |char\n    |int\n    |__uint128|__int128\n    |__int(8|16|32|64|128)  # extension\n    |float|double\n    |_Decimal(32|64|128)\n    |_Complex|_Imaginary\n    |__float80|_Float64x|__float128|_Float128|__ibm128  # extension\n    |__fp16  # extension\n    |_Sat|_Fract|fract|_Accum|accum  # extension\n    )\\b\n    ",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/domains/c/_ids.py#L104",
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
        index: 15491usize,
        id: "de25c27826368bdf",
        pattern: "\\.Map(?:Get|Post|Put|Delete|Patch|Methods)\\b",
        engine: "Python re",
        url: "https://github.com/causa-prima/mahl/blob/a60fe83defa9c0aca85ee8a990cc1e97c5bd896f/.claude/hooks/checks/primitives.py#L48",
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
        index: 15060usize,
        id: "3a317322f5396bc4",
        pattern: "\\\\(?:times|frac|approx|alpha|beta|gamma|delta|sigma|mu|eta|lambda|theta|sqrt|sum|int|cdot|leq|geq|neq|partial|nabla|infty|log|ln|exp|min|max|pm|mp|forall|exists|in|notin|to|gets|mapsto|rightarrow|Rightarrow|prod|equiv|sim|propto|land|lor|neg|text|mathbf|mathit|mathcal|mathbb)\\b",
        engine: "Python re",
        url: "https://github.com/harvard-edge/cs249r_book/blob/2b2b91b900f44476835c24183938dc0f0c617b9e/tools/audit/audit_math_pdf.py#L50",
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
        index: 1063usize,
        id: "1c023f9da09a3254",
        pattern: "(?:^|\\b)(?:lint(?:ing)?|misc|format(?:ting)?|fixes)(?:\\b|$)",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/devscripts/make_changelog.py#L120",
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
        index: 11228usize,
        id: "c9159fe533b13c0f",
        pattern: "^[\\\"\\[`\\']|[\\\"\\]`\\']$",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/dialects/sqlite/base.py#L2665",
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
        index: 11185usize,
        id: "8c6a18c23c5d8688",
        pattern: "^[A-Za-z0-9_\\.]+(weight)|(bias)$",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/modeling_utils.py#L2568",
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
        index: 10997usize,
        id: "3d36c59b6cb9a32e",
        pattern: "^[-0-9._]+|-+$",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/util/nodes.py#L565",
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
        index: 14925usize,
        id: "d5f57d539c3a8f70",
        pattern: "^true$|false$",
        engine: "Python re",
        url: "https://github.com/firebreath/FireBreath/blob/d79534ef5a91d78debd7b102a640ff7857750e48/fbgen/gen_templates.py#L92",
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
        index: 15287usize,
        id: "816bd6d860b1d33a",
        pattern: "\\bno alternate route|no other route|only one route\\b",
        engine: "Python re",
        url: "https://github.com/SegfaultEvan/goldeneye-native/blob/1b79448a1a3e28c77e56501c2c5054b8a01a9dc7/tools/audit_constraints_vs_geometry.py#L54",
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
        index: 13907usize,
        id: "f1237d6861cc99c5",
        pattern: "widget$|input$",
        engine: "Python re",
        url: "https://github.com/django/django/blob/0b40210e4808937a7c0922e8b7502bff4752faa3/django/forms/boundfield.py#L320",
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
];
mod measurements {
    use super::*;
    fn setup_native_5cbb1fd97df60040(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5CBB1FD97DF60040,
        GROUP_NAME,
        "count_python_current_row_group_ties_5cbb1fd97df60040"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5cbb1fd97df60040)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5cbb1fd97df60040)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5cbb1fd97df60040)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5cbb1fd97df60040)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5cbb1fd97df60040)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5cbb1fd97df60040)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5cbb1fd97df60040)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5cbb1fd97df60040)]
    #[bench::space_run(args = (8usize), setup = setup_native_5cbb1fd97df60040)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5cbb1fd97df60040)]
    #[bench::alternating(args = (10usize), setup = setup_native_5cbb1fd97df60040)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5cbb1fd97df60040)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5cbb1fd97df60040)]
    fn native_5cbb1fd97df60040(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5cbb1fd97df60040"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5cbb1fd97df60040(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5CBB1FD97DF60040,
        GROUP_NAME,
        "count_rust_current_row_group_ties_5cbb1fd97df60040"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5cbb1fd97df60040)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5cbb1fd97df60040)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5cbb1fd97df60040)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5cbb1fd97df60040)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5cbb1fd97df60040)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5cbb1fd97df60040)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5cbb1fd97df60040)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5cbb1fd97df60040)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5cbb1fd97df60040)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5cbb1fd97df60040)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5cbb1fd97df60040)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5cbb1fd97df60040)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5cbb1fd97df60040)]
    fn rust_5cbb1fd97df60040(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5cbb1fd97df60040"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5cbb1fd97df60040(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5CBB1FD97DF60040,
        GROUP_NAME,
        "count_rust_current_row_group_ties_5cbb1fd97df60040"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5cbb1fd97df60040)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5cbb1fd97df60040)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5cbb1fd97df60040)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5cbb1fd97df60040)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5cbb1fd97df60040)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5cbb1fd97df60040)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5cbb1fd97df60040)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5cbb1fd97df60040)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5cbb1fd97df60040)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5cbb1fd97df60040)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5cbb1fd97df60040)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5cbb1fd97df60040)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5cbb1fd97df60040)]
    fn reference_5cbb1fd97df60040(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5cbb1fd97df60040"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0ee0664ad692084e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0EE0664AD692084E,
        GROUP_NAME,
        "count_python_restrict_cascade_set_null_0ee0664ad692084e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0ee0664ad692084e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0ee0664ad692084e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0ee0664ad692084e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0ee0664ad692084e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0ee0664ad692084e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0ee0664ad692084e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0ee0664ad692084e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0ee0664ad692084e)]
    #[bench::space_run(args = (8usize), setup = setup_native_0ee0664ad692084e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0ee0664ad692084e)]
    #[bench::alternating(args = (10usize), setup = setup_native_0ee0664ad692084e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0ee0664ad692084e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0ee0664ad692084e)]
    fn native_0ee0664ad692084e(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0ee0664ad692084e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0ee0664ad692084e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0EE0664AD692084E,
        GROUP_NAME,
        "count_rust_restrict_cascade_set_null_0ee0664ad692084e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0ee0664ad692084e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0ee0664ad692084e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0ee0664ad692084e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0ee0664ad692084e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0ee0664ad692084e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0ee0664ad692084e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0ee0664ad692084e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0ee0664ad692084e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0ee0664ad692084e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0ee0664ad692084e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0ee0664ad692084e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0ee0664ad692084e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0ee0664ad692084e)]
    fn rust_0ee0664ad692084e(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0ee0664ad692084e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0ee0664ad692084e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0EE0664AD692084E,
        GROUP_NAME,
        "count_rust_restrict_cascade_set_null_0ee0664ad692084e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0ee0664ad692084e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0ee0664ad692084e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0ee0664ad692084e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0ee0664ad692084e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0ee0664ad692084e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0ee0664ad692084e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0ee0664ad692084e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0ee0664ad692084e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0ee0664ad692084e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0ee0664ad692084e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0ee0664ad692084e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0ee0664ad692084e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0ee0664ad692084e)]
    fn reference_0ee0664ad692084e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0ee0664ad692084e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fd7a9f9b381b300b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FD7A9F9B381B300B,
        GROUP_NAME,
        "count_rust_if_elif_for_def_fd7a9f9b381b300b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fd7a9f9b381b300b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fd7a9f9b381b300b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fd7a9f9b381b300b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fd7a9f9b381b300b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fd7a9f9b381b300b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fd7a9f9b381b300b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fd7a9f9b381b300b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fd7a9f9b381b300b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fd7a9f9b381b300b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fd7a9f9b381b300b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fd7a9f9b381b300b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fd7a9f9b381b300b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fd7a9f9b381b300b)]
    fn rust_fd7a9f9b381b300b(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fd7a9f9b381b300b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fd7a9f9b381b300b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FD7A9F9B381B300B,
        GROUP_NAME,
        "count_rust_if_elif_for_def_fd7a9f9b381b300b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fd7a9f9b381b300b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fd7a9f9b381b300b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fd7a9f9b381b300b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fd7a9f9b381b300b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fd7a9f9b381b300b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fd7a9f9b381b300b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fd7a9f9b381b300b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fd7a9f9b381b300b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fd7a9f9b381b300b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fd7a9f9b381b300b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fd7a9f9b381b300b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fd7a9f9b381b300b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fd7a9f9b381b300b)]
    fn reference_fd7a9f9b381b300b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fd7a9f9b381b300b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4b6ee9f6b2e2fa6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4B6EE9F6B2E2FA6E,
        GROUP_NAME,
        "count_python_b_or_and_b_4b6ee9f6b2e2fa6e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4b6ee9f6b2e2fa6e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4b6ee9f6b2e2fa6e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4b6ee9f6b2e2fa6e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4b6ee9f6b2e2fa6e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4b6ee9f6b2e2fa6e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4b6ee9f6b2e2fa6e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4b6ee9f6b2e2fa6e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4b6ee9f6b2e2fa6e)]
    #[bench::space_run(args = (8usize), setup = setup_native_4b6ee9f6b2e2fa6e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4b6ee9f6b2e2fa6e)]
    #[bench::alternating(args = (10usize), setup = setup_native_4b6ee9f6b2e2fa6e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4b6ee9f6b2e2fa6e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4b6ee9f6b2e2fa6e)]
    fn native_4b6ee9f6b2e2fa6e(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4b6ee9f6b2e2fa6e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4b6ee9f6b2e2fa6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4B6EE9F6B2E2FA6E,
        GROUP_NAME,
        "count_rust_b_or_and_b_4b6ee9f6b2e2fa6e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4b6ee9f6b2e2fa6e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4b6ee9f6b2e2fa6e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4b6ee9f6b2e2fa6e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4b6ee9f6b2e2fa6e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4b6ee9f6b2e2fa6e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4b6ee9f6b2e2fa6e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4b6ee9f6b2e2fa6e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4b6ee9f6b2e2fa6e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4b6ee9f6b2e2fa6e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4b6ee9f6b2e2fa6e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4b6ee9f6b2e2fa6e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4b6ee9f6b2e2fa6e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4b6ee9f6b2e2fa6e)]
    fn rust_4b6ee9f6b2e2fa6e(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4b6ee9f6b2e2fa6e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4b6ee9f6b2e2fa6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4B6EE9F6B2E2FA6E,
        GROUP_NAME,
        "count_rust_b_or_and_b_4b6ee9f6b2e2fa6e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4b6ee9f6b2e2fa6e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4b6ee9f6b2e2fa6e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4b6ee9f6b2e2fa6e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4b6ee9f6b2e2fa6e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4b6ee9f6b2e2fa6e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4b6ee9f6b2e2fa6e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4b6ee9f6b2e2fa6e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4b6ee9f6b2e2fa6e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4b6ee9f6b2e2fa6e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4b6ee9f6b2e2fa6e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4b6ee9f6b2e2fa6e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4b6ee9f6b2e2fa6e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4b6ee9f6b2e2fa6e)]
    fn reference_4b6ee9f6b2e2fa6e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4b6ee9f6b2e2fa6e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5addc979ba13a351(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5ADDC979BA13A351,
        GROUP_NAME,
        "count_python_b_a_an_the_5addc979ba13a351"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5addc979ba13a351)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5addc979ba13a351)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5addc979ba13a351)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5addc979ba13a351)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5addc979ba13a351)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5addc979ba13a351)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5addc979ba13a351)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5addc979ba13a351)]
    #[bench::space_run(args = (8usize), setup = setup_native_5addc979ba13a351)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5addc979ba13a351)]
    #[bench::alternating(args = (10usize), setup = setup_native_5addc979ba13a351)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5addc979ba13a351)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5addc979ba13a351)]
    fn native_5addc979ba13a351(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5addc979ba13a351"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5addc979ba13a351(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5ADDC979BA13A351,
        GROUP_NAME,
        "count_rust_b_a_an_the_5addc979ba13a351"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5addc979ba13a351)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5addc979ba13a351)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5addc979ba13a351)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5addc979ba13a351)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5addc979ba13a351)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5addc979ba13a351)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5addc979ba13a351)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5addc979ba13a351)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5addc979ba13a351)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5addc979ba13a351)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5addc979ba13a351)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5addc979ba13a351)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5addc979ba13a351)]
    fn rust_5addc979ba13a351(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5addc979ba13a351"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5addc979ba13a351(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5ADDC979BA13A351,
        GROUP_NAME,
        "count_rust_b_a_an_the_5addc979ba13a351"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5addc979ba13a351)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5addc979ba13a351)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5addc979ba13a351)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5addc979ba13a351)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5addc979ba13a351)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5addc979ba13a351)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5addc979ba13a351)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5addc979ba13a351)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5addc979ba13a351)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5addc979ba13a351)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5addc979ba13a351)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5addc979ba13a351)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5addc979ba13a351)]
    fn reference_5addc979ba13a351(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5addc979ba13a351"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e5f6ed93423687ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E5F6ED93423687EE,
        GROUP_NAME,
        "count_python_b_public_private_protected_e5f6ed93423687ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e5f6ed93423687ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e5f6ed93423687ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e5f6ed93423687ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e5f6ed93423687ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e5f6ed93423687ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e5f6ed93423687ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e5f6ed93423687ee)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e5f6ed93423687ee)]
    #[bench::space_run(args = (8usize), setup = setup_native_e5f6ed93423687ee)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e5f6ed93423687ee)]
    #[bench::alternating(args = (10usize), setup = setup_native_e5f6ed93423687ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e5f6ed93423687ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e5f6ed93423687ee)]
    fn native_e5f6ed93423687ee(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e5f6ed93423687ee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e5f6ed93423687ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E5F6ED93423687EE,
        GROUP_NAME,
        "count_rust_b_public_private_protected_e5f6ed93423687ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e5f6ed93423687ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e5f6ed93423687ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e5f6ed93423687ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e5f6ed93423687ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e5f6ed93423687ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e5f6ed93423687ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e5f6ed93423687ee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e5f6ed93423687ee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e5f6ed93423687ee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e5f6ed93423687ee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e5f6ed93423687ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e5f6ed93423687ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e5f6ed93423687ee)]
    fn rust_e5f6ed93423687ee(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e5f6ed93423687ee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e5f6ed93423687ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E5F6ED93423687EE,
        GROUP_NAME,
        "count_rust_b_public_private_protected_e5f6ed93423687ee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e5f6ed93423687ee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e5f6ed93423687ee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e5f6ed93423687ee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e5f6ed93423687ee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e5f6ed93423687ee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e5f6ed93423687ee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e5f6ed93423687ee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e5f6ed93423687ee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e5f6ed93423687ee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e5f6ed93423687ee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e5f6ed93423687ee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e5f6ed93423687ee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e5f6ed93423687ee)]
    fn reference_e5f6ed93423687ee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e5f6ed93423687ee"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c80b170cc2aa775c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C80B170CC2AA775C,
        GROUP_NAME,
        "count_python_b_sk_rk_pk_c80b170cc2aa775c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c80b170cc2aa775c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c80b170cc2aa775c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c80b170cc2aa775c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c80b170cc2aa775c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c80b170cc2aa775c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c80b170cc2aa775c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c80b170cc2aa775c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c80b170cc2aa775c)]
    #[bench::space_run(args = (8usize), setup = setup_native_c80b170cc2aa775c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c80b170cc2aa775c)]
    #[bench::alternating(args = (10usize), setup = setup_native_c80b170cc2aa775c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c80b170cc2aa775c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c80b170cc2aa775c)]
    fn native_c80b170cc2aa775c(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c80b170cc2aa775c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c80b170cc2aa775c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C80B170CC2AA775C,
        GROUP_NAME,
        "count_rust_b_sk_rk_pk_c80b170cc2aa775c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c80b170cc2aa775c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c80b170cc2aa775c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c80b170cc2aa775c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c80b170cc2aa775c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c80b170cc2aa775c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c80b170cc2aa775c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c80b170cc2aa775c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c80b170cc2aa775c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c80b170cc2aa775c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c80b170cc2aa775c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c80b170cc2aa775c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c80b170cc2aa775c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c80b170cc2aa775c)]
    fn rust_c80b170cc2aa775c(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c80b170cc2aa775c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c80b170cc2aa775c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C80B170CC2AA775C,
        GROUP_NAME,
        "count_rust_b_sk_rk_pk_c80b170cc2aa775c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c80b170cc2aa775c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c80b170cc2aa775c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c80b170cc2aa775c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c80b170cc2aa775c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c80b170cc2aa775c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c80b170cc2aa775c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c80b170cc2aa775c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c80b170cc2aa775c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c80b170cc2aa775c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c80b170cc2aa775c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c80b170cc2aa775c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c80b170cc2aa775c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c80b170cc2aa775c)]
    fn reference_c80b170cc2aa775c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c80b170cc2aa775c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f6328ab5a3415811(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F6328AB5A3415811,
        GROUP_NAME,
        "count_python_bsk_ant_proj_or_f6328ab5a3415811"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f6328ab5a3415811)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f6328ab5a3415811)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f6328ab5a3415811)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f6328ab5a3415811)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f6328ab5a3415811)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f6328ab5a3415811)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f6328ab5a3415811)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f6328ab5a3415811)]
    #[bench::space_run(args = (8usize), setup = setup_native_f6328ab5a3415811)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f6328ab5a3415811)]
    #[bench::alternating(args = (10usize), setup = setup_native_f6328ab5a3415811)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f6328ab5a3415811)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f6328ab5a3415811)]
    fn native_f6328ab5a3415811(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f6328ab5a3415811"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f6328ab5a3415811(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F6328AB5A3415811,
        GROUP_NAME,
        "count_rust_bsk_ant_proj_or_f6328ab5a3415811"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f6328ab5a3415811)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f6328ab5a3415811)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f6328ab5a3415811)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f6328ab5a3415811)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f6328ab5a3415811)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f6328ab5a3415811)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f6328ab5a3415811)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f6328ab5a3415811)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f6328ab5a3415811)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f6328ab5a3415811)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f6328ab5a3415811)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f6328ab5a3415811)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f6328ab5a3415811)]
    fn rust_f6328ab5a3415811(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f6328ab5a3415811"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f6328ab5a3415811(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F6328AB5A3415811,
        GROUP_NAME,
        "count_rust_bsk_ant_proj_or_f6328ab5a3415811"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f6328ab5a3415811)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f6328ab5a3415811)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f6328ab5a3415811)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f6328ab5a3415811)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f6328ab5a3415811)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f6328ab5a3415811)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f6328ab5a3415811)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f6328ab5a3415811)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f6328ab5a3415811)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f6328ab5a3415811)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f6328ab5a3415811)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f6328ab5a3415811)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f6328ab5a3415811)]
    fn reference_f6328ab5a3415811(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f6328ab5a3415811"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3f77a52a1603b84c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3F77A52A1603B84C,
        GROUP_NAME,
        "count_python_bno_meaningful_branch_es_3f77a52a1603b84c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3f77a52a1603b84c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3f77a52a1603b84c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3f77a52a1603b84c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3f77a52a1603b84c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3f77a52a1603b84c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3f77a52a1603b84c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3f77a52a1603b84c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3f77a52a1603b84c)]
    #[bench::space_run(args = (8usize), setup = setup_native_3f77a52a1603b84c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3f77a52a1603b84c)]
    #[bench::alternating(args = (10usize), setup = setup_native_3f77a52a1603b84c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3f77a52a1603b84c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3f77a52a1603b84c)]
    fn native_3f77a52a1603b84c(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3f77a52a1603b84c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3f77a52a1603b84c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3F77A52A1603B84C,
        GROUP_NAME,
        "count_rust_bno_meaningful_branch_es_3f77a52a1603b84c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3f77a52a1603b84c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3f77a52a1603b84c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3f77a52a1603b84c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3f77a52a1603b84c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3f77a52a1603b84c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3f77a52a1603b84c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3f77a52a1603b84c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3f77a52a1603b84c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3f77a52a1603b84c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3f77a52a1603b84c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3f77a52a1603b84c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3f77a52a1603b84c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3f77a52a1603b84c)]
    fn rust_3f77a52a1603b84c(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3f77a52a1603b84c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3f77a52a1603b84c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3F77A52A1603B84C,
        GROUP_NAME,
        "count_rust_bno_meaningful_branch_es_3f77a52a1603b84c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3f77a52a1603b84c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3f77a52a1603b84c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3f77a52a1603b84c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3f77a52a1603b84c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3f77a52a1603b84c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3f77a52a1603b84c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3f77a52a1603b84c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3f77a52a1603b84c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3f77a52a1603b84c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3f77a52a1603b84c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3f77a52a1603b84c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3f77a52a1603b84c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3f77a52a1603b84c)]
    fn reference_3f77a52a1603b84c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3f77a52a1603b84c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5677abc66739e34c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5677ABC66739E34C,
        GROUP_NAME,
        "count_python_bhello_b_bhi_b_5677abc66739e34c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5677abc66739e34c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5677abc66739e34c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5677abc66739e34c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5677abc66739e34c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5677abc66739e34c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5677abc66739e34c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5677abc66739e34c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5677abc66739e34c)]
    #[bench::space_run(args = (8usize), setup = setup_native_5677abc66739e34c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5677abc66739e34c)]
    #[bench::alternating(args = (10usize), setup = setup_native_5677abc66739e34c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5677abc66739e34c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5677abc66739e34c)]
    fn native_5677abc66739e34c(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5677abc66739e34c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5677abc66739e34c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5677ABC66739E34C,
        GROUP_NAME,
        "count_rust_bhello_b_bhi_b_5677abc66739e34c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5677abc66739e34c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5677abc66739e34c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5677abc66739e34c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5677abc66739e34c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5677abc66739e34c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5677abc66739e34c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5677abc66739e34c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5677abc66739e34c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5677abc66739e34c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5677abc66739e34c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5677abc66739e34c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5677abc66739e34c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5677abc66739e34c)]
    fn rust_5677abc66739e34c(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5677abc66739e34c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5677abc66739e34c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5677ABC66739E34C,
        GROUP_NAME,
        "count_rust_bhello_b_bhi_b_5677abc66739e34c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5677abc66739e34c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5677abc66739e34c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5677abc66739e34c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5677abc66739e34c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5677abc66739e34c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5677abc66739e34c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5677abc66739e34c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5677abc66739e34c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5677abc66739e34c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5677abc66739e34c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5677abc66739e34c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5677abc66739e34c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5677abc66739e34c)]
    fn reference_5677abc66739e34c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5677abc66739e34c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_23aba0f8c56cee8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_23ABA0F8C56CEE8B,
        GROUP_NAME,
        "count_python_bcannot_normally_enter_trave_23aba0f8c56cee8b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_23aba0f8c56cee8b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_23aba0f8c56cee8b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_23aba0f8c56cee8b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_23aba0f8c56cee8b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_23aba0f8c56cee8b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_23aba0f8c56cee8b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_23aba0f8c56cee8b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_23aba0f8c56cee8b)]
    #[bench::space_run(args = (8usize), setup = setup_native_23aba0f8c56cee8b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_23aba0f8c56cee8b)]
    #[bench::alternating(args = (10usize), setup = setup_native_23aba0f8c56cee8b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_23aba0f8c56cee8b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_23aba0f8c56cee8b)]
    fn native_23aba0f8c56cee8b(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_23aba0f8c56cee8b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_23aba0f8c56cee8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_23ABA0F8C56CEE8B,
        GROUP_NAME,
        "count_rust_bcannot_normally_enter_trave_23aba0f8c56cee8b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_23aba0f8c56cee8b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_23aba0f8c56cee8b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_23aba0f8c56cee8b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_23aba0f8c56cee8b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_23aba0f8c56cee8b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_23aba0f8c56cee8b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_23aba0f8c56cee8b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_23aba0f8c56cee8b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_23aba0f8c56cee8b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_23aba0f8c56cee8b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_23aba0f8c56cee8b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_23aba0f8c56cee8b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_23aba0f8c56cee8b)]
    fn rust_23aba0f8c56cee8b(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_23aba0f8c56cee8b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_23aba0f8c56cee8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_23ABA0F8C56CEE8B,
        GROUP_NAME,
        "count_rust_bcannot_normally_enter_trave_23aba0f8c56cee8b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_23aba0f8c56cee8b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_23aba0f8c56cee8b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_23aba0f8c56cee8b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_23aba0f8c56cee8b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_23aba0f8c56cee8b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_23aba0f8c56cee8b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_23aba0f8c56cee8b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_23aba0f8c56cee8b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_23aba0f8c56cee8b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_23aba0f8c56cee8b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_23aba0f8c56cee8b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_23aba0f8c56cee8b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_23aba0f8c56cee8b)]
    fn reference_23aba0f8c56cee8b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_23aba0f8c56cee8b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c131fdf0374b53e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C131FDF0374B53E9,
        GROUP_NAME,
        "count_python_b_no_lateral_lateral_c131fdf0374b53e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c131fdf0374b53e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c131fdf0374b53e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c131fdf0374b53e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c131fdf0374b53e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c131fdf0374b53e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c131fdf0374b53e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c131fdf0374b53e9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c131fdf0374b53e9)]
    #[bench::space_run(args = (8usize), setup = setup_native_c131fdf0374b53e9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c131fdf0374b53e9)]
    #[bench::alternating(args = (10usize), setup = setup_native_c131fdf0374b53e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c131fdf0374b53e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c131fdf0374b53e9)]
    fn native_c131fdf0374b53e9(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c131fdf0374b53e9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c131fdf0374b53e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C131FDF0374B53E9,
        GROUP_NAME,
        "count_rust_b_no_lateral_lateral_c131fdf0374b53e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c131fdf0374b53e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c131fdf0374b53e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c131fdf0374b53e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c131fdf0374b53e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c131fdf0374b53e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c131fdf0374b53e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c131fdf0374b53e9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c131fdf0374b53e9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c131fdf0374b53e9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c131fdf0374b53e9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c131fdf0374b53e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c131fdf0374b53e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c131fdf0374b53e9)]
    fn rust_c131fdf0374b53e9(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c131fdf0374b53e9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c131fdf0374b53e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C131FDF0374B53E9,
        GROUP_NAME,
        "count_rust_b_no_lateral_lateral_c131fdf0374b53e9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c131fdf0374b53e9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c131fdf0374b53e9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c131fdf0374b53e9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c131fdf0374b53e9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c131fdf0374b53e9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c131fdf0374b53e9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c131fdf0374b53e9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c131fdf0374b53e9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c131fdf0374b53e9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c131fdf0374b53e9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c131fdf0374b53e9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c131fdf0374b53e9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c131fdf0374b53e9)]
    fn reference_c131fdf0374b53e9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c131fdf0374b53e9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dbee844cc73914ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DBEE844CC73914AC,
        GROUP_NAME,
        "count_python_b_predict_perceive_memori_dbee844cc73914ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dbee844cc73914ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dbee844cc73914ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dbee844cc73914ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dbee844cc73914ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dbee844cc73914ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dbee844cc73914ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dbee844cc73914ac)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dbee844cc73914ac)]
    #[bench::space_run(args = (8usize), setup = setup_native_dbee844cc73914ac)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dbee844cc73914ac)]
    #[bench::alternating(args = (10usize), setup = setup_native_dbee844cc73914ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dbee844cc73914ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dbee844cc73914ac)]
    fn native_dbee844cc73914ac(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dbee844cc73914ac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dbee844cc73914ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DBEE844CC73914AC,
        GROUP_NAME,
        "count_rust_b_predict_perceive_memori_dbee844cc73914ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dbee844cc73914ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dbee844cc73914ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dbee844cc73914ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dbee844cc73914ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dbee844cc73914ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dbee844cc73914ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dbee844cc73914ac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dbee844cc73914ac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dbee844cc73914ac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dbee844cc73914ac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dbee844cc73914ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dbee844cc73914ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dbee844cc73914ac)]
    fn rust_dbee844cc73914ac(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dbee844cc73914ac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dbee844cc73914ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DBEE844CC73914AC,
        GROUP_NAME,
        "count_rust_b_predict_perceive_memori_dbee844cc73914ac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dbee844cc73914ac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dbee844cc73914ac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dbee844cc73914ac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dbee844cc73914ac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dbee844cc73914ac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dbee844cc73914ac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dbee844cc73914ac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dbee844cc73914ac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dbee844cc73914ac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dbee844cc73914ac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dbee844cc73914ac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dbee844cc73914ac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dbee844cc73914ac)]
    fn reference_dbee844cc73914ac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dbee844cc73914ac"
        );
        std::hint::black_box(result)
    }
    fn setup_native_058f78c394e299e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_058F78C394E299E8,
        GROUP_NAME,
        "count_python_p_end_p_ws_058f78c394e299e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_058f78c394e299e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_058f78c394e299e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_058f78c394e299e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_058f78c394e299e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_058f78c394e299e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_058f78c394e299e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_058f78c394e299e8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_058f78c394e299e8)]
    #[bench::space_run(args = (8usize), setup = setup_native_058f78c394e299e8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_058f78c394e299e8)]
    #[bench::alternating(args = (10usize), setup = setup_native_058f78c394e299e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_058f78c394e299e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_058f78c394e299e8)]
    fn native_058f78c394e299e8(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_058f78c394e299e8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_058f78c394e299e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_058F78C394E299E8,
        GROUP_NAME,
        "count_rust_p_end_p_ws_058f78c394e299e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_058f78c394e299e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_058f78c394e299e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_058f78c394e299e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_058f78c394e299e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_058f78c394e299e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_058f78c394e299e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_058f78c394e299e8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_058f78c394e299e8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_058f78c394e299e8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_058f78c394e299e8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_058f78c394e299e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_058f78c394e299e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_058f78c394e299e8)]
    fn rust_058f78c394e299e8(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_058f78c394e299e8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_058f78c394e299e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_058F78C394E299E8,
        GROUP_NAME,
        "count_rust_p_end_p_ws_058f78c394e299e8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_058f78c394e299e8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_058f78c394e299e8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_058f78c394e299e8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_058f78c394e299e8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_058f78c394e299e8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_058f78c394e299e8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_058f78c394e299e8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_058f78c394e299e8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_058f78c394e299e8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_058f78c394e299e8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_058f78c394e299e8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_058f78c394e299e8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_058f78c394e299e8)]
    fn reference_058f78c394e299e8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_058f78c394e299e8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0cea93371faa3b26(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0CEA93371FAA3B26,
        GROUP_NAME,
        "count_python_role_file_0cea93371faa3b26"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0cea93371faa3b26)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0cea93371faa3b26)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0cea93371faa3b26)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0cea93371faa3b26)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0cea93371faa3b26)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0cea93371faa3b26)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0cea93371faa3b26)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0cea93371faa3b26)]
    #[bench::space_run(args = (8usize), setup = setup_native_0cea93371faa3b26)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0cea93371faa3b26)]
    #[bench::alternating(args = (10usize), setup = setup_native_0cea93371faa3b26)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0cea93371faa3b26)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0cea93371faa3b26)]
    fn native_0cea93371faa3b26(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0cea93371faa3b26"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0cea93371faa3b26(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0CEA93371FAA3B26,
        GROUP_NAME,
        "count_rust_role_file_0cea93371faa3b26"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0cea93371faa3b26)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0cea93371faa3b26)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0cea93371faa3b26)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0cea93371faa3b26)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0cea93371faa3b26)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0cea93371faa3b26)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0cea93371faa3b26)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0cea93371faa3b26)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0cea93371faa3b26)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0cea93371faa3b26)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0cea93371faa3b26)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0cea93371faa3b26)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0cea93371faa3b26)]
    fn rust_0cea93371faa3b26(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0cea93371faa3b26"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0cea93371faa3b26(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0CEA93371FAA3B26,
        GROUP_NAME,
        "count_rust_role_file_0cea93371faa3b26"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0cea93371faa3b26)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0cea93371faa3b26)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0cea93371faa3b26)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0cea93371faa3b26)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0cea93371faa3b26)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0cea93371faa3b26)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0cea93371faa3b26)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0cea93371faa3b26)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0cea93371faa3b26)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0cea93371faa3b26)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0cea93371faa3b26)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0cea93371faa3b26)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0cea93371faa3b26)]
    fn reference_0cea93371faa3b26(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0cea93371faa3b26"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_914c0b463686b974(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_914C0B463686B974, GROUP_NAME, "count_rust_a_z_914c0b463686b974")]
    #[bench::empty(args = (0usize), setup = setup_rust_914c0b463686b974)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_914c0b463686b974)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_914c0b463686b974)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_914c0b463686b974)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_914c0b463686b974)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_914c0b463686b974)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_914c0b463686b974)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_914c0b463686b974)]
    #[bench::space_run(args = (8usize), setup = setup_rust_914c0b463686b974)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_914c0b463686b974)]
    #[bench::alternating(args = (10usize), setup = setup_rust_914c0b463686b974)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_914c0b463686b974)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_914c0b463686b974)]
    fn rust_914c0b463686b974(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_914c0b463686b974"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_914c0b463686b974(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_914C0B463686B974,
        GROUP_NAME,
        "count_rust_a_z_914c0b463686b974"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_914c0b463686b974)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_914c0b463686b974)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_914c0b463686b974)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_914c0b463686b974)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_914c0b463686b974)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_914c0b463686b974)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_914c0b463686b974)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_914c0b463686b974)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_914c0b463686b974)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_914c0b463686b974)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_914c0b463686b974)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_914c0b463686b974)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_914c0b463686b974)]
    fn reference_914c0b463686b974(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_914c0b463686b974"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f2844c226660a612(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F2844C226660A612,
        GROUP_NAME,
        "count_rust_t_while_else_def_f2844c226660a612"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f2844c226660a612)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f2844c226660a612)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f2844c226660a612)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f2844c226660a612)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f2844c226660a612)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f2844c226660a612)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f2844c226660a612)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f2844c226660a612)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f2844c226660a612)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f2844c226660a612)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f2844c226660a612)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f2844c226660a612)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f2844c226660a612)]
    fn rust_f2844c226660a612(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f2844c226660a612"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f2844c226660a612(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F2844C226660A612,
        GROUP_NAME,
        "count_rust_t_while_else_def_f2844c226660a612"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f2844c226660a612)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f2844c226660a612)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f2844c226660a612)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f2844c226660a612)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f2844c226660a612)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f2844c226660a612)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f2844c226660a612)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f2844c226660a612)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f2844c226660a612)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f2844c226660a612)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f2844c226660a612)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f2844c226660a612)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f2844c226660a612)]
    fn reference_f2844c226660a612(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f2844c226660a612"
        );
        std::hint::black_box(result)
    }
    fn setup_native_40f93361a4da7da7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_40F93361A4DA7DA7,
        GROUP_NAME,
        "count_python_b_python_version_python_40f93361a4da7da7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_40f93361a4da7da7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_40f93361a4da7da7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_40f93361a4da7da7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_40f93361a4da7da7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_40f93361a4da7da7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_40f93361a4da7da7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_40f93361a4da7da7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_40f93361a4da7da7)]
    #[bench::space_run(args = (8usize), setup = setup_native_40f93361a4da7da7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_40f93361a4da7da7)]
    #[bench::alternating(args = (10usize), setup = setup_native_40f93361a4da7da7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_40f93361a4da7da7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_40f93361a4da7da7)]
    fn native_40f93361a4da7da7(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_40f93361a4da7da7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_40f93361a4da7da7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_40F93361A4DA7DA7,
        GROUP_NAME,
        "count_rust_b_python_version_python_40f93361a4da7da7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_40f93361a4da7da7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_40f93361a4da7da7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_40f93361a4da7da7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_40f93361a4da7da7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_40f93361a4da7da7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_40f93361a4da7da7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_40f93361a4da7da7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_40f93361a4da7da7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_40f93361a4da7da7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_40f93361a4da7da7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_40f93361a4da7da7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_40f93361a4da7da7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_40f93361a4da7da7)]
    fn rust_40f93361a4da7da7(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_40f93361a4da7da7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_40f93361a4da7da7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_40F93361A4DA7DA7,
        GROUP_NAME,
        "count_rust_b_python_version_python_40f93361a4da7da7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_40f93361a4da7da7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_40f93361a4da7da7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_40f93361a4da7da7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_40f93361a4da7da7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_40f93361a4da7da7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_40f93361a4da7da7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_40f93361a4da7da7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_40f93361a4da7da7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_40f93361a4da7da7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_40f93361a4da7da7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_40f93361a4da7da7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_40f93361a4da7da7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_40f93361a4da7da7)]
    fn reference_40f93361a4da7da7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_40f93361a4da7da7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_57f313a7184ebbc2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_57F313A7184EBBC2,
        GROUP_NAME,
        "count_python_b_auto_void_bool_57f313a7184ebbc2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_57f313a7184ebbc2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_57f313a7184ebbc2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_57f313a7184ebbc2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_57f313a7184ebbc2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_57f313a7184ebbc2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_57f313a7184ebbc2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_57f313a7184ebbc2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_57f313a7184ebbc2)]
    #[bench::space_run(args = (8usize), setup = setup_native_57f313a7184ebbc2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_57f313a7184ebbc2)]
    #[bench::alternating(args = (10usize), setup = setup_native_57f313a7184ebbc2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_57f313a7184ebbc2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_57f313a7184ebbc2)]
    fn native_57f313a7184ebbc2(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_57f313a7184ebbc2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_57f313a7184ebbc2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_57F313A7184EBBC2,
        GROUP_NAME,
        "count_rust_b_auto_void_bool_57f313a7184ebbc2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_57f313a7184ebbc2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_57f313a7184ebbc2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_57f313a7184ebbc2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_57f313a7184ebbc2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_57f313a7184ebbc2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_57f313a7184ebbc2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_57f313a7184ebbc2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_57f313a7184ebbc2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_57f313a7184ebbc2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_57f313a7184ebbc2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_57f313a7184ebbc2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_57f313a7184ebbc2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_57f313a7184ebbc2)]
    fn rust_57f313a7184ebbc2(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_57f313a7184ebbc2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_57f313a7184ebbc2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_57F313A7184EBBC2,
        GROUP_NAME,
        "count_rust_b_auto_void_bool_57f313a7184ebbc2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_57f313a7184ebbc2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_57f313a7184ebbc2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_57f313a7184ebbc2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_57f313a7184ebbc2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_57f313a7184ebbc2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_57f313a7184ebbc2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_57f313a7184ebbc2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_57f313a7184ebbc2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_57f313a7184ebbc2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_57f313a7184ebbc2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_57f313a7184ebbc2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_57f313a7184ebbc2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_57f313a7184ebbc2)]
    fn reference_57f313a7184ebbc2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_57f313a7184ebbc2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d8afa8526975babd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D8AFA8526975BABD,
        GROUP_NAME,
        "count_python_b_void_bool_signed_d8afa8526975babd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d8afa8526975babd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d8afa8526975babd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d8afa8526975babd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d8afa8526975babd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d8afa8526975babd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d8afa8526975babd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d8afa8526975babd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d8afa8526975babd)]
    #[bench::space_run(args = (8usize), setup = setup_native_d8afa8526975babd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d8afa8526975babd)]
    #[bench::alternating(args = (10usize), setup = setup_native_d8afa8526975babd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d8afa8526975babd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d8afa8526975babd)]
    fn native_d8afa8526975babd(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d8afa8526975babd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d8afa8526975babd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D8AFA8526975BABD,
        GROUP_NAME,
        "count_rust_b_void_bool_signed_d8afa8526975babd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d8afa8526975babd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d8afa8526975babd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d8afa8526975babd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d8afa8526975babd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d8afa8526975babd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d8afa8526975babd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d8afa8526975babd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d8afa8526975babd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d8afa8526975babd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d8afa8526975babd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d8afa8526975babd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d8afa8526975babd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d8afa8526975babd)]
    fn rust_d8afa8526975babd(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d8afa8526975babd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d8afa8526975babd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D8AFA8526975BABD,
        GROUP_NAME,
        "count_rust_b_void_bool_signed_d8afa8526975babd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d8afa8526975babd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d8afa8526975babd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d8afa8526975babd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d8afa8526975babd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d8afa8526975babd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d8afa8526975babd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d8afa8526975babd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d8afa8526975babd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d8afa8526975babd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d8afa8526975babd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d8afa8526975babd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d8afa8526975babd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d8afa8526975babd)]
    fn reference_d8afa8526975babd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d8afa8526975babd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_de25c27826368bdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DE25C27826368BDF,
        GROUP_NAME,
        "count_python_map_get_post_put_de25c27826368bdf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_de25c27826368bdf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_de25c27826368bdf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_de25c27826368bdf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_de25c27826368bdf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_de25c27826368bdf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_de25c27826368bdf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_de25c27826368bdf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_de25c27826368bdf)]
    #[bench::space_run(args = (8usize), setup = setup_native_de25c27826368bdf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_de25c27826368bdf)]
    #[bench::alternating(args = (10usize), setup = setup_native_de25c27826368bdf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_de25c27826368bdf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_de25c27826368bdf)]
    fn native_de25c27826368bdf(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_de25c27826368bdf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_de25c27826368bdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DE25C27826368BDF,
        GROUP_NAME,
        "count_rust_map_get_post_put_de25c27826368bdf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_de25c27826368bdf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_de25c27826368bdf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_de25c27826368bdf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_de25c27826368bdf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_de25c27826368bdf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_de25c27826368bdf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_de25c27826368bdf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_de25c27826368bdf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_de25c27826368bdf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_de25c27826368bdf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_de25c27826368bdf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_de25c27826368bdf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_de25c27826368bdf)]
    fn rust_de25c27826368bdf(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_de25c27826368bdf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_de25c27826368bdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DE25C27826368BDF,
        GROUP_NAME,
        "count_rust_map_get_post_put_de25c27826368bdf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_de25c27826368bdf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_de25c27826368bdf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_de25c27826368bdf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_de25c27826368bdf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_de25c27826368bdf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_de25c27826368bdf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_de25c27826368bdf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_de25c27826368bdf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_de25c27826368bdf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_de25c27826368bdf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_de25c27826368bdf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_de25c27826368bdf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_de25c27826368bdf)]
    fn reference_de25c27826368bdf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_de25c27826368bdf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3a317322f5396bc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3A317322F5396BC4,
        GROUP_NAME,
        "count_python_times_frac_approx_alpha_3a317322f5396bc4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3a317322f5396bc4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3a317322f5396bc4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3a317322f5396bc4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3a317322f5396bc4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3a317322f5396bc4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3a317322f5396bc4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3a317322f5396bc4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3a317322f5396bc4)]
    #[bench::space_run(args = (8usize), setup = setup_native_3a317322f5396bc4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3a317322f5396bc4)]
    #[bench::alternating(args = (10usize), setup = setup_native_3a317322f5396bc4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3a317322f5396bc4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3a317322f5396bc4)]
    fn native_3a317322f5396bc4(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3a317322f5396bc4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3a317322f5396bc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3A317322F5396BC4,
        GROUP_NAME,
        "count_rust_times_frac_approx_alpha_3a317322f5396bc4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3a317322f5396bc4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3a317322f5396bc4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3a317322f5396bc4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3a317322f5396bc4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3a317322f5396bc4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3a317322f5396bc4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3a317322f5396bc4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3a317322f5396bc4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3a317322f5396bc4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3a317322f5396bc4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3a317322f5396bc4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3a317322f5396bc4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3a317322f5396bc4)]
    fn rust_3a317322f5396bc4(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3a317322f5396bc4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3a317322f5396bc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3A317322F5396BC4,
        GROUP_NAME,
        "count_rust_times_frac_approx_alpha_3a317322f5396bc4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3a317322f5396bc4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3a317322f5396bc4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3a317322f5396bc4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3a317322f5396bc4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3a317322f5396bc4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3a317322f5396bc4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3a317322f5396bc4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3a317322f5396bc4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3a317322f5396bc4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3a317322f5396bc4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3a317322f5396bc4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3a317322f5396bc4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3a317322f5396bc4)]
    fn reference_3a317322f5396bc4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3a317322f5396bc4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1c023f9da09a3254(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1C023F9DA09A3254,
        GROUP_NAME,
        "count_python_b_lint_ing_misc_1c023f9da09a3254"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1c023f9da09a3254)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1c023f9da09a3254)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1c023f9da09a3254)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1c023f9da09a3254)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1c023f9da09a3254)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1c023f9da09a3254)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1c023f9da09a3254)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1c023f9da09a3254)]
    #[bench::space_run(args = (8usize), setup = setup_native_1c023f9da09a3254)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1c023f9da09a3254)]
    #[bench::alternating(args = (10usize), setup = setup_native_1c023f9da09a3254)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1c023f9da09a3254)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1c023f9da09a3254)]
    fn native_1c023f9da09a3254(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1c023f9da09a3254"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1c023f9da09a3254(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1C023F9DA09A3254,
        GROUP_NAME,
        "count_rust_b_lint_ing_misc_1c023f9da09a3254"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1c023f9da09a3254)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1c023f9da09a3254)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1c023f9da09a3254)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1c023f9da09a3254)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1c023f9da09a3254)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1c023f9da09a3254)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1c023f9da09a3254)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1c023f9da09a3254)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1c023f9da09a3254)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1c023f9da09a3254)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1c023f9da09a3254)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1c023f9da09a3254)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1c023f9da09a3254)]
    fn rust_1c023f9da09a3254(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1c023f9da09a3254"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1c023f9da09a3254(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1C023F9DA09A3254,
        GROUP_NAME,
        "count_rust_b_lint_ing_misc_1c023f9da09a3254"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1c023f9da09a3254)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1c023f9da09a3254)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1c023f9da09a3254)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1c023f9da09a3254)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1c023f9da09a3254)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1c023f9da09a3254)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1c023f9da09a3254)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1c023f9da09a3254)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1c023f9da09a3254)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1c023f9da09a3254)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1c023f9da09a3254)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1c023f9da09a3254)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1c023f9da09a3254)]
    fn reference_1c023f9da09a3254(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1c023f9da09a3254"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c9159fe533b13c0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C9159FE533B13C0F,
        GROUP_NAME,
        "count_python_pattern_c9159fe533b13c0f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c9159fe533b13c0f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c9159fe533b13c0f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c9159fe533b13c0f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c9159fe533b13c0f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c9159fe533b13c0f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c9159fe533b13c0f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c9159fe533b13c0f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c9159fe533b13c0f)]
    #[bench::space_run(args = (8usize), setup = setup_native_c9159fe533b13c0f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c9159fe533b13c0f)]
    #[bench::alternating(args = (10usize), setup = setup_native_c9159fe533b13c0f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c9159fe533b13c0f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c9159fe533b13c0f)]
    fn native_c9159fe533b13c0f(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c9159fe533b13c0f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c9159fe533b13c0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C9159FE533B13C0F,
        GROUP_NAME,
        "count_rust_pattern_c9159fe533b13c0f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c9159fe533b13c0f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c9159fe533b13c0f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c9159fe533b13c0f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c9159fe533b13c0f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c9159fe533b13c0f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c9159fe533b13c0f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c9159fe533b13c0f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c9159fe533b13c0f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c9159fe533b13c0f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c9159fe533b13c0f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c9159fe533b13c0f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c9159fe533b13c0f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c9159fe533b13c0f)]
    fn rust_c9159fe533b13c0f(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c9159fe533b13c0f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c9159fe533b13c0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C9159FE533B13C0F,
        GROUP_NAME,
        "count_rust_pattern_c9159fe533b13c0f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c9159fe533b13c0f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c9159fe533b13c0f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c9159fe533b13c0f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c9159fe533b13c0f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c9159fe533b13c0f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c9159fe533b13c0f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c9159fe533b13c0f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c9159fe533b13c0f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c9159fe533b13c0f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c9159fe533b13c0f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c9159fe533b13c0f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c9159fe533b13c0f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c9159fe533b13c0f)]
    fn reference_c9159fe533b13c0f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c9159fe533b13c0f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8c6a18c23c5d8688(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8C6A18C23C5D8688,
        GROUP_NAME,
        "count_python_a_za_z0_9_8c6a18c23c5d8688"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8c6a18c23c5d8688)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8c6a18c23c5d8688)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8c6a18c23c5d8688)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8c6a18c23c5d8688)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8c6a18c23c5d8688)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8c6a18c23c5d8688)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8c6a18c23c5d8688)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8c6a18c23c5d8688)]
    #[bench::space_run(args = (8usize), setup = setup_native_8c6a18c23c5d8688)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8c6a18c23c5d8688)]
    #[bench::alternating(args = (10usize), setup = setup_native_8c6a18c23c5d8688)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8c6a18c23c5d8688)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8c6a18c23c5d8688)]
    fn native_8c6a18c23c5d8688(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8c6a18c23c5d8688"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8c6a18c23c5d8688(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8C6A18C23C5D8688,
        GROUP_NAME,
        "count_rust_a_za_z0_9_8c6a18c23c5d8688"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8c6a18c23c5d8688)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8c6a18c23c5d8688)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8c6a18c23c5d8688)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8c6a18c23c5d8688)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8c6a18c23c5d8688)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8c6a18c23c5d8688)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8c6a18c23c5d8688)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8c6a18c23c5d8688)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8c6a18c23c5d8688)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8c6a18c23c5d8688)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8c6a18c23c5d8688)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8c6a18c23c5d8688)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8c6a18c23c5d8688)]
    fn rust_8c6a18c23c5d8688(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8c6a18c23c5d8688"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8c6a18c23c5d8688(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8C6A18C23C5D8688,
        GROUP_NAME,
        "count_rust_a_za_z0_9_8c6a18c23c5d8688"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8c6a18c23c5d8688)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8c6a18c23c5d8688)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8c6a18c23c5d8688)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8c6a18c23c5d8688)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8c6a18c23c5d8688)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8c6a18c23c5d8688)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8c6a18c23c5d8688)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8c6a18c23c5d8688)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8c6a18c23c5d8688)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8c6a18c23c5d8688)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8c6a18c23c5d8688)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8c6a18c23c5d8688)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8c6a18c23c5d8688)]
    fn reference_8c6a18c23c5d8688(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8c6a18c23c5d8688"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3d36c59b6cb9a32e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3D36C59B6CB9A32E,
        GROUP_NAME,
        "count_python_0_9_3d36c59b6cb9a32e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3d36c59b6cb9a32e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3d36c59b6cb9a32e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3d36c59b6cb9a32e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3d36c59b6cb9a32e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3d36c59b6cb9a32e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3d36c59b6cb9a32e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3d36c59b6cb9a32e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3d36c59b6cb9a32e)]
    #[bench::space_run(args = (8usize), setup = setup_native_3d36c59b6cb9a32e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3d36c59b6cb9a32e)]
    #[bench::alternating(args = (10usize), setup = setup_native_3d36c59b6cb9a32e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3d36c59b6cb9a32e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3d36c59b6cb9a32e)]
    fn native_3d36c59b6cb9a32e(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3d36c59b6cb9a32e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3d36c59b6cb9a32e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3D36C59B6CB9A32E, GROUP_NAME, "count_rust_0_9_3d36c59b6cb9a32e")]
    #[bench::empty(args = (0usize), setup = setup_rust_3d36c59b6cb9a32e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3d36c59b6cb9a32e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3d36c59b6cb9a32e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3d36c59b6cb9a32e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3d36c59b6cb9a32e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3d36c59b6cb9a32e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3d36c59b6cb9a32e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3d36c59b6cb9a32e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3d36c59b6cb9a32e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3d36c59b6cb9a32e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3d36c59b6cb9a32e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3d36c59b6cb9a32e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3d36c59b6cb9a32e)]
    fn rust_3d36c59b6cb9a32e(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3d36c59b6cb9a32e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3d36c59b6cb9a32e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3D36C59B6CB9A32E,
        GROUP_NAME,
        "count_rust_0_9_3d36c59b6cb9a32e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3d36c59b6cb9a32e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3d36c59b6cb9a32e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3d36c59b6cb9a32e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3d36c59b6cb9a32e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3d36c59b6cb9a32e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3d36c59b6cb9a32e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3d36c59b6cb9a32e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3d36c59b6cb9a32e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3d36c59b6cb9a32e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3d36c59b6cb9a32e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3d36c59b6cb9a32e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3d36c59b6cb9a32e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3d36c59b6cb9a32e)]
    fn reference_3d36c59b6cb9a32e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3d36c59b6cb9a32e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d5f57d539c3a8f70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D5F57D539C3A8F70,
        GROUP_NAME,
        "count_python_true_false_d5f57d539c3a8f70"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d5f57d539c3a8f70)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d5f57d539c3a8f70)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d5f57d539c3a8f70)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d5f57d539c3a8f70)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d5f57d539c3a8f70)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d5f57d539c3a8f70)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d5f57d539c3a8f70)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d5f57d539c3a8f70)]
    #[bench::space_run(args = (8usize), setup = setup_native_d5f57d539c3a8f70)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d5f57d539c3a8f70)]
    #[bench::alternating(args = (10usize), setup = setup_native_d5f57d539c3a8f70)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d5f57d539c3a8f70)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d5f57d539c3a8f70)]
    fn native_d5f57d539c3a8f70(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d5f57d539c3a8f70"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d5f57d539c3a8f70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D5F57D539C3A8F70,
        GROUP_NAME,
        "count_rust_true_false_d5f57d539c3a8f70"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d5f57d539c3a8f70)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d5f57d539c3a8f70)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d5f57d539c3a8f70)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d5f57d539c3a8f70)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d5f57d539c3a8f70)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d5f57d539c3a8f70)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d5f57d539c3a8f70)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d5f57d539c3a8f70)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d5f57d539c3a8f70)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d5f57d539c3a8f70)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d5f57d539c3a8f70)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d5f57d539c3a8f70)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d5f57d539c3a8f70)]
    fn rust_d5f57d539c3a8f70(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d5f57d539c3a8f70"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d5f57d539c3a8f70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D5F57D539C3A8F70,
        GROUP_NAME,
        "count_rust_true_false_d5f57d539c3a8f70"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d5f57d539c3a8f70)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d5f57d539c3a8f70)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d5f57d539c3a8f70)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d5f57d539c3a8f70)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d5f57d539c3a8f70)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d5f57d539c3a8f70)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d5f57d539c3a8f70)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d5f57d539c3a8f70)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d5f57d539c3a8f70)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d5f57d539c3a8f70)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d5f57d539c3a8f70)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d5f57d539c3a8f70)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d5f57d539c3a8f70)]
    fn reference_d5f57d539c3a8f70(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d5f57d539c3a8f70"
        );
        std::hint::black_box(result)
    }
    fn setup_native_816bd6d860b1d33a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_816BD6D860B1D33A,
        GROUP_NAME,
        "count_python_bno_alternate_route_no_816bd6d860b1d33a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_816bd6d860b1d33a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_816bd6d860b1d33a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_816bd6d860b1d33a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_816bd6d860b1d33a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_816bd6d860b1d33a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_816bd6d860b1d33a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_816bd6d860b1d33a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_816bd6d860b1d33a)]
    #[bench::space_run(args = (8usize), setup = setup_native_816bd6d860b1d33a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_816bd6d860b1d33a)]
    #[bench::alternating(args = (10usize), setup = setup_native_816bd6d860b1d33a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_816bd6d860b1d33a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_816bd6d860b1d33a)]
    fn native_816bd6d860b1d33a(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_816bd6d860b1d33a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_816bd6d860b1d33a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_816BD6D860B1D33A,
        GROUP_NAME,
        "count_rust_bno_alternate_route_no_816bd6d860b1d33a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_816bd6d860b1d33a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_816bd6d860b1d33a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_816bd6d860b1d33a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_816bd6d860b1d33a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_816bd6d860b1d33a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_816bd6d860b1d33a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_816bd6d860b1d33a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_816bd6d860b1d33a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_816bd6d860b1d33a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_816bd6d860b1d33a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_816bd6d860b1d33a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_816bd6d860b1d33a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_816bd6d860b1d33a)]
    fn rust_816bd6d860b1d33a(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_816bd6d860b1d33a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_816bd6d860b1d33a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_816BD6D860B1D33A,
        GROUP_NAME,
        "count_rust_bno_alternate_route_no_816bd6d860b1d33a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_816bd6d860b1d33a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_816bd6d860b1d33a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_816bd6d860b1d33a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_816bd6d860b1d33a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_816bd6d860b1d33a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_816bd6d860b1d33a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_816bd6d860b1d33a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_816bd6d860b1d33a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_816bd6d860b1d33a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_816bd6d860b1d33a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_816bd6d860b1d33a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_816bd6d860b1d33a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_816bd6d860b1d33a)]
    fn reference_816bd6d860b1d33a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_816bd6d860b1d33a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f1237d6861cc99c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F1237D6861CC99C5,
        GROUP_NAME,
        "count_python_widget_input_f1237d6861cc99c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f1237d6861cc99c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f1237d6861cc99c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f1237d6861cc99c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f1237d6861cc99c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f1237d6861cc99c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f1237d6861cc99c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f1237d6861cc99c5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f1237d6861cc99c5)]
    #[bench::space_run(args = (8usize), setup = setup_native_f1237d6861cc99c5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f1237d6861cc99c5)]
    #[bench::alternating(args = (10usize), setup = setup_native_f1237d6861cc99c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f1237d6861cc99c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f1237d6861cc99c5)]
    fn native_f1237d6861cc99c5(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f1237d6861cc99c5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f1237d6861cc99c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F1237D6861CC99C5,
        GROUP_NAME,
        "count_rust_widget_input_f1237d6861cc99c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f1237d6861cc99c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f1237d6861cc99c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f1237d6861cc99c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f1237d6861cc99c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f1237d6861cc99c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f1237d6861cc99c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f1237d6861cc99c5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f1237d6861cc99c5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f1237d6861cc99c5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f1237d6861cc99c5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f1237d6861cc99c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f1237d6861cc99c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f1237d6861cc99c5)]
    fn rust_f1237d6861cc99c5(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f1237d6861cc99c5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f1237d6861cc99c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F1237D6861CC99C5,
        GROUP_NAME,
        "count_rust_widget_input_f1237d6861cc99c5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f1237d6861cc99c5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f1237d6861cc99c5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f1237d6861cc99c5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f1237d6861cc99c5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f1237d6861cc99c5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f1237d6861cc99c5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f1237d6861cc99c5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f1237d6861cc99c5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f1237d6861cc99c5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f1237d6861cc99c5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f1237d6861cc99c5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f1237d6861cc99c5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f1237d6861cc99c5)]
    fn reference_f1237d6861cc99c5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f1237d6861cc99c5"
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
                criterion::BenchmarkId::new(NATIVE_5CBB1FD97DF60040.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5cbb1fd97df60040(regime);
                    bencher.iter(|| native_5cbb1fd97df60040(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5CBB1FD97DF60040.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5cbb1fd97df60040(regime);
                    bencher.iter(|| rust_5cbb1fd97df60040(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5CBB1FD97DF60040.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5cbb1fd97df60040(regime);
                    bencher.iter(|| reference_5cbb1fd97df60040(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0EE0664AD692084E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0ee0664ad692084e(regime);
                    bencher.iter(|| native_0ee0664ad692084e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0EE0664AD692084E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0ee0664ad692084e(regime);
                    bencher.iter(|| rust_0ee0664ad692084e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0EE0664AD692084E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0ee0664ad692084e(regime);
                    bencher.iter(|| reference_0ee0664ad692084e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FD7A9F9B381B300B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fd7a9f9b381b300b(regime);
                    bencher.iter(|| rust_fd7a9f9b381b300b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FD7A9F9B381B300B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fd7a9f9b381b300b(regime);
                    bencher.iter(|| reference_fd7a9f9b381b300b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4B6EE9F6B2E2FA6E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4b6ee9f6b2e2fa6e(regime);
                    bencher.iter(|| native_4b6ee9f6b2e2fa6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4B6EE9F6B2E2FA6E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4b6ee9f6b2e2fa6e(regime);
                    bencher.iter(|| rust_4b6ee9f6b2e2fa6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4B6EE9F6B2E2FA6E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4b6ee9f6b2e2fa6e(regime);
                    bencher.iter(|| reference_4b6ee9f6b2e2fa6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5ADDC979BA13A351.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5addc979ba13a351(regime);
                    bencher.iter(|| native_5addc979ba13a351(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5ADDC979BA13A351.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5addc979ba13a351(regime);
                    bencher.iter(|| rust_5addc979ba13a351(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5ADDC979BA13A351.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5addc979ba13a351(regime);
                    bencher.iter(|| reference_5addc979ba13a351(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E5F6ED93423687EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e5f6ed93423687ee(regime);
                    bencher.iter(|| native_e5f6ed93423687ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E5F6ED93423687EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e5f6ed93423687ee(regime);
                    bencher.iter(|| rust_e5f6ed93423687ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E5F6ED93423687EE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e5f6ed93423687ee(regime);
                    bencher.iter(|| reference_e5f6ed93423687ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C80B170CC2AA775C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c80b170cc2aa775c(regime);
                    bencher.iter(|| native_c80b170cc2aa775c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C80B170CC2AA775C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c80b170cc2aa775c(regime);
                    bencher.iter(|| rust_c80b170cc2aa775c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C80B170CC2AA775C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c80b170cc2aa775c(regime);
                    bencher.iter(|| reference_c80b170cc2aa775c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F6328AB5A3415811.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f6328ab5a3415811(regime);
                    bencher.iter(|| native_f6328ab5a3415811(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F6328AB5A3415811.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f6328ab5a3415811(regime);
                    bencher.iter(|| rust_f6328ab5a3415811(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F6328AB5A3415811.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f6328ab5a3415811(regime);
                    bencher.iter(|| reference_f6328ab5a3415811(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3F77A52A1603B84C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3f77a52a1603b84c(regime);
                    bencher.iter(|| native_3f77a52a1603b84c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3F77A52A1603B84C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3f77a52a1603b84c(regime);
                    bencher.iter(|| rust_3f77a52a1603b84c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3F77A52A1603B84C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3f77a52a1603b84c(regime);
                    bencher.iter(|| reference_3f77a52a1603b84c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5677ABC66739E34C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5677abc66739e34c(regime);
                    bencher.iter(|| native_5677abc66739e34c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5677ABC66739E34C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5677abc66739e34c(regime);
                    bencher.iter(|| rust_5677abc66739e34c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5677ABC66739E34C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5677abc66739e34c(regime);
                    bencher.iter(|| reference_5677abc66739e34c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_23ABA0F8C56CEE8B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_23aba0f8c56cee8b(regime);
                    bencher.iter(|| native_23aba0f8c56cee8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_23ABA0F8C56CEE8B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_23aba0f8c56cee8b(regime);
                    bencher.iter(|| rust_23aba0f8c56cee8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_23ABA0F8C56CEE8B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_23aba0f8c56cee8b(regime);
                    bencher.iter(|| reference_23aba0f8c56cee8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C131FDF0374B53E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c131fdf0374b53e9(regime);
                    bencher.iter(|| native_c131fdf0374b53e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C131FDF0374B53E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c131fdf0374b53e9(regime);
                    bencher.iter(|| rust_c131fdf0374b53e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C131FDF0374B53E9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c131fdf0374b53e9(regime);
                    bencher.iter(|| reference_c131fdf0374b53e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DBEE844CC73914AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dbee844cc73914ac(regime);
                    bencher.iter(|| native_dbee844cc73914ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DBEE844CC73914AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dbee844cc73914ac(regime);
                    bencher.iter(|| rust_dbee844cc73914ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DBEE844CC73914AC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dbee844cc73914ac(regime);
                    bencher.iter(|| reference_dbee844cc73914ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_058F78C394E299E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_058f78c394e299e8(regime);
                    bencher.iter(|| native_058f78c394e299e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_058F78C394E299E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_058f78c394e299e8(regime);
                    bencher.iter(|| rust_058f78c394e299e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_058F78C394E299E8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_058f78c394e299e8(regime);
                    bencher.iter(|| reference_058f78c394e299e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0CEA93371FAA3B26.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0cea93371faa3b26(regime);
                    bencher.iter(|| native_0cea93371faa3b26(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0CEA93371FAA3B26.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0cea93371faa3b26(regime);
                    bencher.iter(|| rust_0cea93371faa3b26(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0CEA93371FAA3B26.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0cea93371faa3b26(regime);
                    bencher.iter(|| reference_0cea93371faa3b26(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_914C0B463686B974.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_914c0b463686b974(regime);
                    bencher.iter(|| rust_914c0b463686b974(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_914C0B463686B974.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_914c0b463686b974(regime);
                    bencher.iter(|| reference_914c0b463686b974(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F2844C226660A612.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f2844c226660a612(regime);
                    bencher.iter(|| rust_f2844c226660a612(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F2844C226660A612.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f2844c226660a612(regime);
                    bencher.iter(|| reference_f2844c226660a612(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_40F93361A4DA7DA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_40f93361a4da7da7(regime);
                    bencher.iter(|| native_40f93361a4da7da7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_40F93361A4DA7DA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_40f93361a4da7da7(regime);
                    bencher.iter(|| rust_40f93361a4da7da7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_40F93361A4DA7DA7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_40f93361a4da7da7(regime);
                    bencher.iter(|| reference_40f93361a4da7da7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_57F313A7184EBBC2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_57f313a7184ebbc2(regime);
                    bencher.iter(|| native_57f313a7184ebbc2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_57F313A7184EBBC2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_57f313a7184ebbc2(regime);
                    bencher.iter(|| rust_57f313a7184ebbc2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_57F313A7184EBBC2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_57f313a7184ebbc2(regime);
                    bencher.iter(|| reference_57f313a7184ebbc2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D8AFA8526975BABD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d8afa8526975babd(regime);
                    bencher.iter(|| native_d8afa8526975babd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D8AFA8526975BABD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d8afa8526975babd(regime);
                    bencher.iter(|| rust_d8afa8526975babd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D8AFA8526975BABD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d8afa8526975babd(regime);
                    bencher.iter(|| reference_d8afa8526975babd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DE25C27826368BDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_de25c27826368bdf(regime);
                    bencher.iter(|| native_de25c27826368bdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DE25C27826368BDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_de25c27826368bdf(regime);
                    bencher.iter(|| rust_de25c27826368bdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DE25C27826368BDF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_de25c27826368bdf(regime);
                    bencher.iter(|| reference_de25c27826368bdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3A317322F5396BC4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3a317322f5396bc4(regime);
                    bencher.iter(|| native_3a317322f5396bc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3A317322F5396BC4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3a317322f5396bc4(regime);
                    bencher.iter(|| rust_3a317322f5396bc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3A317322F5396BC4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3a317322f5396bc4(regime);
                    bencher.iter(|| reference_3a317322f5396bc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1C023F9DA09A3254.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1c023f9da09a3254(regime);
                    bencher.iter(|| native_1c023f9da09a3254(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1C023F9DA09A3254.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1c023f9da09a3254(regime);
                    bencher.iter(|| rust_1c023f9da09a3254(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1C023F9DA09A3254.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1c023f9da09a3254(regime);
                    bencher.iter(|| reference_1c023f9da09a3254(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C9159FE533B13C0F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c9159fe533b13c0f(regime);
                    bencher.iter(|| native_c9159fe533b13c0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C9159FE533B13C0F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c9159fe533b13c0f(regime);
                    bencher.iter(|| rust_c9159fe533b13c0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C9159FE533B13C0F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c9159fe533b13c0f(regime);
                    bencher.iter(|| reference_c9159fe533b13c0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8C6A18C23C5D8688.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8c6a18c23c5d8688(regime);
                    bencher.iter(|| native_8c6a18c23c5d8688(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8C6A18C23C5D8688.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8c6a18c23c5d8688(regime);
                    bencher.iter(|| rust_8c6a18c23c5d8688(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8C6A18C23C5D8688.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8c6a18c23c5d8688(regime);
                    bencher.iter(|| reference_8c6a18c23c5d8688(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3D36C59B6CB9A32E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3d36c59b6cb9a32e(regime);
                    bencher.iter(|| native_3d36c59b6cb9a32e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3D36C59B6CB9A32E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3d36c59b6cb9a32e(regime);
                    bencher.iter(|| rust_3d36c59b6cb9a32e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3D36C59B6CB9A32E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3d36c59b6cb9a32e(regime);
                    bencher.iter(|| reference_3d36c59b6cb9a32e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D5F57D539C3A8F70.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d5f57d539c3a8f70(regime);
                    bencher.iter(|| native_d5f57d539c3a8f70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D5F57D539C3A8F70.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d5f57d539c3a8f70(regime);
                    bencher.iter(|| rust_d5f57d539c3a8f70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D5F57D539C3A8F70.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d5f57d539c3a8f70(regime);
                    bencher.iter(|| reference_d5f57d539c3a8f70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_816BD6D860B1D33A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_816bd6d860b1d33a(regime);
                    bencher.iter(|| native_816bd6d860b1d33a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_816BD6D860B1D33A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_816bd6d860b1d33a(regime);
                    bencher.iter(|| rust_816bd6d860b1d33a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_816BD6D860B1D33A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_816bd6d860b1d33a(regime);
                    bencher.iter(|| reference_816bd6d860b1d33a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F1237D6861CC99C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f1237d6861cc99c5(regime);
                    bencher.iter(|| native_f1237d6861cc99c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F1237D6861CC99C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f1237d6861cc99c5(regime);
                    bencher.iter(|| rust_f1237d6861cc99c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F1237D6861CC99C5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f1237d6861cc99c5(regime);
                    bencher.iter(|| reference_f1237d6861cc99c5(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_5CBB1FD97DF60040 , RUST_5CBB1FD97DF60040 , REFERENCE_5CBB1FD97DF60040 , NATIVE_0EE0664AD692084E , RUST_0EE0664AD692084E , REFERENCE_0EE0664AD692084E , RUST_FD7A9F9B381B300B , REFERENCE_FD7A9F9B381B300B , NATIVE_4B6EE9F6B2E2FA6E , RUST_4B6EE9F6B2E2FA6E , REFERENCE_4B6EE9F6B2E2FA6E , NATIVE_5ADDC979BA13A351 , RUST_5ADDC979BA13A351 , REFERENCE_5ADDC979BA13A351 , NATIVE_E5F6ED93423687EE , RUST_E5F6ED93423687EE , REFERENCE_E5F6ED93423687EE , NATIVE_C80B170CC2AA775C , RUST_C80B170CC2AA775C , REFERENCE_C80B170CC2AA775C , NATIVE_F6328AB5A3415811 , RUST_F6328AB5A3415811 , REFERENCE_F6328AB5A3415811 , NATIVE_3F77A52A1603B84C , RUST_3F77A52A1603B84C , REFERENCE_3F77A52A1603B84C , NATIVE_5677ABC66739E34C , RUST_5677ABC66739E34C , REFERENCE_5677ABC66739E34C , NATIVE_23ABA0F8C56CEE8B , RUST_23ABA0F8C56CEE8B , REFERENCE_23ABA0F8C56CEE8B , NATIVE_C131FDF0374B53E9 , RUST_C131FDF0374B53E9 , REFERENCE_C131FDF0374B53E9 , NATIVE_DBEE844CC73914AC , RUST_DBEE844CC73914AC , REFERENCE_DBEE844CC73914AC , NATIVE_058F78C394E299E8 , RUST_058F78C394E299E8 , REFERENCE_058F78C394E299E8 , NATIVE_0CEA93371FAA3B26 , RUST_0CEA93371FAA3B26 , REFERENCE_0CEA93371FAA3B26 , RUST_914C0B463686B974 , REFERENCE_914C0B463686B974 , RUST_F2844C226660A612 , REFERENCE_F2844C226660A612 , NATIVE_40F93361A4DA7DA7 , RUST_40F93361A4DA7DA7 , REFERENCE_40F93361A4DA7DA7 , NATIVE_57F313A7184EBBC2 , RUST_57F313A7184EBBC2 , REFERENCE_57F313A7184EBBC2 , NATIVE_D8AFA8526975BABD , RUST_D8AFA8526975BABD , REFERENCE_D8AFA8526975BABD , NATIVE_DE25C27826368BDF , RUST_DE25C27826368BDF , REFERENCE_DE25C27826368BDF , NATIVE_3A317322F5396BC4 , RUST_3A317322F5396BC4 , REFERENCE_3A317322F5396BC4 , NATIVE_1C023F9DA09A3254 , RUST_1C023F9DA09A3254 , REFERENCE_1C023F9DA09A3254 , NATIVE_C9159FE533B13C0F , RUST_C9159FE533B13C0F , REFERENCE_C9159FE533B13C0F , NATIVE_8C6A18C23C5D8688 , RUST_8C6A18C23C5D8688 , REFERENCE_8C6A18C23C5D8688 , NATIVE_3D36C59B6CB9A32E , RUST_3D36C59B6CB9A32E , REFERENCE_3D36C59B6CB9A32E , NATIVE_D5F57D539C3A8F70 , RUST_D5F57D539C3A8F70 , REFERENCE_D5F57D539C3A8F70 , NATIVE_816BD6D860B1D33A , RUST_816BD6D860B1D33A , REFERENCE_816BD6D860B1D33A , NATIVE_F1237D6861CC99C5 , RUST_F1237D6861CC99C5 , REFERENCE_F1237D6861CC99C5] , } , } ,);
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
