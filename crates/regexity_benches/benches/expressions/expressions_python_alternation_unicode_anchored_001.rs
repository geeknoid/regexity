//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_alternation_unicode_anchored_001";
regexity::regex!(
    Native0,
    "^([^\\{\\}%,\\s]*|\\\".*\\\"|\\'.*\\')$",
    dialect = Python
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "^([^\\{\\}%,\\s]*|\\\".*\\\"|\\'.*\\')$",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^(Q|QQ)\\<(.+)\\>$", dialect = Python);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^(Q|QQ)\\<(.+)\\>$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^(?P<resource_type>accesspoint|outpost)[/:](?P<resource_name>.+)$",
    dialect = Python
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^(?P<resource_type>accesspoint|outpost)[/:](?P<resource_name>.+)$",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^(SH|SZ)[:\\s-]?([0-9]{6})$", dialect = Python);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^(SH|SZ)[:\\s-]?([0-9]{6})$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^(http-basic|pypi-token)\\.(.+)", dialect = Python);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^(http-basic|pypi-token)\\.(.+)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^(FF|GF)\\((\\d+)\\)$", dialect = Python);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^(FF|GF)\\((\\d+)\\)$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^(Z|ZZ|Q|QQ)\\((.+)\\)$", dialect = Python);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^(Z|ZZ|Q|QQ)\\((.+)\\)$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^(Z|ZZ|Q|QQ|ZZ_I|QQ_I|R|RR|C|CC)\\[(.+)\\]$",
    dialect = Python
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^(Z|ZZ|Q|QQ|ZZ_I|QQ_I|R|RR|C|CC)\\[(.+)\\]$",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^\\s+raise|^\\s+return|^\\s+pass",
    dialect = Python
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^\\s+raise|^\\s+return|^\\s+pass", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^-{3}[ \\t]*\\n(.*?\\n)(?:\\.{3}|-{3})[ \\t]*\\n",
    dialect = Python
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^-{3}[ \\t]*\\n(.*?\\n)(?:\\.{3}|-{3})[ \\t]*\\n",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^\\s*('[^']*'|\"[^\"]*\")\\s*$", dialect = Python);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^\\s*('[^']*'|\"[^\"]*\")\\s*$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^\\s*(pcmyk|cmyk|rgb|hsl)(a|)\\s*\\(\\s*([^)]*)\\)\\s*$",
    dialect = Python
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^\\s*(pcmyk|cmyk|rgb|hsl)(a|)\\s*\\(\\s*([^)]*)\\)\\s*$",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^\\s*(add|build|implement|create|integrate|launch|ship|develop|make)\\b",
    dialect = Python
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^\\s*(add|build|implement|create|integrate|launch|ship|develop|make)\\b",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^\\s*CRITERION\\s+(\\d+)\\s*:\\s*(PASS|FAIL|UNKNOWN)\\b[\\s\\u2014\\u2013:-]*(.*)$",
    dialect = Python
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^\\s*CRITERION\\s+(\\d+)\\s*:\\s*(PASS|FAIL|UNKNOWN)\\b[\\s\\u2014\\u2013:-]*(.*)$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^\\s*%%\\|\\s*label:\\s*((?:sec|fig|tbl|eq|lst|algo?)-[\\w.:-]+)",
    dialect = Python
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^\\s*%%\\|\\s*label:\\s*((?:sec|fig|tbl|eq|lst|algo?)-[\\w.:-]+)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^\\s*#\\|\\s*label:\\s*((?:sec|fig|tbl|eq|lst|algo?)-[\\w.:-]+)",
    dialect = Python
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "^\\s*#\\|\\s*label:\\s*((?:sec|fig|tbl|eq|lst|algo?)-[\\w.:-]+)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^[\\s*]*(?:thinking\\s+process|thinking|reasoning\\s+process|internal\\s+thought)[\\s*]*:",
    dialect = Python
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "^[\\s*]*(?:thinking\\s+process|thinking|reasoning\\s+process|internal\\s+thought)[\\s*]*:",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^\\s*(?:-{3,}|\\*{3,}|_{3,}|={3,})\\s*$",
    dialect = Python
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^\\s*(?:-{3,}|\\*{3,}|_{3,}|={3,})\\s*$",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^\\s*(?:let me know|want me to|would you like|feel free to|i can (?:also )?(?:tweak|adjust|shorten|expand|rewrite))\\b",
    dialect = Python
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^\\s*(?:let me know|want me to|would you like|feel free to|i can (?:also )?(?:tweak|adjust|shorten|expand|rewrite))\\b",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^\\s*(?:sure|certainly|absolutely|of course|got it|okay|ok|here(?:'|’)?s|here is|here are|below is|below are|this is|i(?:'|’)?ve|i have|i(?:'|’)?ll|i will|i(?:'|’)?d|let me|hope this|happy to)\\b",
    dialect = Python
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "^\\s*(?:sure|certainly|absolutely|of course|got it|okay|ok|here(?:'|’)?s|here is|here are|below is|below are|this is|i(?:'|’)?ve|i have|i(?:'|’)?ll|i will|i(?:'|’)?d|let me|hope this|happy to)\\b",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^(?P<strict>\\+)?(?:(?P<count>\\d+)|(?P<all>all))$",
    dialect = Python
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "^(?P<strict>\\+)?(?:(?P<count>\\d+)|(?P<all>all))$",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "^exclude_gpu_(gfx\\w+?)(?:_(windows|linux))?$",
    dialect = Python
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "^exclude_gpu_(gfx\\w+?)(?:_(windows|linux))?$",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^\n        (.+)                    # A pattern expression ending with...\n        \\[(?:                   # A [subscript] expression comprising:\n            (-?[0-9]+)|         # A single positive or negative number\n            ([0-9]+)([:-])      # Or an x:y or x: range.\n            ([0-9]*)\n        )\\]\n        $\n    ",
    dialect = Python
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^\n        (.+)                    # A pattern expression ending with...\n        \\[(?:                   # A [subscript] expression comprising:\n            (-?[0-9]+)|         # A single positive or negative number\n            ([0-9]+)([:-])      # Or an x:y or x: range.\n            ([0-9]*)\n        )\\]\n        $\n    ",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^__(TW[atTlI]|T0.*W[atTlI]$)", dialect = Python);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^__(TW[atTlI]|T0.*W[atTlI]$)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^__(T[Fvi][gsmwWl]|T0.*f[gGsmwWal]$)",
    dialect = Python
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "^__(T[Fvi][gsmwWl]|T0.*f[gGsmwWal]$)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^__(TTSf.*__TTSg|T0.*T[gGpP]q?[0-9].*Tfq?[0-9])",
    dialect = Python
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "^__(TTSf.*__TTSg|T0.*T[gGpP]q?[0-9].*Tfq?[0-9])",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^__(TM|T0.*(N|M.)$)", dialect = Python);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^__(TM|T0.*(N|M.)$)", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^__(TF|T0.*(F|f.|f[AuU][0-9]*_)$)",
    dialect = Python
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^__(TF|T0.*(F|f.|f[AuU][0-9]*_)$)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^__(TZF|T0.*FZ)", dialect = Python);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^__(TZF|T0.*FZ)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^__(TTW|T0.*TW$)", dialect = Python);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^__(TTW|T0.*TW$)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^__(TTo|T0.*To$)", dialect = Python);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^__(TTo|T0.*To$)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^__(TPA|T0.*T[aA]$)", dialect = Python);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^__(TPA|T0.*T[aA]$)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 9817usize,
        id: "54e79d1d80440c82",
        pattern: "^([^\\{\\}%,\\s]*|\\\".*\\\"|\\'.*\\')$",
        engine: "Python re",
        url: "https://github.com/scikit-learn/scikit-learn/blob/a456b324bc68cf86ef4394f36debe83d829fb124/sklearn/externals/_arff.py#L164",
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
        index: 9587usize,
        id: "6c9ec8bdf5fc6201",
        pattern: "^(Q|QQ)\\<(.+)\\>$",
        engine: "Python re",
        url: "https://github.com/sympy/sympy/blob/5746517ff8774ae6a1de9c4addd23be77161c7f8/sympy/polys/polyoptions.py#L415",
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
        index: 9502usize,
        id: "f24ce43da41b6d9c",
        pattern: "^(?P<resource_type>accesspoint|outpost)[/:](?P<resource_name>.+)$",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/botocore/utils.py#L2153",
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
        index: 15130usize,
        id: "5b1f8053f113fe38",
        pattern: "^(SH|SZ)[:\\s-]?([0-9]{6})$",
        engine: "Python re",
        url: "https://github.com/kendev93/easy-tdx-selector/blob/e8e49fa30fca619e497bf2ba1f0526b790a217f5/selector_app/adapters/easy_tdx_adapter.py#L30",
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
        index: 10157usize,
        id: "0b3dad669f457067",
        pattern: "^(http-basic|pypi-token)\\.(.+)",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/console/commands/config.py#L270",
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
        index: 9551usize,
        id: "085dfd8ffc4dd86a",
        pattern: "^(FF|GF)\\((\\d+)\\)$",
        engine: "Python re",
        url: "https://github.com/sympy/sympy/blob/5746517ff8774ae6a1de9c4addd23be77161c7f8/sympy/polys/polyoptions.py#L412",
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
        index: 9609usize,
        id: "b602d39afad95f42",
        pattern: "^(Z|ZZ|Q|QQ)\\((.+)\\)$",
        engine: "Python re",
        url: "https://github.com/sympy/sympy/blob/5746517ff8774ae6a1de9c4addd23be77161c7f8/sympy/polys/polyoptions.py#L414",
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
        index: 9610usize,
        id: "2c8d576ae5ae2574",
        pattern: "^(Z|ZZ|Q|QQ|ZZ_I|QQ_I|R|RR|C|CC)\\[(.+)\\]$",
        engine: "Python re",
        url: "https://github.com/sympy/sympy/blob/5746517ff8774ae6a1de9c4addd23be77161c7f8/sympy/polys/polyoptions.py#L413",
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
        index: 12282usize,
        id: "bc311d1d2fa1c334",
        pattern: "^\\s+raise|^\\s+return|^\\s+pass",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/core/interactiveshell.py#L141",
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
        index: 10371usize,
        id: "7d16904b49e2fbbe",
        pattern: "^-{3}[ \\t]*\\n(.*?\\n)(?:\\.{3}|-{3})[ \\t]*\\n",
        engine: "Python re",
        url: "https://github.com/mkdocs/mkdocs/blob/2862536793b3c67d9d83c33e0dd6d50a791928f8/mkdocs/utils/meta.py#L51",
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
        index: 12036usize,
        id: "b334240b7e521aa9",
        pattern: "^\\s*('[^']*'|\"[^\"]*\")\\s*$",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/_internal/_yaml/_errors.py#L166",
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
        index: 15140usize,
        id: "97bad2c1cdaa5df3",
        pattern: "^\\s*(pcmyk|cmyk|rgb|hsl)(a|)\\s*\\(\\s*([^)]*)\\)\\s*$",
        engine: "Python re",
        url: "https://github.com/ledesmabrr/StiloTradi/blob/4cd2816807f5272e88d8c4a27718a93931c3995d/Lib/site-packages/reportlab/lib/colors.py#L768",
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
        index: 15611usize,
        id: "ddff21655eb5f7d2",
        pattern: "^\\s*(add|build|implement|create|integrate|launch|ship|develop|make)\\b",
        engine: "Python re",
        url: "https://github.com/danieltothdev/marketing_developer/blob/73f3057546b66ac331652182d73e08f7b87cc492/.cursor/skills/product-skills/scripts/ost_linter.py#L42",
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
        index: 15605usize,
        id: "82d2f462df0e5fc7",
        pattern: "^\\s*CRITERION\\s+(\\d+)\\s*:\\s*(PASS|FAIL|UNKNOWN)\\b[\\s\\u2014\\u2013:-]*(.*)$",
        engine: "Python re",
        url: "https://github.com/itoh-shun/rig/blob/9e764c9d0c979542541b47a5b8d17fa29d66b919/rig_workbench/orchestrate/providers.py#L1199",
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
        index: 15069usize,
        id: "3e3325ab940d259b",
        pattern: "^\\s*%%\\|\\s*label:\\s*((?:sec|fig|tbl|eq|lst|algo?)-[\\w.:-]+)",
        engine: "Python re",
        url: "https://github.com/harvard-edge/cs249r_book/blob/2b2b91b900f44476835c24183938dc0f0c617b9e/book/tools/audit/checks/unresolved_xref.py#L59",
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
        index: 15068usize,
        id: "ebe98b2d9d41db42",
        pattern: "^\\s*#\\|\\s*label:\\s*((?:sec|fig|tbl|eq|lst|algo?)-[\\w.:-]+)",
        engine: "Python re",
        url: "https://github.com/harvard-edge/cs249r_book/blob/2b2b91b900f44476835c24183938dc0f0c617b9e/book/tools/audit/checks/unresolved_xref.py#L56",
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
        index: 15291usize,
        id: "f733d42c00507091",
        pattern: "^[\\s*]*(?:thinking\\s+process|thinking|reasoning\\s+process|internal\\s+thought)[\\s*]*:",
        engine: "Python re",
        url: "https://github.com/loblawbob873-svg/posterchanai/blob/94b1381a0e3a22ff761baeaa42eb0e384f0da242/app/services/text_utils.py#L23",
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
        index: 15294usize,
        id: "47d9d0413b680a50",
        pattern: "^\\s*(?:-{3,}|\\*{3,}|_{3,}|={3,})\\s*$",
        engine: "Python re",
        url: "https://github.com/loblawbob873-svg/posterchanai/blob/94b1381a0e3a22ff761baeaa42eb0e384f0da242/app/services/text_utils.py#L216",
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
        index: 15295usize,
        id: "0f3a5d6d1228c7fa",
        pattern: "^\\s*(?:let me know|want me to|would you like|feel free to|i can (?:also )?(?:tweak|adjust|shorten|expand|rewrite))\\b",
        engine: "Python re",
        url: "https://github.com/loblawbob873-svg/posterchanai/blob/94b1381a0e3a22ff761baeaa42eb0e384f0da242/app/services/text_utils.py#L220",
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
        index: 15293usize,
        id: "4fbec4e56cfbf178",
        pattern: "^\\s*(?:sure|certainly|absolutely|of course|got it|okay|ok|here(?:'|’)?s|here is|here are|below is|below are|this is|i(?:'|’)?ve|i have|i(?:'|’)?ll|i will|i(?:'|’)?d|let me|hope this|happy to)\\b",
        engine: "Python re",
        url: "https://github.com/loblawbob873-svg/posterchanai/blob/94b1381a0e3a22ff761baeaa42eb0e384f0da242/app/services/text_utils.py#L204",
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
        index: 9504usize,
        id: "250e6bbe50d10bdc",
        pattern: "^(?P<strict>\\+)?(?:(?P<count>\\d+)|(?P<all>all))$",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/galaxy/collection/__init__.py#L389",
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
        index: 15389usize,
        id: "83727b02da1a4638",
        pattern: "^exclude_gpu_(gfx\\w+?)(?:_(windows|linux))?$",
        engine: "Python re",
        url: "https://github.com/ROCm/rocm-libraries/blob/1d9975b31d6cccab497012df51d61ca4a5136b5a/shared/ctest/parse_test_categories.py#L321",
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
        index: 8566usize,
        id: "2dfadc01807961bd",
        pattern: "^\n        (.+)                    # A pattern expression ending with...\n        \\[(?:                   # A [subscript] expression comprising:\n            (-?[0-9]+)|         # A single positive or negative number\n            ([0-9]+)([:-])      # Or an x:y or x: range.\n            ([0-9]*)\n        )\\]\n        $\n    ",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/inventory/manager.py#L60",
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
        index: 15440usize,
        id: "8701c6b5439e178c",
        pattern: "^__(TW[atTlI]|T0.*W[atTlI]$)",
        engine: "Python re",
        url: "https://github.com/JWIMaster/Swift-5.10.1-for-iOS-6/blob/1f2dccbc1251c6e4d65c054d77b99666a5194de7/utils/cmpcodesize/cmpcodesize/compare.py#L39",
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
        index: 15441usize,
        id: "cab47e13a08b4767",
        pattern: "^__(T[Fvi][gsmwWl]|T0.*f[gGsmwWal]$)",
        engine: "Python re",
        url: "https://github.com/JWIMaster/Swift-5.10.1-for-iOS-6/blob/1f2dccbc1251c6e4d65c054d77b99666a5194de7/utils/cmpcodesize/cmpcodesize/compare.py#L40",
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
        index: 15433usize,
        id: "6dc3863aaf8f4387",
        pattern: "^__(TTSf.*__TTSg|T0.*T[gGpP]q?[0-9].*Tfq?[0-9])",
        engine: "Python re",
        url: "https://github.com/JWIMaster/Swift-5.10.1-for-iOS-6/blob/1f2dccbc1251c6e4d65c054d77b99666a5194de7/utils/cmpcodesize/cmpcodesize/compare.py#L30",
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
        index: 15432usize,
        id: "037848d1108f9bcd",
        pattern: "^__(TM|T0.*(N|M.)$)",
        engine: "Python re",
        url: "https://github.com/JWIMaster/Swift-5.10.1-for-iOS-6/blob/1f2dccbc1251c6e4d65c054d77b99666a5194de7/utils/cmpcodesize/cmpcodesize/compare.py#L28",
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
        index: 15442usize,
        id: "43f04281e51bba59",
        pattern: "^__(TF|T0.*(F|f.|f[AuU][0-9]*_)$)",
        engine: "Python re",
        url: "https://github.com/JWIMaster/Swift-5.10.1-for-iOS-6/blob/1f2dccbc1251c6e4d65c054d77b99666a5194de7/utils/cmpcodesize/cmpcodesize/compare.py#L41",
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
        index: 15438usize,
        id: "16056278342bd2b4",
        pattern: "^__(TZF|T0.*FZ)",
        engine: "Python re",
        url: "https://github.com/JWIMaster/Swift-5.10.1-for-iOS-6/blob/1f2dccbc1251c6e4d65c054d77b99666a5194de7/utils/cmpcodesize/cmpcodesize/compare.py#L37",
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
        index: 15430usize,
        id: "e756df5d83d45c38",
        pattern: "^__(TTW|T0.*TW$)",
        engine: "Python re",
        url: "https://github.com/JWIMaster/Swift-5.10.1-for-iOS-6/blob/1f2dccbc1251c6e4d65c054d77b99666a5194de7/utils/cmpcodesize/cmpcodesize/compare.py#L26",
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
        index: 15439usize,
        id: "fbb08d59a2e7abf8",
        pattern: "^__(TTo|T0.*To$)",
        engine: "Python re",
        url: "https://github.com/JWIMaster/Swift-5.10.1-for-iOS-6/blob/1f2dccbc1251c6e4d65c054d77b99666a5194de7/utils/cmpcodesize/cmpcodesize/compare.py#L38",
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
        index: 15429usize,
        id: "1331b4698209755d",
        pattern: "^__(TPA|T0.*T[aA]$)",
        engine: "Python re",
        url: "https://github.com/JWIMaster/Swift-5.10.1-for-iOS-6/blob/1f2dccbc1251c6e4d65c054d77b99666a5194de7/utils/cmpcodesize/cmpcodesize/compare.py#L25",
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
    fn setup_native_54e79d1d80440c82(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_54E79D1D80440C82, GROUP_NAME, "count_python_s_54e79d1d80440c82")]
    #[bench::empty(args = (0usize), setup = setup_native_54e79d1d80440c82)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_54e79d1d80440c82)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_54e79d1d80440c82)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_54e79d1d80440c82)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_54e79d1d80440c82)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_54e79d1d80440c82)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_54e79d1d80440c82)]
    #[bench::zero_run(args = (7usize), setup = setup_native_54e79d1d80440c82)]
    #[bench::space_run(args = (8usize), setup = setup_native_54e79d1d80440c82)]
    #[bench::newline_run(args = (9usize), setup = setup_native_54e79d1d80440c82)]
    #[bench::alternating(args = (10usize), setup = setup_native_54e79d1d80440c82)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_54e79d1d80440c82)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_54e79d1d80440c82)]
    fn native_54e79d1d80440c82(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_54e79d1d80440c82"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_54e79d1d80440c82(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_54E79D1D80440C82, GROUP_NAME, "count_rust_s_54e79d1d80440c82")]
    #[bench::empty(args = (0usize), setup = setup_rust_54e79d1d80440c82)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_54e79d1d80440c82)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_54e79d1d80440c82)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_54e79d1d80440c82)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_54e79d1d80440c82)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_54e79d1d80440c82)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_54e79d1d80440c82)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_54e79d1d80440c82)]
    #[bench::space_run(args = (8usize), setup = setup_rust_54e79d1d80440c82)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_54e79d1d80440c82)]
    #[bench::alternating(args = (10usize), setup = setup_rust_54e79d1d80440c82)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_54e79d1d80440c82)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_54e79d1d80440c82)]
    fn rust_54e79d1d80440c82(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_54e79d1d80440c82"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_54e79d1d80440c82(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_54E79D1D80440C82,
        GROUP_NAME,
        "count_rust_s_54e79d1d80440c82"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_54e79d1d80440c82)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_54e79d1d80440c82)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_54e79d1d80440c82)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_54e79d1d80440c82)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_54e79d1d80440c82)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_54e79d1d80440c82)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_54e79d1d80440c82)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_54e79d1d80440c82)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_54e79d1d80440c82)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_54e79d1d80440c82)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_54e79d1d80440c82)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_54e79d1d80440c82)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_54e79d1d80440c82)]
    fn reference_54e79d1d80440c82(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_54e79d1d80440c82"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6c9ec8bdf5fc6201(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6C9EC8BDF5FC6201,
        GROUP_NAME,
        "count_python_q_qq_6c9ec8bdf5fc6201"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6c9ec8bdf5fc6201)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6c9ec8bdf5fc6201)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6c9ec8bdf5fc6201)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6c9ec8bdf5fc6201)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6c9ec8bdf5fc6201)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6c9ec8bdf5fc6201)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6c9ec8bdf5fc6201)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6c9ec8bdf5fc6201)]
    #[bench::space_run(args = (8usize), setup = setup_native_6c9ec8bdf5fc6201)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6c9ec8bdf5fc6201)]
    #[bench::alternating(args = (10usize), setup = setup_native_6c9ec8bdf5fc6201)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6c9ec8bdf5fc6201)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6c9ec8bdf5fc6201)]
    fn native_6c9ec8bdf5fc6201(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6c9ec8bdf5fc6201"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6c9ec8bdf5fc6201(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6C9EC8BDF5FC6201, GROUP_NAME, "count_rust_q_qq_6c9ec8bdf5fc6201")]
    #[bench::empty(args = (0usize), setup = setup_rust_6c9ec8bdf5fc6201)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6c9ec8bdf5fc6201)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6c9ec8bdf5fc6201)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6c9ec8bdf5fc6201)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6c9ec8bdf5fc6201)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6c9ec8bdf5fc6201)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6c9ec8bdf5fc6201)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6c9ec8bdf5fc6201)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6c9ec8bdf5fc6201)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6c9ec8bdf5fc6201)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6c9ec8bdf5fc6201)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6c9ec8bdf5fc6201)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6c9ec8bdf5fc6201)]
    fn rust_6c9ec8bdf5fc6201(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6c9ec8bdf5fc6201"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c9ec8bdf5fc6201(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C9EC8BDF5FC6201,
        GROUP_NAME,
        "count_rust_q_qq_6c9ec8bdf5fc6201"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c9ec8bdf5fc6201)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c9ec8bdf5fc6201)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c9ec8bdf5fc6201)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c9ec8bdf5fc6201)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c9ec8bdf5fc6201)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c9ec8bdf5fc6201)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c9ec8bdf5fc6201)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c9ec8bdf5fc6201)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c9ec8bdf5fc6201)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c9ec8bdf5fc6201)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c9ec8bdf5fc6201)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c9ec8bdf5fc6201)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c9ec8bdf5fc6201)]
    fn reference_6c9ec8bdf5fc6201(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c9ec8bdf5fc6201"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f24ce43da41b6d9c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F24CE43DA41B6D9C,
        GROUP_NAME,
        "count_python_p_resource_type_accesspoint_f24ce43da41b6d9c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f24ce43da41b6d9c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f24ce43da41b6d9c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f24ce43da41b6d9c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f24ce43da41b6d9c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f24ce43da41b6d9c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f24ce43da41b6d9c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f24ce43da41b6d9c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f24ce43da41b6d9c)]
    #[bench::space_run(args = (8usize), setup = setup_native_f24ce43da41b6d9c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f24ce43da41b6d9c)]
    #[bench::alternating(args = (10usize), setup = setup_native_f24ce43da41b6d9c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f24ce43da41b6d9c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f24ce43da41b6d9c)]
    fn native_f24ce43da41b6d9c(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f24ce43da41b6d9c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f24ce43da41b6d9c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F24CE43DA41B6D9C,
        GROUP_NAME,
        "count_rust_p_resource_type_accesspoint_f24ce43da41b6d9c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f24ce43da41b6d9c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f24ce43da41b6d9c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f24ce43da41b6d9c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f24ce43da41b6d9c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f24ce43da41b6d9c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f24ce43da41b6d9c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f24ce43da41b6d9c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f24ce43da41b6d9c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f24ce43da41b6d9c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f24ce43da41b6d9c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f24ce43da41b6d9c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f24ce43da41b6d9c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f24ce43da41b6d9c)]
    fn rust_f24ce43da41b6d9c(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f24ce43da41b6d9c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f24ce43da41b6d9c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F24CE43DA41B6D9C,
        GROUP_NAME,
        "count_rust_p_resource_type_accesspoint_f24ce43da41b6d9c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f24ce43da41b6d9c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f24ce43da41b6d9c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f24ce43da41b6d9c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f24ce43da41b6d9c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f24ce43da41b6d9c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f24ce43da41b6d9c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f24ce43da41b6d9c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f24ce43da41b6d9c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f24ce43da41b6d9c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f24ce43da41b6d9c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f24ce43da41b6d9c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f24ce43da41b6d9c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f24ce43da41b6d9c)]
    fn reference_f24ce43da41b6d9c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f24ce43da41b6d9c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5b1f8053f113fe38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5B1F8053F113FE38,
        GROUP_NAME,
        "count_python_sh_sz_s_0_5b1f8053f113fe38"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5b1f8053f113fe38)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5b1f8053f113fe38)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5b1f8053f113fe38)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5b1f8053f113fe38)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5b1f8053f113fe38)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5b1f8053f113fe38)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5b1f8053f113fe38)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5b1f8053f113fe38)]
    #[bench::space_run(args = (8usize), setup = setup_native_5b1f8053f113fe38)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5b1f8053f113fe38)]
    #[bench::alternating(args = (10usize), setup = setup_native_5b1f8053f113fe38)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5b1f8053f113fe38)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5b1f8053f113fe38)]
    fn native_5b1f8053f113fe38(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5b1f8053f113fe38"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5b1f8053f113fe38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5B1F8053F113FE38,
        GROUP_NAME,
        "count_rust_sh_sz_s_0_5b1f8053f113fe38"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5b1f8053f113fe38)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5b1f8053f113fe38)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5b1f8053f113fe38)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5b1f8053f113fe38)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5b1f8053f113fe38)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5b1f8053f113fe38)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5b1f8053f113fe38)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5b1f8053f113fe38)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5b1f8053f113fe38)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5b1f8053f113fe38)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5b1f8053f113fe38)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5b1f8053f113fe38)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5b1f8053f113fe38)]
    fn rust_5b1f8053f113fe38(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5b1f8053f113fe38"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5b1f8053f113fe38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5B1F8053F113FE38,
        GROUP_NAME,
        "count_rust_sh_sz_s_0_5b1f8053f113fe38"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5b1f8053f113fe38)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5b1f8053f113fe38)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5b1f8053f113fe38)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5b1f8053f113fe38)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5b1f8053f113fe38)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5b1f8053f113fe38)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5b1f8053f113fe38)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5b1f8053f113fe38)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5b1f8053f113fe38)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5b1f8053f113fe38)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5b1f8053f113fe38)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5b1f8053f113fe38)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5b1f8053f113fe38)]
    fn reference_5b1f8053f113fe38(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5b1f8053f113fe38"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0b3dad669f457067(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0B3DAD669F457067,
        GROUP_NAME,
        "count_python_http_basic_pypi_token_0b3dad669f457067"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0b3dad669f457067)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0b3dad669f457067)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0b3dad669f457067)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0b3dad669f457067)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0b3dad669f457067)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0b3dad669f457067)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0b3dad669f457067)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0b3dad669f457067)]
    #[bench::space_run(args = (8usize), setup = setup_native_0b3dad669f457067)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0b3dad669f457067)]
    #[bench::alternating(args = (10usize), setup = setup_native_0b3dad669f457067)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0b3dad669f457067)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0b3dad669f457067)]
    fn native_0b3dad669f457067(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0b3dad669f457067"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0b3dad669f457067(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0B3DAD669F457067,
        GROUP_NAME,
        "count_rust_http_basic_pypi_token_0b3dad669f457067"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0b3dad669f457067)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0b3dad669f457067)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0b3dad669f457067)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0b3dad669f457067)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0b3dad669f457067)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0b3dad669f457067)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0b3dad669f457067)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0b3dad669f457067)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0b3dad669f457067)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0b3dad669f457067)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0b3dad669f457067)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0b3dad669f457067)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0b3dad669f457067)]
    fn rust_0b3dad669f457067(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0b3dad669f457067"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0b3dad669f457067(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0B3DAD669F457067,
        GROUP_NAME,
        "count_rust_http_basic_pypi_token_0b3dad669f457067"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0b3dad669f457067)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0b3dad669f457067)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0b3dad669f457067)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0b3dad669f457067)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0b3dad669f457067)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0b3dad669f457067)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0b3dad669f457067)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0b3dad669f457067)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0b3dad669f457067)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0b3dad669f457067)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0b3dad669f457067)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0b3dad669f457067)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0b3dad669f457067)]
    fn reference_0b3dad669f457067(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0b3dad669f457067"
        );
        std::hint::black_box(result)
    }
    fn setup_native_085dfd8ffc4dd86a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_085DFD8FFC4DD86A,
        GROUP_NAME,
        "count_python_ff_gf_d_085dfd8ffc4dd86a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_085dfd8ffc4dd86a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_085dfd8ffc4dd86a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_085dfd8ffc4dd86a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_085dfd8ffc4dd86a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_085dfd8ffc4dd86a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_085dfd8ffc4dd86a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_085dfd8ffc4dd86a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_085dfd8ffc4dd86a)]
    #[bench::space_run(args = (8usize), setup = setup_native_085dfd8ffc4dd86a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_085dfd8ffc4dd86a)]
    #[bench::alternating(args = (10usize), setup = setup_native_085dfd8ffc4dd86a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_085dfd8ffc4dd86a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_085dfd8ffc4dd86a)]
    fn native_085dfd8ffc4dd86a(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_085dfd8ffc4dd86a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_085dfd8ffc4dd86a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_085DFD8FFC4DD86A,
        GROUP_NAME,
        "count_rust_ff_gf_d_085dfd8ffc4dd86a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_085dfd8ffc4dd86a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_085dfd8ffc4dd86a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_085dfd8ffc4dd86a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_085dfd8ffc4dd86a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_085dfd8ffc4dd86a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_085dfd8ffc4dd86a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_085dfd8ffc4dd86a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_085dfd8ffc4dd86a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_085dfd8ffc4dd86a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_085dfd8ffc4dd86a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_085dfd8ffc4dd86a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_085dfd8ffc4dd86a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_085dfd8ffc4dd86a)]
    fn rust_085dfd8ffc4dd86a(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_085dfd8ffc4dd86a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_085dfd8ffc4dd86a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_085DFD8FFC4DD86A,
        GROUP_NAME,
        "count_rust_ff_gf_d_085dfd8ffc4dd86a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_085dfd8ffc4dd86a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_085dfd8ffc4dd86a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_085dfd8ffc4dd86a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_085dfd8ffc4dd86a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_085dfd8ffc4dd86a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_085dfd8ffc4dd86a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_085dfd8ffc4dd86a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_085dfd8ffc4dd86a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_085dfd8ffc4dd86a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_085dfd8ffc4dd86a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_085dfd8ffc4dd86a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_085dfd8ffc4dd86a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_085dfd8ffc4dd86a)]
    fn reference_085dfd8ffc4dd86a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_085dfd8ffc4dd86a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b602d39afad95f42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B602D39AFAD95F42,
        GROUP_NAME,
        "count_python_z_zz_q_qq_b602d39afad95f42"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b602d39afad95f42)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b602d39afad95f42)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b602d39afad95f42)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b602d39afad95f42)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b602d39afad95f42)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b602d39afad95f42)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b602d39afad95f42)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b602d39afad95f42)]
    #[bench::space_run(args = (8usize), setup = setup_native_b602d39afad95f42)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b602d39afad95f42)]
    #[bench::alternating(args = (10usize), setup = setup_native_b602d39afad95f42)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b602d39afad95f42)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b602d39afad95f42)]
    fn native_b602d39afad95f42(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b602d39afad95f42"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b602d39afad95f42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B602D39AFAD95F42,
        GROUP_NAME,
        "count_rust_z_zz_q_qq_b602d39afad95f42"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b602d39afad95f42)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b602d39afad95f42)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b602d39afad95f42)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b602d39afad95f42)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b602d39afad95f42)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b602d39afad95f42)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b602d39afad95f42)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b602d39afad95f42)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b602d39afad95f42)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b602d39afad95f42)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b602d39afad95f42)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b602d39afad95f42)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b602d39afad95f42)]
    fn rust_b602d39afad95f42(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b602d39afad95f42"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b602d39afad95f42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B602D39AFAD95F42,
        GROUP_NAME,
        "count_rust_z_zz_q_qq_b602d39afad95f42"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b602d39afad95f42)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b602d39afad95f42)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b602d39afad95f42)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b602d39afad95f42)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b602d39afad95f42)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b602d39afad95f42)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b602d39afad95f42)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b602d39afad95f42)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b602d39afad95f42)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b602d39afad95f42)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b602d39afad95f42)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b602d39afad95f42)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b602d39afad95f42)]
    fn reference_b602d39afad95f42(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b602d39afad95f42"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2c8d576ae5ae2574(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2C8D576AE5AE2574,
        GROUP_NAME,
        "count_python_z_zz_q_qq_2c8d576ae5ae2574"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2c8d576ae5ae2574)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2c8d576ae5ae2574)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2c8d576ae5ae2574)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2c8d576ae5ae2574)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2c8d576ae5ae2574)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2c8d576ae5ae2574)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2c8d576ae5ae2574)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2c8d576ae5ae2574)]
    #[bench::space_run(args = (8usize), setup = setup_native_2c8d576ae5ae2574)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2c8d576ae5ae2574)]
    #[bench::alternating(args = (10usize), setup = setup_native_2c8d576ae5ae2574)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2c8d576ae5ae2574)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2c8d576ae5ae2574)]
    fn native_2c8d576ae5ae2574(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2c8d576ae5ae2574"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2c8d576ae5ae2574(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2C8D576AE5AE2574,
        GROUP_NAME,
        "count_rust_z_zz_q_qq_2c8d576ae5ae2574"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2c8d576ae5ae2574)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2c8d576ae5ae2574)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2c8d576ae5ae2574)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2c8d576ae5ae2574)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2c8d576ae5ae2574)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2c8d576ae5ae2574)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2c8d576ae5ae2574)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2c8d576ae5ae2574)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2c8d576ae5ae2574)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2c8d576ae5ae2574)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2c8d576ae5ae2574)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2c8d576ae5ae2574)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2c8d576ae5ae2574)]
    fn rust_2c8d576ae5ae2574(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2c8d576ae5ae2574"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2c8d576ae5ae2574(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2C8D576AE5AE2574,
        GROUP_NAME,
        "count_rust_z_zz_q_qq_2c8d576ae5ae2574"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2c8d576ae5ae2574)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2c8d576ae5ae2574)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2c8d576ae5ae2574)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2c8d576ae5ae2574)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2c8d576ae5ae2574)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2c8d576ae5ae2574)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2c8d576ae5ae2574)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2c8d576ae5ae2574)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2c8d576ae5ae2574)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2c8d576ae5ae2574)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2c8d576ae5ae2574)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2c8d576ae5ae2574)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2c8d576ae5ae2574)]
    fn reference_2c8d576ae5ae2574(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2c8d576ae5ae2574"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bc311d1d2fa1c334(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BC311D1D2FA1C334,
        GROUP_NAME,
        "count_python_s_raise_s_return_bc311d1d2fa1c334"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bc311d1d2fa1c334)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bc311d1d2fa1c334)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bc311d1d2fa1c334)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bc311d1d2fa1c334)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bc311d1d2fa1c334)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bc311d1d2fa1c334)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bc311d1d2fa1c334)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bc311d1d2fa1c334)]
    #[bench::space_run(args = (8usize), setup = setup_native_bc311d1d2fa1c334)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bc311d1d2fa1c334)]
    #[bench::alternating(args = (10usize), setup = setup_native_bc311d1d2fa1c334)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bc311d1d2fa1c334)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bc311d1d2fa1c334)]
    fn native_bc311d1d2fa1c334(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bc311d1d2fa1c334"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bc311d1d2fa1c334(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BC311D1D2FA1C334,
        GROUP_NAME,
        "count_rust_s_raise_s_return_bc311d1d2fa1c334"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bc311d1d2fa1c334)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bc311d1d2fa1c334)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bc311d1d2fa1c334)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bc311d1d2fa1c334)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bc311d1d2fa1c334)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bc311d1d2fa1c334)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bc311d1d2fa1c334)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bc311d1d2fa1c334)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bc311d1d2fa1c334)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bc311d1d2fa1c334)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bc311d1d2fa1c334)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bc311d1d2fa1c334)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bc311d1d2fa1c334)]
    fn rust_bc311d1d2fa1c334(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bc311d1d2fa1c334"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bc311d1d2fa1c334(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BC311D1D2FA1C334,
        GROUP_NAME,
        "count_rust_s_raise_s_return_bc311d1d2fa1c334"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bc311d1d2fa1c334)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bc311d1d2fa1c334)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bc311d1d2fa1c334)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bc311d1d2fa1c334)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bc311d1d2fa1c334)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bc311d1d2fa1c334)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bc311d1d2fa1c334)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bc311d1d2fa1c334)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bc311d1d2fa1c334)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bc311d1d2fa1c334)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bc311d1d2fa1c334)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bc311d1d2fa1c334)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bc311d1d2fa1c334)]
    fn reference_bc311d1d2fa1c334(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bc311d1d2fa1c334"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7d16904b49e2fbbe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7D16904B49E2FBBE,
        GROUP_NAME,
        "count_rust_3_t_n_n_7d16904b49e2fbbe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7d16904b49e2fbbe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7d16904b49e2fbbe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7d16904b49e2fbbe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7d16904b49e2fbbe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7d16904b49e2fbbe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7d16904b49e2fbbe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7d16904b49e2fbbe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7d16904b49e2fbbe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7d16904b49e2fbbe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7d16904b49e2fbbe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7d16904b49e2fbbe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7d16904b49e2fbbe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7d16904b49e2fbbe)]
    fn rust_7d16904b49e2fbbe(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7d16904b49e2fbbe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7d16904b49e2fbbe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7D16904B49E2FBBE,
        GROUP_NAME,
        "count_rust_3_t_n_n_7d16904b49e2fbbe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7d16904b49e2fbbe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7d16904b49e2fbbe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7d16904b49e2fbbe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7d16904b49e2fbbe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7d16904b49e2fbbe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7d16904b49e2fbbe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7d16904b49e2fbbe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7d16904b49e2fbbe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7d16904b49e2fbbe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7d16904b49e2fbbe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7d16904b49e2fbbe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7d16904b49e2fbbe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7d16904b49e2fbbe)]
    fn reference_7d16904b49e2fbbe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7d16904b49e2fbbe"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b334240b7e521aa9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B334240B7E521AA9,
        GROUP_NAME,
        "count_python_s_s_b334240b7e521aa9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b334240b7e521aa9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b334240b7e521aa9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b334240b7e521aa9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b334240b7e521aa9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b334240b7e521aa9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b334240b7e521aa9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b334240b7e521aa9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b334240b7e521aa9)]
    #[bench::space_run(args = (8usize), setup = setup_native_b334240b7e521aa9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b334240b7e521aa9)]
    #[bench::alternating(args = (10usize), setup = setup_native_b334240b7e521aa9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b334240b7e521aa9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b334240b7e521aa9)]
    fn native_b334240b7e521aa9(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b334240b7e521aa9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b334240b7e521aa9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B334240B7E521AA9, GROUP_NAME, "count_rust_s_s_b334240b7e521aa9")]
    #[bench::empty(args = (0usize), setup = setup_rust_b334240b7e521aa9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b334240b7e521aa9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b334240b7e521aa9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b334240b7e521aa9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b334240b7e521aa9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b334240b7e521aa9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b334240b7e521aa9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b334240b7e521aa9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b334240b7e521aa9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b334240b7e521aa9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b334240b7e521aa9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b334240b7e521aa9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b334240b7e521aa9)]
    fn rust_b334240b7e521aa9(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b334240b7e521aa9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b334240b7e521aa9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B334240B7E521AA9,
        GROUP_NAME,
        "count_rust_s_s_b334240b7e521aa9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b334240b7e521aa9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b334240b7e521aa9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b334240b7e521aa9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b334240b7e521aa9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b334240b7e521aa9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b334240b7e521aa9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b334240b7e521aa9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b334240b7e521aa9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b334240b7e521aa9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b334240b7e521aa9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b334240b7e521aa9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b334240b7e521aa9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b334240b7e521aa9)]
    fn reference_b334240b7e521aa9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b334240b7e521aa9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_97bad2c1cdaa5df3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_97BAD2C1CDAA5DF3,
        GROUP_NAME,
        "count_python_s_pcmyk_cmyk_rgb_97bad2c1cdaa5df3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_97bad2c1cdaa5df3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_97bad2c1cdaa5df3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_97bad2c1cdaa5df3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_97bad2c1cdaa5df3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_97bad2c1cdaa5df3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_97bad2c1cdaa5df3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_97bad2c1cdaa5df3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_97bad2c1cdaa5df3)]
    #[bench::space_run(args = (8usize), setup = setup_native_97bad2c1cdaa5df3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_97bad2c1cdaa5df3)]
    #[bench::alternating(args = (10usize), setup = setup_native_97bad2c1cdaa5df3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_97bad2c1cdaa5df3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_97bad2c1cdaa5df3)]
    fn native_97bad2c1cdaa5df3(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_97bad2c1cdaa5df3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_97bad2c1cdaa5df3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_97BAD2C1CDAA5DF3,
        GROUP_NAME,
        "count_rust_s_pcmyk_cmyk_rgb_97bad2c1cdaa5df3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_97bad2c1cdaa5df3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_97bad2c1cdaa5df3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_97bad2c1cdaa5df3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_97bad2c1cdaa5df3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_97bad2c1cdaa5df3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_97bad2c1cdaa5df3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_97bad2c1cdaa5df3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_97bad2c1cdaa5df3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_97bad2c1cdaa5df3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_97bad2c1cdaa5df3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_97bad2c1cdaa5df3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_97bad2c1cdaa5df3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_97bad2c1cdaa5df3)]
    fn rust_97bad2c1cdaa5df3(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_97bad2c1cdaa5df3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_97bad2c1cdaa5df3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_97BAD2C1CDAA5DF3,
        GROUP_NAME,
        "count_rust_s_pcmyk_cmyk_rgb_97bad2c1cdaa5df3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_97bad2c1cdaa5df3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_97bad2c1cdaa5df3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_97bad2c1cdaa5df3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_97bad2c1cdaa5df3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_97bad2c1cdaa5df3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_97bad2c1cdaa5df3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_97bad2c1cdaa5df3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_97bad2c1cdaa5df3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_97bad2c1cdaa5df3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_97bad2c1cdaa5df3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_97bad2c1cdaa5df3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_97bad2c1cdaa5df3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_97bad2c1cdaa5df3)]
    fn reference_97bad2c1cdaa5df3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_97bad2c1cdaa5df3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ddff21655eb5f7d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DDFF21655EB5F7D2,
        GROUP_NAME,
        "count_python_s_add_build_implement_ddff21655eb5f7d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ddff21655eb5f7d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ddff21655eb5f7d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ddff21655eb5f7d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ddff21655eb5f7d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ddff21655eb5f7d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ddff21655eb5f7d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ddff21655eb5f7d2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ddff21655eb5f7d2)]
    #[bench::space_run(args = (8usize), setup = setup_native_ddff21655eb5f7d2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ddff21655eb5f7d2)]
    #[bench::alternating(args = (10usize), setup = setup_native_ddff21655eb5f7d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ddff21655eb5f7d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ddff21655eb5f7d2)]
    fn native_ddff21655eb5f7d2(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ddff21655eb5f7d2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ddff21655eb5f7d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DDFF21655EB5F7D2,
        GROUP_NAME,
        "count_rust_s_add_build_implement_ddff21655eb5f7d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ddff21655eb5f7d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ddff21655eb5f7d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ddff21655eb5f7d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ddff21655eb5f7d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ddff21655eb5f7d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ddff21655eb5f7d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ddff21655eb5f7d2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ddff21655eb5f7d2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ddff21655eb5f7d2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ddff21655eb5f7d2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ddff21655eb5f7d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ddff21655eb5f7d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ddff21655eb5f7d2)]
    fn rust_ddff21655eb5f7d2(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ddff21655eb5f7d2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ddff21655eb5f7d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DDFF21655EB5F7D2,
        GROUP_NAME,
        "count_rust_s_add_build_implement_ddff21655eb5f7d2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ddff21655eb5f7d2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ddff21655eb5f7d2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ddff21655eb5f7d2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ddff21655eb5f7d2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ddff21655eb5f7d2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ddff21655eb5f7d2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ddff21655eb5f7d2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ddff21655eb5f7d2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ddff21655eb5f7d2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ddff21655eb5f7d2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ddff21655eb5f7d2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ddff21655eb5f7d2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ddff21655eb5f7d2)]
    fn reference_ddff21655eb5f7d2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ddff21655eb5f7d2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_82d2f462df0e5fc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_82D2F462DF0E5FC7,
        GROUP_NAME,
        "count_python_s_criterion_s_d_82d2f462df0e5fc7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_82d2f462df0e5fc7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_82d2f462df0e5fc7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_82d2f462df0e5fc7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_82d2f462df0e5fc7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_82d2f462df0e5fc7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_82d2f462df0e5fc7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_82d2f462df0e5fc7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_82d2f462df0e5fc7)]
    #[bench::space_run(args = (8usize), setup = setup_native_82d2f462df0e5fc7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_82d2f462df0e5fc7)]
    #[bench::alternating(args = (10usize), setup = setup_native_82d2f462df0e5fc7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_82d2f462df0e5fc7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_82d2f462df0e5fc7)]
    fn native_82d2f462df0e5fc7(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_82d2f462df0e5fc7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_82d2f462df0e5fc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_82D2F462DF0E5FC7,
        GROUP_NAME,
        "count_rust_s_criterion_s_d_82d2f462df0e5fc7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_82d2f462df0e5fc7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_82d2f462df0e5fc7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_82d2f462df0e5fc7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_82d2f462df0e5fc7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_82d2f462df0e5fc7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_82d2f462df0e5fc7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_82d2f462df0e5fc7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_82d2f462df0e5fc7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_82d2f462df0e5fc7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_82d2f462df0e5fc7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_82d2f462df0e5fc7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_82d2f462df0e5fc7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_82d2f462df0e5fc7)]
    fn rust_82d2f462df0e5fc7(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_82d2f462df0e5fc7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_82d2f462df0e5fc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_82D2F462DF0E5FC7,
        GROUP_NAME,
        "count_rust_s_criterion_s_d_82d2f462df0e5fc7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_82d2f462df0e5fc7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_82d2f462df0e5fc7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_82d2f462df0e5fc7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_82d2f462df0e5fc7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_82d2f462df0e5fc7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_82d2f462df0e5fc7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_82d2f462df0e5fc7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_82d2f462df0e5fc7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_82d2f462df0e5fc7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_82d2f462df0e5fc7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_82d2f462df0e5fc7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_82d2f462df0e5fc7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_82d2f462df0e5fc7)]
    fn reference_82d2f462df0e5fc7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_82d2f462df0e5fc7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3e3325ab940d259b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3E3325AB940D259B,
        GROUP_NAME,
        "count_python_s_s_label_s_3e3325ab940d259b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3e3325ab940d259b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3e3325ab940d259b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3e3325ab940d259b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3e3325ab940d259b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3e3325ab940d259b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3e3325ab940d259b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3e3325ab940d259b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3e3325ab940d259b)]
    #[bench::space_run(args = (8usize), setup = setup_native_3e3325ab940d259b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3e3325ab940d259b)]
    #[bench::alternating(args = (10usize), setup = setup_native_3e3325ab940d259b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3e3325ab940d259b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3e3325ab940d259b)]
    fn native_3e3325ab940d259b(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3e3325ab940d259b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3e3325ab940d259b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3E3325AB940D259B,
        GROUP_NAME,
        "count_rust_s_s_label_s_3e3325ab940d259b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3e3325ab940d259b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3e3325ab940d259b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3e3325ab940d259b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3e3325ab940d259b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3e3325ab940d259b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3e3325ab940d259b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3e3325ab940d259b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3e3325ab940d259b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3e3325ab940d259b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3e3325ab940d259b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3e3325ab940d259b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3e3325ab940d259b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3e3325ab940d259b)]
    fn rust_3e3325ab940d259b(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3e3325ab940d259b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3e3325ab940d259b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3E3325AB940D259B,
        GROUP_NAME,
        "count_rust_s_s_label_s_3e3325ab940d259b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3e3325ab940d259b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3e3325ab940d259b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3e3325ab940d259b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3e3325ab940d259b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3e3325ab940d259b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3e3325ab940d259b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3e3325ab940d259b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3e3325ab940d259b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3e3325ab940d259b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3e3325ab940d259b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3e3325ab940d259b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3e3325ab940d259b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3e3325ab940d259b)]
    fn reference_3e3325ab940d259b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3e3325ab940d259b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ebe98b2d9d41db42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EBE98B2D9D41DB42,
        GROUP_NAME,
        "count_python_s_s_label_s_ebe98b2d9d41db42"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ebe98b2d9d41db42)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ebe98b2d9d41db42)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ebe98b2d9d41db42)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ebe98b2d9d41db42)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ebe98b2d9d41db42)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ebe98b2d9d41db42)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ebe98b2d9d41db42)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ebe98b2d9d41db42)]
    #[bench::space_run(args = (8usize), setup = setup_native_ebe98b2d9d41db42)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ebe98b2d9d41db42)]
    #[bench::alternating(args = (10usize), setup = setup_native_ebe98b2d9d41db42)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ebe98b2d9d41db42)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ebe98b2d9d41db42)]
    fn native_ebe98b2d9d41db42(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ebe98b2d9d41db42"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ebe98b2d9d41db42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EBE98B2D9D41DB42,
        GROUP_NAME,
        "count_rust_s_s_label_s_ebe98b2d9d41db42"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ebe98b2d9d41db42)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ebe98b2d9d41db42)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ebe98b2d9d41db42)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ebe98b2d9d41db42)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ebe98b2d9d41db42)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ebe98b2d9d41db42)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ebe98b2d9d41db42)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ebe98b2d9d41db42)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ebe98b2d9d41db42)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ebe98b2d9d41db42)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ebe98b2d9d41db42)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ebe98b2d9d41db42)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ebe98b2d9d41db42)]
    fn rust_ebe98b2d9d41db42(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ebe98b2d9d41db42"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ebe98b2d9d41db42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EBE98B2D9D41DB42,
        GROUP_NAME,
        "count_rust_s_s_label_s_ebe98b2d9d41db42"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ebe98b2d9d41db42)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ebe98b2d9d41db42)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ebe98b2d9d41db42)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ebe98b2d9d41db42)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ebe98b2d9d41db42)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ebe98b2d9d41db42)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ebe98b2d9d41db42)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ebe98b2d9d41db42)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ebe98b2d9d41db42)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ebe98b2d9d41db42)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ebe98b2d9d41db42)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ebe98b2d9d41db42)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ebe98b2d9d41db42)]
    fn reference_ebe98b2d9d41db42(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ebe98b2d9d41db42"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f733d42c00507091(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F733D42C00507091,
        GROUP_NAME,
        "count_python_s_thinking_s_process_f733d42c00507091"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f733d42c00507091)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f733d42c00507091)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f733d42c00507091)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f733d42c00507091)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f733d42c00507091)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f733d42c00507091)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f733d42c00507091)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f733d42c00507091)]
    #[bench::space_run(args = (8usize), setup = setup_native_f733d42c00507091)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f733d42c00507091)]
    #[bench::alternating(args = (10usize), setup = setup_native_f733d42c00507091)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f733d42c00507091)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f733d42c00507091)]
    fn native_f733d42c00507091(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f733d42c00507091"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f733d42c00507091(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F733D42C00507091,
        GROUP_NAME,
        "count_rust_s_thinking_s_process_f733d42c00507091"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f733d42c00507091)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f733d42c00507091)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f733d42c00507091)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f733d42c00507091)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f733d42c00507091)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f733d42c00507091)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f733d42c00507091)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f733d42c00507091)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f733d42c00507091)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f733d42c00507091)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f733d42c00507091)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f733d42c00507091)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f733d42c00507091)]
    fn rust_f733d42c00507091(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f733d42c00507091"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f733d42c00507091(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F733D42C00507091,
        GROUP_NAME,
        "count_rust_s_thinking_s_process_f733d42c00507091"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f733d42c00507091)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f733d42c00507091)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f733d42c00507091)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f733d42c00507091)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f733d42c00507091)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f733d42c00507091)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f733d42c00507091)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f733d42c00507091)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f733d42c00507091)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f733d42c00507091)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f733d42c00507091)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f733d42c00507091)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f733d42c00507091)]
    fn reference_f733d42c00507091(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f733d42c00507091"
        );
        std::hint::black_box(result)
    }
    fn setup_native_47d9d0413b680a50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_47D9D0413B680A50,
        GROUP_NAME,
        "count_python_s_3_3_3_47d9d0413b680a50"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_47d9d0413b680a50)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_47d9d0413b680a50)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_47d9d0413b680a50)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_47d9d0413b680a50)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_47d9d0413b680a50)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_47d9d0413b680a50)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_47d9d0413b680a50)]
    #[bench::zero_run(args = (7usize), setup = setup_native_47d9d0413b680a50)]
    #[bench::space_run(args = (8usize), setup = setup_native_47d9d0413b680a50)]
    #[bench::newline_run(args = (9usize), setup = setup_native_47d9d0413b680a50)]
    #[bench::alternating(args = (10usize), setup = setup_native_47d9d0413b680a50)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_47d9d0413b680a50)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_47d9d0413b680a50)]
    fn native_47d9d0413b680a50(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_47d9d0413b680a50"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_47d9d0413b680a50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_47D9D0413B680A50,
        GROUP_NAME,
        "count_rust_s_3_3_3_47d9d0413b680a50"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_47d9d0413b680a50)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_47d9d0413b680a50)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_47d9d0413b680a50)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_47d9d0413b680a50)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_47d9d0413b680a50)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_47d9d0413b680a50)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_47d9d0413b680a50)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_47d9d0413b680a50)]
    #[bench::space_run(args = (8usize), setup = setup_rust_47d9d0413b680a50)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_47d9d0413b680a50)]
    #[bench::alternating(args = (10usize), setup = setup_rust_47d9d0413b680a50)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_47d9d0413b680a50)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_47d9d0413b680a50)]
    fn rust_47d9d0413b680a50(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_47d9d0413b680a50"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_47d9d0413b680a50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_47D9D0413B680A50,
        GROUP_NAME,
        "count_rust_s_3_3_3_47d9d0413b680a50"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_47d9d0413b680a50)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_47d9d0413b680a50)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_47d9d0413b680a50)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_47d9d0413b680a50)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_47d9d0413b680a50)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_47d9d0413b680a50)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_47d9d0413b680a50)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_47d9d0413b680a50)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_47d9d0413b680a50)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_47d9d0413b680a50)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_47d9d0413b680a50)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_47d9d0413b680a50)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_47d9d0413b680a50)]
    fn reference_47d9d0413b680a50(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_47d9d0413b680a50"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0f3a5d6d1228c7fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0F3A5D6D1228C7FA,
        GROUP_NAME,
        "count_python_s_let_me_know_0f3a5d6d1228c7fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0f3a5d6d1228c7fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0f3a5d6d1228c7fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0f3a5d6d1228c7fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0f3a5d6d1228c7fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0f3a5d6d1228c7fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0f3a5d6d1228c7fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0f3a5d6d1228c7fa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0f3a5d6d1228c7fa)]
    #[bench::space_run(args = (8usize), setup = setup_native_0f3a5d6d1228c7fa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0f3a5d6d1228c7fa)]
    #[bench::alternating(args = (10usize), setup = setup_native_0f3a5d6d1228c7fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0f3a5d6d1228c7fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0f3a5d6d1228c7fa)]
    fn native_0f3a5d6d1228c7fa(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0f3a5d6d1228c7fa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0f3a5d6d1228c7fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0F3A5D6D1228C7FA,
        GROUP_NAME,
        "count_rust_s_let_me_know_0f3a5d6d1228c7fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0f3a5d6d1228c7fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0f3a5d6d1228c7fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0f3a5d6d1228c7fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0f3a5d6d1228c7fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0f3a5d6d1228c7fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0f3a5d6d1228c7fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0f3a5d6d1228c7fa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0f3a5d6d1228c7fa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0f3a5d6d1228c7fa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0f3a5d6d1228c7fa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0f3a5d6d1228c7fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0f3a5d6d1228c7fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0f3a5d6d1228c7fa)]
    fn rust_0f3a5d6d1228c7fa(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0f3a5d6d1228c7fa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f3a5d6d1228c7fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F3A5D6D1228C7FA,
        GROUP_NAME,
        "count_rust_s_let_me_know_0f3a5d6d1228c7fa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f3a5d6d1228c7fa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f3a5d6d1228c7fa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f3a5d6d1228c7fa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f3a5d6d1228c7fa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f3a5d6d1228c7fa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f3a5d6d1228c7fa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f3a5d6d1228c7fa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f3a5d6d1228c7fa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f3a5d6d1228c7fa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f3a5d6d1228c7fa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f3a5d6d1228c7fa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f3a5d6d1228c7fa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f3a5d6d1228c7fa)]
    fn reference_0f3a5d6d1228c7fa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f3a5d6d1228c7fa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4fbec4e56cfbf178(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4FBEC4E56CFBF178,
        GROUP_NAME,
        "count_python_s_sure_certainly_absolutely_4fbec4e56cfbf178"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4fbec4e56cfbf178)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4fbec4e56cfbf178)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4fbec4e56cfbf178)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4fbec4e56cfbf178)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4fbec4e56cfbf178)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4fbec4e56cfbf178)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4fbec4e56cfbf178)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4fbec4e56cfbf178)]
    #[bench::space_run(args = (8usize), setup = setup_native_4fbec4e56cfbf178)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4fbec4e56cfbf178)]
    #[bench::alternating(args = (10usize), setup = setup_native_4fbec4e56cfbf178)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4fbec4e56cfbf178)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4fbec4e56cfbf178)]
    fn native_4fbec4e56cfbf178(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4fbec4e56cfbf178"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4fbec4e56cfbf178(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4FBEC4E56CFBF178,
        GROUP_NAME,
        "count_rust_s_sure_certainly_absolutely_4fbec4e56cfbf178"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4fbec4e56cfbf178)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4fbec4e56cfbf178)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4fbec4e56cfbf178)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4fbec4e56cfbf178)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4fbec4e56cfbf178)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4fbec4e56cfbf178)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4fbec4e56cfbf178)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4fbec4e56cfbf178)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4fbec4e56cfbf178)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4fbec4e56cfbf178)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4fbec4e56cfbf178)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4fbec4e56cfbf178)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4fbec4e56cfbf178)]
    fn rust_4fbec4e56cfbf178(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4fbec4e56cfbf178"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4fbec4e56cfbf178(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4FBEC4E56CFBF178,
        GROUP_NAME,
        "count_rust_s_sure_certainly_absolutely_4fbec4e56cfbf178"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4fbec4e56cfbf178)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4fbec4e56cfbf178)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4fbec4e56cfbf178)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4fbec4e56cfbf178)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4fbec4e56cfbf178)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4fbec4e56cfbf178)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4fbec4e56cfbf178)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4fbec4e56cfbf178)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4fbec4e56cfbf178)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4fbec4e56cfbf178)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4fbec4e56cfbf178)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4fbec4e56cfbf178)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4fbec4e56cfbf178)]
    fn reference_4fbec4e56cfbf178(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4fbec4e56cfbf178"
        );
        std::hint::black_box(result)
    }
    fn setup_native_250e6bbe50d10bdc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_250E6BBE50D10BDC,
        GROUP_NAME,
        "count_python_p_strict_p_count_250e6bbe50d10bdc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_250e6bbe50d10bdc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_250e6bbe50d10bdc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_250e6bbe50d10bdc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_250e6bbe50d10bdc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_250e6bbe50d10bdc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_250e6bbe50d10bdc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_250e6bbe50d10bdc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_250e6bbe50d10bdc)]
    #[bench::space_run(args = (8usize), setup = setup_native_250e6bbe50d10bdc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_250e6bbe50d10bdc)]
    #[bench::alternating(args = (10usize), setup = setup_native_250e6bbe50d10bdc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_250e6bbe50d10bdc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_250e6bbe50d10bdc)]
    fn native_250e6bbe50d10bdc(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_250e6bbe50d10bdc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_250e6bbe50d10bdc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_250E6BBE50D10BDC,
        GROUP_NAME,
        "count_rust_p_strict_p_count_250e6bbe50d10bdc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_250e6bbe50d10bdc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_250e6bbe50d10bdc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_250e6bbe50d10bdc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_250e6bbe50d10bdc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_250e6bbe50d10bdc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_250e6bbe50d10bdc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_250e6bbe50d10bdc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_250e6bbe50d10bdc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_250e6bbe50d10bdc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_250e6bbe50d10bdc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_250e6bbe50d10bdc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_250e6bbe50d10bdc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_250e6bbe50d10bdc)]
    fn rust_250e6bbe50d10bdc(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_250e6bbe50d10bdc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_250e6bbe50d10bdc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_250E6BBE50D10BDC,
        GROUP_NAME,
        "count_rust_p_strict_p_count_250e6bbe50d10bdc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_250e6bbe50d10bdc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_250e6bbe50d10bdc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_250e6bbe50d10bdc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_250e6bbe50d10bdc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_250e6bbe50d10bdc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_250e6bbe50d10bdc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_250e6bbe50d10bdc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_250e6bbe50d10bdc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_250e6bbe50d10bdc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_250e6bbe50d10bdc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_250e6bbe50d10bdc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_250e6bbe50d10bdc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_250e6bbe50d10bdc)]
    fn reference_250e6bbe50d10bdc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_250e6bbe50d10bdc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_83727b02da1a4638(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_83727B02DA1A4638,
        GROUP_NAME,
        "count_python_exclude_gpu_gfx_w_83727b02da1a4638"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_83727b02da1a4638)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_83727b02da1a4638)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_83727b02da1a4638)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_83727b02da1a4638)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_83727b02da1a4638)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_83727b02da1a4638)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_83727b02da1a4638)]
    #[bench::zero_run(args = (7usize), setup = setup_native_83727b02da1a4638)]
    #[bench::space_run(args = (8usize), setup = setup_native_83727b02da1a4638)]
    #[bench::newline_run(args = (9usize), setup = setup_native_83727b02da1a4638)]
    #[bench::alternating(args = (10usize), setup = setup_native_83727b02da1a4638)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_83727b02da1a4638)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_83727b02da1a4638)]
    fn native_83727b02da1a4638(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_83727b02da1a4638"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_83727b02da1a4638(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_83727B02DA1A4638,
        GROUP_NAME,
        "count_rust_exclude_gpu_gfx_w_83727b02da1a4638"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_83727b02da1a4638)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_83727b02da1a4638)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_83727b02da1a4638)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_83727b02da1a4638)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_83727b02da1a4638)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_83727b02da1a4638)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_83727b02da1a4638)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_83727b02da1a4638)]
    #[bench::space_run(args = (8usize), setup = setup_rust_83727b02da1a4638)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_83727b02da1a4638)]
    #[bench::alternating(args = (10usize), setup = setup_rust_83727b02da1a4638)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_83727b02da1a4638)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_83727b02da1a4638)]
    fn rust_83727b02da1a4638(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_83727b02da1a4638"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_83727b02da1a4638(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_83727B02DA1A4638,
        GROUP_NAME,
        "count_rust_exclude_gpu_gfx_w_83727b02da1a4638"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_83727b02da1a4638)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_83727b02da1a4638)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_83727b02da1a4638)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_83727b02da1a4638)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_83727b02da1a4638)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_83727b02da1a4638)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_83727b02da1a4638)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_83727b02da1a4638)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_83727b02da1a4638)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_83727b02da1a4638)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_83727b02da1a4638)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_83727b02da1a4638)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_83727b02da1a4638)]
    fn reference_83727b02da1a4638(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_83727b02da1a4638"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2dfadc01807961bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2DFADC01807961BD,
        GROUP_NAME,
        "count_python_a_pattern_expression_ending_2dfadc01807961bd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2dfadc01807961bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2dfadc01807961bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2dfadc01807961bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2dfadc01807961bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2dfadc01807961bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2dfadc01807961bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2dfadc01807961bd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2dfadc01807961bd)]
    #[bench::space_run(args = (8usize), setup = setup_native_2dfadc01807961bd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2dfadc01807961bd)]
    #[bench::alternating(args = (10usize), setup = setup_native_2dfadc01807961bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2dfadc01807961bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2dfadc01807961bd)]
    fn native_2dfadc01807961bd(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2dfadc01807961bd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2dfadc01807961bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2DFADC01807961BD,
        GROUP_NAME,
        "count_rust_a_pattern_expression_ending_2dfadc01807961bd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2dfadc01807961bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2dfadc01807961bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2dfadc01807961bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2dfadc01807961bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2dfadc01807961bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2dfadc01807961bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2dfadc01807961bd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2dfadc01807961bd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2dfadc01807961bd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2dfadc01807961bd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2dfadc01807961bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2dfadc01807961bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2dfadc01807961bd)]
    fn rust_2dfadc01807961bd(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2dfadc01807961bd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2dfadc01807961bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2DFADC01807961BD,
        GROUP_NAME,
        "count_rust_a_pattern_expression_ending_2dfadc01807961bd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2dfadc01807961bd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2dfadc01807961bd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2dfadc01807961bd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2dfadc01807961bd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2dfadc01807961bd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2dfadc01807961bd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2dfadc01807961bd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2dfadc01807961bd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2dfadc01807961bd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2dfadc01807961bd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2dfadc01807961bd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2dfadc01807961bd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2dfadc01807961bd)]
    fn reference_2dfadc01807961bd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2dfadc01807961bd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8701c6b5439e178c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8701C6B5439E178C,
        GROUP_NAME,
        "count_python_tw_attli_t0_w_8701c6b5439e178c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8701c6b5439e178c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8701c6b5439e178c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8701c6b5439e178c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8701c6b5439e178c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8701c6b5439e178c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8701c6b5439e178c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8701c6b5439e178c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8701c6b5439e178c)]
    #[bench::space_run(args = (8usize), setup = setup_native_8701c6b5439e178c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8701c6b5439e178c)]
    #[bench::alternating(args = (10usize), setup = setup_native_8701c6b5439e178c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8701c6b5439e178c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8701c6b5439e178c)]
    fn native_8701c6b5439e178c(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8701c6b5439e178c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8701c6b5439e178c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8701C6B5439E178C,
        GROUP_NAME,
        "count_rust_tw_attli_t0_w_8701c6b5439e178c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8701c6b5439e178c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8701c6b5439e178c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8701c6b5439e178c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8701c6b5439e178c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8701c6b5439e178c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8701c6b5439e178c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8701c6b5439e178c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8701c6b5439e178c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8701c6b5439e178c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8701c6b5439e178c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8701c6b5439e178c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8701c6b5439e178c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8701c6b5439e178c)]
    fn rust_8701c6b5439e178c(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8701c6b5439e178c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8701c6b5439e178c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8701C6B5439E178C,
        GROUP_NAME,
        "count_rust_tw_attli_t0_w_8701c6b5439e178c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8701c6b5439e178c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8701c6b5439e178c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8701c6b5439e178c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8701c6b5439e178c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8701c6b5439e178c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8701c6b5439e178c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8701c6b5439e178c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8701c6b5439e178c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8701c6b5439e178c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8701c6b5439e178c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8701c6b5439e178c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8701c6b5439e178c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8701c6b5439e178c)]
    fn reference_8701c6b5439e178c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8701c6b5439e178c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cab47e13a08b4767(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CAB47E13A08B4767,
        GROUP_NAME,
        "count_python_t_fvi_gsmwwl_t0_cab47e13a08b4767"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cab47e13a08b4767)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cab47e13a08b4767)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cab47e13a08b4767)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cab47e13a08b4767)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cab47e13a08b4767)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cab47e13a08b4767)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cab47e13a08b4767)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cab47e13a08b4767)]
    #[bench::space_run(args = (8usize), setup = setup_native_cab47e13a08b4767)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cab47e13a08b4767)]
    #[bench::alternating(args = (10usize), setup = setup_native_cab47e13a08b4767)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cab47e13a08b4767)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cab47e13a08b4767)]
    fn native_cab47e13a08b4767(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cab47e13a08b4767"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cab47e13a08b4767(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CAB47E13A08B4767,
        GROUP_NAME,
        "count_rust_t_fvi_gsmwwl_t0_cab47e13a08b4767"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cab47e13a08b4767)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cab47e13a08b4767)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cab47e13a08b4767)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cab47e13a08b4767)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cab47e13a08b4767)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cab47e13a08b4767)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cab47e13a08b4767)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cab47e13a08b4767)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cab47e13a08b4767)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cab47e13a08b4767)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cab47e13a08b4767)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cab47e13a08b4767)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cab47e13a08b4767)]
    fn rust_cab47e13a08b4767(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cab47e13a08b4767"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cab47e13a08b4767(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CAB47E13A08B4767,
        GROUP_NAME,
        "count_rust_t_fvi_gsmwwl_t0_cab47e13a08b4767"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cab47e13a08b4767)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cab47e13a08b4767)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cab47e13a08b4767)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cab47e13a08b4767)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cab47e13a08b4767)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cab47e13a08b4767)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cab47e13a08b4767)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cab47e13a08b4767)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cab47e13a08b4767)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cab47e13a08b4767)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cab47e13a08b4767)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cab47e13a08b4767)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cab47e13a08b4767)]
    fn reference_cab47e13a08b4767(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cab47e13a08b4767"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6dc3863aaf8f4387(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6DC3863AAF8F4387,
        GROUP_NAME,
        "count_python_ttsf_ttsg_t0_t_6dc3863aaf8f4387"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6dc3863aaf8f4387)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6dc3863aaf8f4387)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6dc3863aaf8f4387)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6dc3863aaf8f4387)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6dc3863aaf8f4387)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6dc3863aaf8f4387)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6dc3863aaf8f4387)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6dc3863aaf8f4387)]
    #[bench::space_run(args = (8usize), setup = setup_native_6dc3863aaf8f4387)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6dc3863aaf8f4387)]
    #[bench::alternating(args = (10usize), setup = setup_native_6dc3863aaf8f4387)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6dc3863aaf8f4387)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6dc3863aaf8f4387)]
    fn native_6dc3863aaf8f4387(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6dc3863aaf8f4387"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6dc3863aaf8f4387(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6DC3863AAF8F4387,
        GROUP_NAME,
        "count_rust_ttsf_ttsg_t0_t_6dc3863aaf8f4387"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6dc3863aaf8f4387)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6dc3863aaf8f4387)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6dc3863aaf8f4387)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6dc3863aaf8f4387)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6dc3863aaf8f4387)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6dc3863aaf8f4387)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6dc3863aaf8f4387)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6dc3863aaf8f4387)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6dc3863aaf8f4387)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6dc3863aaf8f4387)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6dc3863aaf8f4387)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6dc3863aaf8f4387)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6dc3863aaf8f4387)]
    fn rust_6dc3863aaf8f4387(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6dc3863aaf8f4387"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6dc3863aaf8f4387(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6DC3863AAF8F4387,
        GROUP_NAME,
        "count_rust_ttsf_ttsg_t0_t_6dc3863aaf8f4387"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6dc3863aaf8f4387)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6dc3863aaf8f4387)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6dc3863aaf8f4387)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6dc3863aaf8f4387)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6dc3863aaf8f4387)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6dc3863aaf8f4387)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6dc3863aaf8f4387)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6dc3863aaf8f4387)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6dc3863aaf8f4387)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6dc3863aaf8f4387)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6dc3863aaf8f4387)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6dc3863aaf8f4387)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6dc3863aaf8f4387)]
    fn reference_6dc3863aaf8f4387(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6dc3863aaf8f4387"
        );
        std::hint::black_box(result)
    }
    fn setup_native_037848d1108f9bcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_037848D1108F9BCD,
        GROUP_NAME,
        "count_python_tm_t0_n_m_037848d1108f9bcd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_037848d1108f9bcd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_037848d1108f9bcd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_037848d1108f9bcd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_037848d1108f9bcd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_037848d1108f9bcd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_037848d1108f9bcd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_037848d1108f9bcd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_037848d1108f9bcd)]
    #[bench::space_run(args = (8usize), setup = setup_native_037848d1108f9bcd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_037848d1108f9bcd)]
    #[bench::alternating(args = (10usize), setup = setup_native_037848d1108f9bcd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_037848d1108f9bcd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_037848d1108f9bcd)]
    fn native_037848d1108f9bcd(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_037848d1108f9bcd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_037848d1108f9bcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_037848D1108F9BCD,
        GROUP_NAME,
        "count_rust_tm_t0_n_m_037848d1108f9bcd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_037848d1108f9bcd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_037848d1108f9bcd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_037848d1108f9bcd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_037848d1108f9bcd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_037848d1108f9bcd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_037848d1108f9bcd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_037848d1108f9bcd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_037848d1108f9bcd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_037848d1108f9bcd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_037848d1108f9bcd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_037848d1108f9bcd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_037848d1108f9bcd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_037848d1108f9bcd)]
    fn rust_037848d1108f9bcd(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_037848d1108f9bcd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_037848d1108f9bcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_037848D1108F9BCD,
        GROUP_NAME,
        "count_rust_tm_t0_n_m_037848d1108f9bcd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_037848d1108f9bcd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_037848d1108f9bcd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_037848d1108f9bcd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_037848d1108f9bcd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_037848d1108f9bcd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_037848d1108f9bcd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_037848d1108f9bcd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_037848d1108f9bcd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_037848d1108f9bcd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_037848d1108f9bcd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_037848d1108f9bcd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_037848d1108f9bcd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_037848d1108f9bcd)]
    fn reference_037848d1108f9bcd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_037848d1108f9bcd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_43f04281e51bba59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_43F04281E51BBA59,
        GROUP_NAME,
        "count_python_tf_t0_f_f_43f04281e51bba59"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_43f04281e51bba59)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_43f04281e51bba59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_43f04281e51bba59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_43f04281e51bba59)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_43f04281e51bba59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_43f04281e51bba59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_43f04281e51bba59)]
    #[bench::zero_run(args = (7usize), setup = setup_native_43f04281e51bba59)]
    #[bench::space_run(args = (8usize), setup = setup_native_43f04281e51bba59)]
    #[bench::newline_run(args = (9usize), setup = setup_native_43f04281e51bba59)]
    #[bench::alternating(args = (10usize), setup = setup_native_43f04281e51bba59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_43f04281e51bba59)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_43f04281e51bba59)]
    fn native_43f04281e51bba59(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_43f04281e51bba59"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_43f04281e51bba59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_43F04281E51BBA59,
        GROUP_NAME,
        "count_rust_tf_t0_f_f_43f04281e51bba59"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_43f04281e51bba59)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_43f04281e51bba59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_43f04281e51bba59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_43f04281e51bba59)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_43f04281e51bba59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_43f04281e51bba59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_43f04281e51bba59)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_43f04281e51bba59)]
    #[bench::space_run(args = (8usize), setup = setup_rust_43f04281e51bba59)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_43f04281e51bba59)]
    #[bench::alternating(args = (10usize), setup = setup_rust_43f04281e51bba59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_43f04281e51bba59)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_43f04281e51bba59)]
    fn rust_43f04281e51bba59(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_43f04281e51bba59"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_43f04281e51bba59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_43F04281E51BBA59,
        GROUP_NAME,
        "count_rust_tf_t0_f_f_43f04281e51bba59"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_43f04281e51bba59)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_43f04281e51bba59)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_43f04281e51bba59)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_43f04281e51bba59)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_43f04281e51bba59)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_43f04281e51bba59)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_43f04281e51bba59)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_43f04281e51bba59)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_43f04281e51bba59)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_43f04281e51bba59)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_43f04281e51bba59)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_43f04281e51bba59)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_43f04281e51bba59)]
    fn reference_43f04281e51bba59(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_43f04281e51bba59"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_16056278342bd2b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_16056278342BD2B4,
        GROUP_NAME,
        "count_rust_tzf_t0_fz_16056278342bd2b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_16056278342bd2b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_16056278342bd2b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_16056278342bd2b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_16056278342bd2b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_16056278342bd2b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_16056278342bd2b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_16056278342bd2b4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_16056278342bd2b4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_16056278342bd2b4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_16056278342bd2b4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_16056278342bd2b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_16056278342bd2b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_16056278342bd2b4)]
    fn rust_16056278342bd2b4(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_16056278342bd2b4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_16056278342bd2b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_16056278342BD2B4,
        GROUP_NAME,
        "count_rust_tzf_t0_fz_16056278342bd2b4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_16056278342bd2b4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_16056278342bd2b4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_16056278342bd2b4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_16056278342bd2b4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_16056278342bd2b4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_16056278342bd2b4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_16056278342bd2b4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_16056278342bd2b4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_16056278342bd2b4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_16056278342bd2b4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_16056278342bd2b4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_16056278342bd2b4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_16056278342bd2b4)]
    fn reference_16056278342bd2b4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_16056278342bd2b4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e756df5d83d45c38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E756DF5D83D45C38,
        GROUP_NAME,
        "count_python_ttw_t0_tw_e756df5d83d45c38"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e756df5d83d45c38)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e756df5d83d45c38)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e756df5d83d45c38)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e756df5d83d45c38)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e756df5d83d45c38)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e756df5d83d45c38)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e756df5d83d45c38)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e756df5d83d45c38)]
    #[bench::space_run(args = (8usize), setup = setup_native_e756df5d83d45c38)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e756df5d83d45c38)]
    #[bench::alternating(args = (10usize), setup = setup_native_e756df5d83d45c38)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e756df5d83d45c38)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e756df5d83d45c38)]
    fn native_e756df5d83d45c38(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e756df5d83d45c38"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e756df5d83d45c38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E756DF5D83D45C38,
        GROUP_NAME,
        "count_rust_ttw_t0_tw_e756df5d83d45c38"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e756df5d83d45c38)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e756df5d83d45c38)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e756df5d83d45c38)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e756df5d83d45c38)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e756df5d83d45c38)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e756df5d83d45c38)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e756df5d83d45c38)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e756df5d83d45c38)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e756df5d83d45c38)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e756df5d83d45c38)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e756df5d83d45c38)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e756df5d83d45c38)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e756df5d83d45c38)]
    fn rust_e756df5d83d45c38(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e756df5d83d45c38"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e756df5d83d45c38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E756DF5D83D45C38,
        GROUP_NAME,
        "count_rust_ttw_t0_tw_e756df5d83d45c38"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e756df5d83d45c38)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e756df5d83d45c38)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e756df5d83d45c38)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e756df5d83d45c38)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e756df5d83d45c38)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e756df5d83d45c38)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e756df5d83d45c38)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e756df5d83d45c38)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e756df5d83d45c38)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e756df5d83d45c38)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e756df5d83d45c38)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e756df5d83d45c38)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e756df5d83d45c38)]
    fn reference_e756df5d83d45c38(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e756df5d83d45c38"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fbb08d59a2e7abf8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FBB08D59A2E7ABF8,
        GROUP_NAME,
        "count_python_tto_t0_to_fbb08d59a2e7abf8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fbb08d59a2e7abf8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fbb08d59a2e7abf8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fbb08d59a2e7abf8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fbb08d59a2e7abf8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fbb08d59a2e7abf8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fbb08d59a2e7abf8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fbb08d59a2e7abf8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fbb08d59a2e7abf8)]
    #[bench::space_run(args = (8usize), setup = setup_native_fbb08d59a2e7abf8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fbb08d59a2e7abf8)]
    #[bench::alternating(args = (10usize), setup = setup_native_fbb08d59a2e7abf8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fbb08d59a2e7abf8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fbb08d59a2e7abf8)]
    fn native_fbb08d59a2e7abf8(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fbb08d59a2e7abf8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fbb08d59a2e7abf8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FBB08D59A2E7ABF8,
        GROUP_NAME,
        "count_rust_tto_t0_to_fbb08d59a2e7abf8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fbb08d59a2e7abf8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fbb08d59a2e7abf8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fbb08d59a2e7abf8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fbb08d59a2e7abf8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fbb08d59a2e7abf8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fbb08d59a2e7abf8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fbb08d59a2e7abf8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fbb08d59a2e7abf8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fbb08d59a2e7abf8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fbb08d59a2e7abf8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fbb08d59a2e7abf8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fbb08d59a2e7abf8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fbb08d59a2e7abf8)]
    fn rust_fbb08d59a2e7abf8(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fbb08d59a2e7abf8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fbb08d59a2e7abf8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FBB08D59A2E7ABF8,
        GROUP_NAME,
        "count_rust_tto_t0_to_fbb08d59a2e7abf8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fbb08d59a2e7abf8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fbb08d59a2e7abf8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fbb08d59a2e7abf8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fbb08d59a2e7abf8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fbb08d59a2e7abf8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fbb08d59a2e7abf8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fbb08d59a2e7abf8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fbb08d59a2e7abf8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fbb08d59a2e7abf8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fbb08d59a2e7abf8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fbb08d59a2e7abf8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fbb08d59a2e7abf8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fbb08d59a2e7abf8)]
    fn reference_fbb08d59a2e7abf8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fbb08d59a2e7abf8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1331b4698209755d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1331B4698209755D,
        GROUP_NAME,
        "count_python_tpa_t0_t_aa_1331b4698209755d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1331b4698209755d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1331b4698209755d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1331b4698209755d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1331b4698209755d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1331b4698209755d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1331b4698209755d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1331b4698209755d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1331b4698209755d)]
    #[bench::space_run(args = (8usize), setup = setup_native_1331b4698209755d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1331b4698209755d)]
    #[bench::alternating(args = (10usize), setup = setup_native_1331b4698209755d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1331b4698209755d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1331b4698209755d)]
    fn native_1331b4698209755d(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1331b4698209755d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1331b4698209755d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1331B4698209755D,
        GROUP_NAME,
        "count_rust_tpa_t0_t_aa_1331b4698209755d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1331b4698209755d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1331b4698209755d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1331b4698209755d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1331b4698209755d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1331b4698209755d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1331b4698209755d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1331b4698209755d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1331b4698209755d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1331b4698209755d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1331b4698209755d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1331b4698209755d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1331b4698209755d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1331b4698209755d)]
    fn rust_1331b4698209755d(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1331b4698209755d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1331b4698209755d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1331B4698209755D,
        GROUP_NAME,
        "count_rust_tpa_t0_t_aa_1331b4698209755d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1331b4698209755d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1331b4698209755d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1331b4698209755d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1331b4698209755d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1331b4698209755d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1331b4698209755d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1331b4698209755d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1331b4698209755d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1331b4698209755d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1331b4698209755d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1331b4698209755d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1331b4698209755d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1331b4698209755d)]
    fn reference_1331b4698209755d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1331b4698209755d"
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
                criterion::BenchmarkId::new(NATIVE_54E79D1D80440C82.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_54e79d1d80440c82(regime);
                    bencher.iter(|| native_54e79d1d80440c82(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_54E79D1D80440C82.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_54e79d1d80440c82(regime);
                    bencher.iter(|| rust_54e79d1d80440c82(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_54E79D1D80440C82.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_54e79d1d80440c82(regime);
                    bencher.iter(|| reference_54e79d1d80440c82(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6C9EC8BDF5FC6201.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6c9ec8bdf5fc6201(regime);
                    bencher.iter(|| native_6c9ec8bdf5fc6201(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6C9EC8BDF5FC6201.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6c9ec8bdf5fc6201(regime);
                    bencher.iter(|| rust_6c9ec8bdf5fc6201(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C9EC8BDF5FC6201.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c9ec8bdf5fc6201(regime);
                    bencher.iter(|| reference_6c9ec8bdf5fc6201(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F24CE43DA41B6D9C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f24ce43da41b6d9c(regime);
                    bencher.iter(|| native_f24ce43da41b6d9c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F24CE43DA41B6D9C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f24ce43da41b6d9c(regime);
                    bencher.iter(|| rust_f24ce43da41b6d9c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F24CE43DA41B6D9C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f24ce43da41b6d9c(regime);
                    bencher.iter(|| reference_f24ce43da41b6d9c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5B1F8053F113FE38.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5b1f8053f113fe38(regime);
                    bencher.iter(|| native_5b1f8053f113fe38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5B1F8053F113FE38.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5b1f8053f113fe38(regime);
                    bencher.iter(|| rust_5b1f8053f113fe38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5B1F8053F113FE38.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5b1f8053f113fe38(regime);
                    bencher.iter(|| reference_5b1f8053f113fe38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0B3DAD669F457067.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0b3dad669f457067(regime);
                    bencher.iter(|| native_0b3dad669f457067(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0B3DAD669F457067.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0b3dad669f457067(regime);
                    bencher.iter(|| rust_0b3dad669f457067(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0B3DAD669F457067.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0b3dad669f457067(regime);
                    bencher.iter(|| reference_0b3dad669f457067(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_085DFD8FFC4DD86A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_085dfd8ffc4dd86a(regime);
                    bencher.iter(|| native_085dfd8ffc4dd86a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_085DFD8FFC4DD86A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_085dfd8ffc4dd86a(regime);
                    bencher.iter(|| rust_085dfd8ffc4dd86a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_085DFD8FFC4DD86A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_085dfd8ffc4dd86a(regime);
                    bencher.iter(|| reference_085dfd8ffc4dd86a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B602D39AFAD95F42.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b602d39afad95f42(regime);
                    bencher.iter(|| native_b602d39afad95f42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B602D39AFAD95F42.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b602d39afad95f42(regime);
                    bencher.iter(|| rust_b602d39afad95f42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B602D39AFAD95F42.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b602d39afad95f42(regime);
                    bencher.iter(|| reference_b602d39afad95f42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2C8D576AE5AE2574.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2c8d576ae5ae2574(regime);
                    bencher.iter(|| native_2c8d576ae5ae2574(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2C8D576AE5AE2574.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2c8d576ae5ae2574(regime);
                    bencher.iter(|| rust_2c8d576ae5ae2574(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2C8D576AE5AE2574.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2c8d576ae5ae2574(regime);
                    bencher.iter(|| reference_2c8d576ae5ae2574(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BC311D1D2FA1C334.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bc311d1d2fa1c334(regime);
                    bencher.iter(|| native_bc311d1d2fa1c334(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BC311D1D2FA1C334.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bc311d1d2fa1c334(regime);
                    bencher.iter(|| rust_bc311d1d2fa1c334(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BC311D1D2FA1C334.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bc311d1d2fa1c334(regime);
                    bencher.iter(|| reference_bc311d1d2fa1c334(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7D16904B49E2FBBE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7d16904b49e2fbbe(regime);
                    bencher.iter(|| rust_7d16904b49e2fbbe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7D16904B49E2FBBE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7d16904b49e2fbbe(regime);
                    bencher.iter(|| reference_7d16904b49e2fbbe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B334240B7E521AA9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b334240b7e521aa9(regime);
                    bencher.iter(|| native_b334240b7e521aa9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B334240B7E521AA9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b334240b7e521aa9(regime);
                    bencher.iter(|| rust_b334240b7e521aa9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B334240B7E521AA9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b334240b7e521aa9(regime);
                    bencher.iter(|| reference_b334240b7e521aa9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_97BAD2C1CDAA5DF3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_97bad2c1cdaa5df3(regime);
                    bencher.iter(|| native_97bad2c1cdaa5df3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_97BAD2C1CDAA5DF3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_97bad2c1cdaa5df3(regime);
                    bencher.iter(|| rust_97bad2c1cdaa5df3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_97BAD2C1CDAA5DF3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_97bad2c1cdaa5df3(regime);
                    bencher.iter(|| reference_97bad2c1cdaa5df3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DDFF21655EB5F7D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ddff21655eb5f7d2(regime);
                    bencher.iter(|| native_ddff21655eb5f7d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DDFF21655EB5F7D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ddff21655eb5f7d2(regime);
                    bencher.iter(|| rust_ddff21655eb5f7d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DDFF21655EB5F7D2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ddff21655eb5f7d2(regime);
                    bencher.iter(|| reference_ddff21655eb5f7d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_82D2F462DF0E5FC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_82d2f462df0e5fc7(regime);
                    bencher.iter(|| native_82d2f462df0e5fc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_82D2F462DF0E5FC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_82d2f462df0e5fc7(regime);
                    bencher.iter(|| rust_82d2f462df0e5fc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_82D2F462DF0E5FC7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_82d2f462df0e5fc7(regime);
                    bencher.iter(|| reference_82d2f462df0e5fc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3E3325AB940D259B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3e3325ab940d259b(regime);
                    bencher.iter(|| native_3e3325ab940d259b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3E3325AB940D259B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3e3325ab940d259b(regime);
                    bencher.iter(|| rust_3e3325ab940d259b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3E3325AB940D259B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3e3325ab940d259b(regime);
                    bencher.iter(|| reference_3e3325ab940d259b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EBE98B2D9D41DB42.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ebe98b2d9d41db42(regime);
                    bencher.iter(|| native_ebe98b2d9d41db42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EBE98B2D9D41DB42.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ebe98b2d9d41db42(regime);
                    bencher.iter(|| rust_ebe98b2d9d41db42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EBE98B2D9D41DB42.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ebe98b2d9d41db42(regime);
                    bencher.iter(|| reference_ebe98b2d9d41db42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F733D42C00507091.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f733d42c00507091(regime);
                    bencher.iter(|| native_f733d42c00507091(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F733D42C00507091.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f733d42c00507091(regime);
                    bencher.iter(|| rust_f733d42c00507091(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F733D42C00507091.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f733d42c00507091(regime);
                    bencher.iter(|| reference_f733d42c00507091(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_47D9D0413B680A50.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_47d9d0413b680a50(regime);
                    bencher.iter(|| native_47d9d0413b680a50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_47D9D0413B680A50.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_47d9d0413b680a50(regime);
                    bencher.iter(|| rust_47d9d0413b680a50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_47D9D0413B680A50.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_47d9d0413b680a50(regime);
                    bencher.iter(|| reference_47d9d0413b680a50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0F3A5D6D1228C7FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0f3a5d6d1228c7fa(regime);
                    bencher.iter(|| native_0f3a5d6d1228c7fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0F3A5D6D1228C7FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0f3a5d6d1228c7fa(regime);
                    bencher.iter(|| rust_0f3a5d6d1228c7fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F3A5D6D1228C7FA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f3a5d6d1228c7fa(regime);
                    bencher.iter(|| reference_0f3a5d6d1228c7fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4FBEC4E56CFBF178.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4fbec4e56cfbf178(regime);
                    bencher.iter(|| native_4fbec4e56cfbf178(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4FBEC4E56CFBF178.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4fbec4e56cfbf178(regime);
                    bencher.iter(|| rust_4fbec4e56cfbf178(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4FBEC4E56CFBF178.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4fbec4e56cfbf178(regime);
                    bencher.iter(|| reference_4fbec4e56cfbf178(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_250E6BBE50D10BDC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_250e6bbe50d10bdc(regime);
                    bencher.iter(|| native_250e6bbe50d10bdc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_250E6BBE50D10BDC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_250e6bbe50d10bdc(regime);
                    bencher.iter(|| rust_250e6bbe50d10bdc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_250E6BBE50D10BDC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_250e6bbe50d10bdc(regime);
                    bencher.iter(|| reference_250e6bbe50d10bdc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_83727B02DA1A4638.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_83727b02da1a4638(regime);
                    bencher.iter(|| native_83727b02da1a4638(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_83727B02DA1A4638.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_83727b02da1a4638(regime);
                    bencher.iter(|| rust_83727b02da1a4638(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_83727B02DA1A4638.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_83727b02da1a4638(regime);
                    bencher.iter(|| reference_83727b02da1a4638(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2DFADC01807961BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2dfadc01807961bd(regime);
                    bencher.iter(|| native_2dfadc01807961bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2DFADC01807961BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2dfadc01807961bd(regime);
                    bencher.iter(|| rust_2dfadc01807961bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2DFADC01807961BD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2dfadc01807961bd(regime);
                    bencher.iter(|| reference_2dfadc01807961bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8701C6B5439E178C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8701c6b5439e178c(regime);
                    bencher.iter(|| native_8701c6b5439e178c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8701C6B5439E178C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8701c6b5439e178c(regime);
                    bencher.iter(|| rust_8701c6b5439e178c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8701C6B5439E178C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8701c6b5439e178c(regime);
                    bencher.iter(|| reference_8701c6b5439e178c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CAB47E13A08B4767.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cab47e13a08b4767(regime);
                    bencher.iter(|| native_cab47e13a08b4767(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CAB47E13A08B4767.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cab47e13a08b4767(regime);
                    bencher.iter(|| rust_cab47e13a08b4767(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CAB47E13A08B4767.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cab47e13a08b4767(regime);
                    bencher.iter(|| reference_cab47e13a08b4767(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6DC3863AAF8F4387.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6dc3863aaf8f4387(regime);
                    bencher.iter(|| native_6dc3863aaf8f4387(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6DC3863AAF8F4387.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6dc3863aaf8f4387(regime);
                    bencher.iter(|| rust_6dc3863aaf8f4387(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6DC3863AAF8F4387.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6dc3863aaf8f4387(regime);
                    bencher.iter(|| reference_6dc3863aaf8f4387(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_037848D1108F9BCD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_037848d1108f9bcd(regime);
                    bencher.iter(|| native_037848d1108f9bcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_037848D1108F9BCD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_037848d1108f9bcd(regime);
                    bencher.iter(|| rust_037848d1108f9bcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_037848D1108F9BCD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_037848d1108f9bcd(regime);
                    bencher.iter(|| reference_037848d1108f9bcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_43F04281E51BBA59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_43f04281e51bba59(regime);
                    bencher.iter(|| native_43f04281e51bba59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_43F04281E51BBA59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_43f04281e51bba59(regime);
                    bencher.iter(|| rust_43f04281e51bba59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_43F04281E51BBA59.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_43f04281e51bba59(regime);
                    bencher.iter(|| reference_43f04281e51bba59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_16056278342BD2B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_16056278342bd2b4(regime);
                    bencher.iter(|| rust_16056278342bd2b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_16056278342BD2B4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_16056278342bd2b4(regime);
                    bencher.iter(|| reference_16056278342bd2b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E756DF5D83D45C38.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e756df5d83d45c38(regime);
                    bencher.iter(|| native_e756df5d83d45c38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E756DF5D83D45C38.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e756df5d83d45c38(regime);
                    bencher.iter(|| rust_e756df5d83d45c38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E756DF5D83D45C38.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e756df5d83d45c38(regime);
                    bencher.iter(|| reference_e756df5d83d45c38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FBB08D59A2E7ABF8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fbb08d59a2e7abf8(regime);
                    bencher.iter(|| native_fbb08d59a2e7abf8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FBB08D59A2E7ABF8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fbb08d59a2e7abf8(regime);
                    bencher.iter(|| rust_fbb08d59a2e7abf8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FBB08D59A2E7ABF8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fbb08d59a2e7abf8(regime);
                    bencher.iter(|| reference_fbb08d59a2e7abf8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1331B4698209755D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1331b4698209755d(regime);
                    bencher.iter(|| native_1331b4698209755d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1331B4698209755D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1331b4698209755d(regime);
                    bencher.iter(|| rust_1331b4698209755d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1331B4698209755D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1331b4698209755d(regime);
                    bencher.iter(|| reference_1331b4698209755d(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_54E79D1D80440C82 , RUST_54E79D1D80440C82 , REFERENCE_54E79D1D80440C82 , NATIVE_6C9EC8BDF5FC6201 , RUST_6C9EC8BDF5FC6201 , REFERENCE_6C9EC8BDF5FC6201 , NATIVE_F24CE43DA41B6D9C , RUST_F24CE43DA41B6D9C , REFERENCE_F24CE43DA41B6D9C , NATIVE_5B1F8053F113FE38 , RUST_5B1F8053F113FE38 , REFERENCE_5B1F8053F113FE38 , NATIVE_0B3DAD669F457067 , RUST_0B3DAD669F457067 , REFERENCE_0B3DAD669F457067 , NATIVE_085DFD8FFC4DD86A , RUST_085DFD8FFC4DD86A , REFERENCE_085DFD8FFC4DD86A , NATIVE_B602D39AFAD95F42 , RUST_B602D39AFAD95F42 , REFERENCE_B602D39AFAD95F42 , NATIVE_2C8D576AE5AE2574 , RUST_2C8D576AE5AE2574 , REFERENCE_2C8D576AE5AE2574 , NATIVE_BC311D1D2FA1C334 , RUST_BC311D1D2FA1C334 , REFERENCE_BC311D1D2FA1C334 , RUST_7D16904B49E2FBBE , REFERENCE_7D16904B49E2FBBE , NATIVE_B334240B7E521AA9 , RUST_B334240B7E521AA9 , REFERENCE_B334240B7E521AA9 , NATIVE_97BAD2C1CDAA5DF3 , RUST_97BAD2C1CDAA5DF3 , REFERENCE_97BAD2C1CDAA5DF3 , NATIVE_DDFF21655EB5F7D2 , RUST_DDFF21655EB5F7D2 , REFERENCE_DDFF21655EB5F7D2 , NATIVE_82D2F462DF0E5FC7 , RUST_82D2F462DF0E5FC7 , REFERENCE_82D2F462DF0E5FC7 , NATIVE_3E3325AB940D259B , RUST_3E3325AB940D259B , REFERENCE_3E3325AB940D259B , NATIVE_EBE98B2D9D41DB42 , RUST_EBE98B2D9D41DB42 , REFERENCE_EBE98B2D9D41DB42 , NATIVE_F733D42C00507091 , RUST_F733D42C00507091 , REFERENCE_F733D42C00507091 , NATIVE_47D9D0413B680A50 , RUST_47D9D0413B680A50 , REFERENCE_47D9D0413B680A50 , NATIVE_0F3A5D6D1228C7FA , RUST_0F3A5D6D1228C7FA , REFERENCE_0F3A5D6D1228C7FA , NATIVE_4FBEC4E56CFBF178 , RUST_4FBEC4E56CFBF178 , REFERENCE_4FBEC4E56CFBF178 , NATIVE_250E6BBE50D10BDC , RUST_250E6BBE50D10BDC , REFERENCE_250E6BBE50D10BDC , NATIVE_83727B02DA1A4638 , RUST_83727B02DA1A4638 , REFERENCE_83727B02DA1A4638 , NATIVE_2DFADC01807961BD , RUST_2DFADC01807961BD , REFERENCE_2DFADC01807961BD , NATIVE_8701C6B5439E178C , RUST_8701C6B5439E178C , REFERENCE_8701C6B5439E178C , NATIVE_CAB47E13A08B4767 , RUST_CAB47E13A08B4767 , REFERENCE_CAB47E13A08B4767 , NATIVE_6DC3863AAF8F4387 , RUST_6DC3863AAF8F4387 , REFERENCE_6DC3863AAF8F4387 , NATIVE_037848D1108F9BCD , RUST_037848D1108F9BCD , REFERENCE_037848D1108F9BCD , NATIVE_43F04281E51BBA59 , RUST_43F04281E51BBA59 , REFERENCE_43F04281E51BBA59 , RUST_16056278342BD2B4 , REFERENCE_16056278342BD2B4 , NATIVE_E756DF5D83D45C38 , RUST_E756DF5D83D45C38 , REFERENCE_E756DF5D83D45C38 , NATIVE_FBB08D59A2E7ABF8 , RUST_FBB08D59A2E7ABF8 , REFERENCE_FBB08D59A2E7ABF8 , NATIVE_1331B4698209755D , RUST_1331B4698209755D , REFERENCE_1331B4698209755D] , } , } ,);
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
