//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_repeat_unicode_anchored_004";
regexity::regex!(
    Native0,
    "^\\s*#\\s*VALID_ARCHITECTURES\\s*=\\s*.*$",
    dialect = Python
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "^\\s*#\\s*VALID_ARCHITECTURES\\s*=\\s*.*$",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^\\s*>>>[ \\t]?", dialect = Python);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^\\s*>>>[ \\t]?", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^\\s*\\.\\.\\.[ \\t]?", dialect = Python);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^\\s*\\.\\.\\.[ \\t]?", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^\\s*#: ?(.*)\r?\n?$", dialect = Python);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^\\s*#: ?(.*)\r?\n?$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^([-+])?(\\d\\d?):?(\\d\\d)?$", dialect = Python);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^([-+])?(\\d\\d?):?(\\d\\d)?$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^[a-z]?\\d{2}[a-z]$", dialect = Python);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^[a-z]?\\d{2}[a-z]$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^[ ]{0,3}(?P<key>[A-Za-z0-9_-]+):\\s*(?P<value>.*)",
    dialect = Python
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "^[ ]{0,3}(?P<key>[A-Za-z0-9_-]+):\\s*(?P<value>.*)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^#?\\s*project\\s*([^\\s]+)/:$", dialect = Python);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^#?\\s*project\\s*([^\\s]+)/:$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^.\\d+$", dialect = Python);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^.\\d+$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^.. _(\\S+?):$", dialect = Python);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^.. _(\\S+?):$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^.. start-badges.*^.. end-badges",
    dialect = Python
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^.. start-badges.*^.. end-badges", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^\\#LWP-Cookies-(\\d+\\.\\d+)", dialect = Python);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^\\#LWP-Cookies-(\\d+\\.\\d+)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^## v(\\d+\\.\\d+\\.\\d+[a-zA-Z0-9]*)\\s",
    dialect = Python
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^## v(\\d+\\.\\d+\\.\\d+[a-zA-Z0-9]*)\\s",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^data:(image/[A-Za-z0-9.+-]+);base64,(.+)$",
    dialect = Python
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^data:(image/[A-Za-z0-9.+-]+);base64,(.+)$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^######## (m\\d+)\\s+\\S", dialect = Python);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^######## (m\\d+)\\s+\\S", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^######## (m\\d+) rc=(-?\\d+) secs=(\\d+)$",
    dialect = Python
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "^######## (m\\d+) rc=(-?\\d+) secs=(\\d+)$",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^ERROR (tests/.*) - (.*): (.*)$",
    dialect = Python
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^ERROR (tests/.*) - (.*): (.*)$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^FAILED (tests/.*) - (.*): (.*)$",
    dialect = Python
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^FAILED (tests/.*) - (.*): (.*)$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^<!-- competitor-eval-candidate:(?P<meta>\\{.*\\}) -->\\s*$",
    dialect = Python
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^<!-- competitor-eval-candidate:(?P<meta>\\{.*\\}) -->\\s*$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^__(T0.*T[pP]q?[0-9])", dialect = Python);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^__(T0.*T[pP]q?[0-9])", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^\"\"\"(.+?)\"\"\"", dialect = Python);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^\"\"\"(.+?)\"\"\"", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "^<summary>([^<]+?) \\(\\d+\\)</summary>",
    dialect = Python
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "^<summary>([^<]+?) \\(\\d+\\)</summary>",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^\\*\\*(.+?)\\*\\*\\s*$", dialect = Python);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^\\*\\*(.+?)\\*\\*\\s*$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^Coverage (?P<attempt>[0-9]+) (?P<label>.+)$",
    dialect = Python
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^Coverage (?P<attempt>[0-9]+) (?P<label>.+)$",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^sensor_write_register\\(0x([0-9a-fA-F]+),\\s*0x([0-9a-fA-F]+)\\);",
    dialect = Python
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "^sensor_write_register\\(0x([0-9a-fA-F]+),\\s*0x([0-9a-fA-F]+)\\);",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^<ipython-input-([0-9]+)-.*>$", dialect = Python);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^<ipython-input-([0-9]+)-.*>$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^sensor_read_register\\(0x([0-9a-fA-F]+)\\);\\s*/\\*\\s*\\[err\\]",
    dialect = Python
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^sensor_read_register\\(0x([0-9a-fA-F]+)\\);\\s*/\\*\\s*\\[err\\]",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^sensor_read_register\\(0x([0-9a-fA-F]+)\\);\\s*/\\*\\s*->\\s*0x([0-9a-fA-F]+)\\s*\\*/",
    dialect = Python
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^sensor_read_register\\(0x([0-9a-fA-F]+)\\);\\s*/\\*\\s*->\\s*0x([0-9a-fA-F]+)\\s*\\*/",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^glyph(\\d+)$", dialect = Python);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^glyph(\\d+)$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^top(\\d+)$", dialect = Python);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^top(\\d+)$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^get(?P<name>.+)$", dialect = Python);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^get(?P<name>.+)$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^SKIPPED \\[(\\d+)\\] (tests/.*): (.*)$",
    dialect = Python
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "^SKIPPED \\[(\\d+)\\] (tests/.*): (.*)$",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 15564usize,
        id: "e1facfaaf8a7b382",
        pattern: "^\\s*#\\s*VALID_ARCHITECTURES\\s*=\\s*.*$",
        engine: "Python re",
        url: "https://github.com/superturtlee/gbl_root_canoe/blob/0ec981a0ef12848ac262dbd50234ee3288245938/submodules/uefi/edk2/BaseTools/Source/Python/UPT/Parser/InfDefineSectionParser.py#L36",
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
        index: 12148usize,
        id: "0afe2dab41f20fa7",
        pattern: "^\\s*>>>[ \\t]?",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/core/inputtransformer2.py#L84",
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
        index: 12194usize,
        id: "9c47a301efb72bbb",
        pattern: "^\\s*\\.\\.\\.[ \\t]?",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/core/inputtransformer2.py#L85",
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
        index: 12024usize,
        id: "4cd1dd4a9b21d4be",
        pattern: "^\\s*#: ?(.*)\r?\n?$",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/pycode/parser.py#L26",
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
        index: 9635usize,
        id: "3190465db340d756",
        pattern: "^([-+])?(\\d\\d?):?(\\d\\d)?$",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/http/cookiejar.py#L136",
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
        index: 15339usize,
        id: "86a7408565b13450",
        pattern: "^[a-z]?\\d{2}[a-z]$",
        engine: "Python re",
        url: "https://github.com/jretz/peri_scribe/blob/d49a2a64bac8ca14994f071f81090c2ab70cbf64/src/peri_scribe/geo_package.py#L241",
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
        index: 10929usize,
        id: "b1a33ad0f2c9d7e6",
        pattern: "^[ ]{0,3}(?P<key>[A-Za-z0-9_-]+):\\s*(?P<value>.*)",
        engine: "Python re",
        url: "https://github.com/mkdocs/mkdocs/blob/2862536793b3c67d9d83c33e0dd6d50a791928f8/mkdocs/utils/meta.py#L52",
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
        index: 14958usize,
        id: "4321ec7debbe6400",
        pattern: "^#?\\s*project\\s*([^\\s]+)/:$",
        engine: "Python re",
        url: "https://github.com/esrlabs/git-repo/blob/09f5180b06edb337b95c03af6a1f770646703a5d/subcmds/push.py#L188",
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
        index: 15008usize,
        id: "f4226aba52e1d0da",
        pattern: "^.\\d+$",
        engine: "Python re",
        url: "https://github.com/VJBots/Rename-Render/blob/6765955dcbb6ceb9ee16f79dcff5ac78d4712946/config.py#L8",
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
        index: 15054usize,
        id: "15ec7f1dfdb01120",
        pattern: "^.. _(\\S+?):$",
        engine: "Python re",
        url: "https://github.com/kovidgoyal/kitty/blob/dc5289beecb0ab52a5a5be6d59c09de988e30f2d/docs/extract-rst-targets.py#L8",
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
        index: 15053usize,
        id: "72f3dae15d12cd7e",
        pattern: "^.. start-badges.*^.. end-badges",
        engine: "Python re",
        url: "https://github.com/deeplearningbrasil/mars-gym/blob/52032e3209fc9f0abd803222bbfc43186e72610b/setup.py#L32",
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
        index: 11693usize,
        id: "3a22f4acb6a4894b",
        pattern: "^\\#LWP-Cookies-(\\d+\\.\\d+)",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/http/cookiejar.py#L1264",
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
        index: 8664usize,
        id: "7537f8d20a5f0a0a",
        pattern: "^## v(\\d+\\.\\d+\\.\\d+[a-zA-Z0-9]*)\\s",
        engine: "Python re",
        url: "https://github.com/pydantic/pydantic/blob/952c239fadf1f64e5d29cbf15d1696548d8ac53c/release/push.py#L24",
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
        index: 15132usize,
        id: "d016a758803748ab",
        pattern: "^data:(image/[A-Za-z0-9.+-]+);base64,(.+)$",
        engine: "Python re",
        url: "https://github.com/kdamfleet-hue/Invoice-Bin-zoma-main/blob/070e867a9cc871bfda8ddb91fee6bb74dd7248ce/app.py#L2016",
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
        index: 15465usize,
        id: "a3bace43a37b1b8f",
        pattern: "^######## (m\\d+)\\s+\\S",
        engine: "Python re",
        url: "https://github.com/metacraft-labs/aztec-avm-runtime/blob/410d76cf31f6c780656e57a776e46f4794f169bc/scratchpad/campaign/m29-review-sweep-sum.py#L29",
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
        index: 15466usize,
        id: "4e4f3bfe0697dd0f",
        pattern: "^######## (m\\d+) rc=(-?\\d+) secs=(\\d+)$",
        engine: "Python re",
        url: "https://github.com/metacraft-labs/aztec-avm-runtime/blob/410d76cf31f6c780656e57a776e46f4794f169bc/scratchpad/campaign/m29-review-sweep-sum.py#L30",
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
        index: 10709usize,
        id: "00729e193980fc13",
        pattern: "^ERROR (tests/.*) - (.*): (.*)$",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/.circleci/parse_test_outputs.py#L41",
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
        index: 10716usize,
        id: "74593f66406800a4",
        pattern: "^FAILED (tests/.*) - (.*): (.*)$",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/.circleci/parse_test_outputs.py#L24",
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
        index: 15535usize,
        id: "acc81061562360f7",
        pattern: "^<!-- competitor-eval-candidate:(?P<meta>\\{.*\\}) -->\\s*$",
        engine: "Python re",
        url: "https://github.com/matrixorigin/moi-benchmark/blob/d97ff7b11c4141fbbbd8a4f5785a77a013b937d9/rag/local-rag-platforms/scripts/evaluation/competitor_eval_runner.py#L682",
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
        index: 15435usize,
        id: "4b1eda076f973f30",
        pattern: "^__(T0.*T[pP]q?[0-9])",
        engine: "Python re",
        url: "https://github.com/JWIMaster/Swift-5.10.1-for-iOS-6/blob/1f2dccbc1251c6e4d65c054d77b99666a5194de7/utils/cmpcodesize/cmpcodesize/compare.py#L33",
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
        index: 8612usize,
        id: "89aa328d63d77d02",
        pattern: "^\"\"\"(.+?)\"\"\"",
        engine: "Python re",
        url: "https://github.com/celery/celery/blob/8d2bccca0478cad48f31a75eaebc0ce389f65425/setup.py#L52",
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
        index: 15481usize,
        id: "c778c9052d9855f3",
        pattern: "^<summary>([^<]+?) \\(\\d+\\)</summary>",
        engine: "Python re",
        url: "https://github.com/nanase/claude-skills/blob/0d752060e7f7b2a3a792494088bdb4ad04a69a06/plugins/flow/skills/pr-review-loop/scripts/pr_findings.py#L17",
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
        index: 15482usize,
        id: "a24943a2e15e7513",
        pattern: "^\\*\\*(.+?)\\*\\*\\s*$",
        engine: "Python re",
        url: "https://github.com/nanase/claude-skills/blob/0d752060e7f7b2a3a792494088bdb4ad04a69a06/plugins/flow/skills/pr-review-loop/scripts/pr_findings.py#L18",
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
        index: 10697usize,
        id: "429313d788ff16de",
        pattern: "^Coverage (?P<attempt>[0-9]+) (?P<label>.+)$",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/.azure-pipelines/scripts/combine-coverage.py#L36",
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
        index: 14965usize,
        id: "6e996b3d26e9a0fc",
        pattern: "^sensor_write_register\\(0x([0-9a-fA-F]+),\\s*0x([0-9a-fA-F]+)\\);",
        engine: "Python re",
        url: "https://github.com/OpenIPC/ipctool/blob/697f1adc10981b780c557f91cc04112e88cd8a7f/tools/trace_segment.py#L26",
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
        index: 15455usize,
        id: "228508db0a5b32d9",
        pattern: "^<ipython-input-([0-9]+)-.*>$",
        engine: "Python re",
        url: "https://github.com/NL2Code/CodeS/blob/0b624ab4ef22b0d9d223f274a986eb27fe090c88/repos/PySnooper-master/pysnooper/tracer.py#L22",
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
        index: 14967usize,
        id: "5e8239c1ab88293c",
        pattern: "^sensor_read_register\\(0x([0-9a-fA-F]+)\\);\\s*/\\*\\s*\\[err\\]",
        engine: "Python re",
        url: "https://github.com/OpenIPC/ipctool/blob/697f1adc10981b780c557f91cc04112e88cd8a7f/tools/trace_segment.py#L30",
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
        index: 14966usize,
        id: "79ea3ee60fc9f487",
        pattern: "^sensor_read_register\\(0x([0-9a-fA-F]+)\\);\\s*/\\*\\s*->\\s*0x([0-9a-fA-F]+)\\s*\\*/",
        engine: "Python re",
        url: "https://github.com/OpenIPC/ipctool/blob/697f1adc10981b780c557f91cc04112e88cd8a7f/tools/trace_segment.py#L27",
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
        index: 15150usize,
        id: "1b0d9dcddb5fbb7d",
        pattern: "^glyph(\\d+)$",
        engine: "Python re",
        url: "https://github.com/Nostidus4/billie/blob/354812924868ee7521f011443af50115f30517a1/backend/venv/Lib/site-packages/fontTools/subset/svg.py#L23",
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
        index: 15488usize,
        id: "4d7371d61430e4fc",
        pattern: "^top(\\d+)$",
        engine: "Python re",
        url: "https://github.com/Hotjiashell/query_rewrite/blob/987d8eab89a767f0edcecf22bb3c67b4107202d6/evaluate.py#L27",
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
        index: 12529usize,
        id: "c7bee16eb2a786af",
        pattern: "^get(?P<name>.+)$",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/configparser.py#L1376",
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
        index: 10846usize,
        id: "e7856bf3baf8adcb",
        pattern: "^SKIPPED \\[(\\d+)\\] (tests/.*): (.*)$",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/.circleci/parse_test_outputs.py#L10",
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
    fn setup_native_e1facfaaf8a7b382(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E1FACFAAF8A7B382,
        GROUP_NAME,
        "count_python_s_s_valid_architectures_e1facfaaf8a7b382"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e1facfaaf8a7b382)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e1facfaaf8a7b382)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e1facfaaf8a7b382)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e1facfaaf8a7b382)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e1facfaaf8a7b382)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e1facfaaf8a7b382)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e1facfaaf8a7b382)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e1facfaaf8a7b382)]
    #[bench::space_run(args = (8usize), setup = setup_native_e1facfaaf8a7b382)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e1facfaaf8a7b382)]
    #[bench::alternating(args = (10usize), setup = setup_native_e1facfaaf8a7b382)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e1facfaaf8a7b382)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e1facfaaf8a7b382)]
    fn native_e1facfaaf8a7b382(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e1facfaaf8a7b382"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e1facfaaf8a7b382(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E1FACFAAF8A7B382,
        GROUP_NAME,
        "count_rust_s_s_valid_architectures_e1facfaaf8a7b382"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e1facfaaf8a7b382)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e1facfaaf8a7b382)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e1facfaaf8a7b382)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e1facfaaf8a7b382)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e1facfaaf8a7b382)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e1facfaaf8a7b382)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e1facfaaf8a7b382)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e1facfaaf8a7b382)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e1facfaaf8a7b382)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e1facfaaf8a7b382)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e1facfaaf8a7b382)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e1facfaaf8a7b382)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e1facfaaf8a7b382)]
    fn rust_e1facfaaf8a7b382(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e1facfaaf8a7b382"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e1facfaaf8a7b382(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E1FACFAAF8A7B382,
        GROUP_NAME,
        "count_rust_s_s_valid_architectures_e1facfaaf8a7b382"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e1facfaaf8a7b382)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e1facfaaf8a7b382)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e1facfaaf8a7b382)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e1facfaaf8a7b382)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e1facfaaf8a7b382)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e1facfaaf8a7b382)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e1facfaaf8a7b382)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e1facfaaf8a7b382)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e1facfaaf8a7b382)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e1facfaaf8a7b382)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e1facfaaf8a7b382)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e1facfaaf8a7b382)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e1facfaaf8a7b382)]
    fn reference_e1facfaaf8a7b382(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e1facfaaf8a7b382"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0afe2dab41f20fa7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0AFE2DAB41F20FA7,
        GROUP_NAME,
        "count_python_s_t_0afe2dab41f20fa7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0afe2dab41f20fa7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0afe2dab41f20fa7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0afe2dab41f20fa7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0afe2dab41f20fa7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0afe2dab41f20fa7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0afe2dab41f20fa7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0afe2dab41f20fa7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0afe2dab41f20fa7)]
    #[bench::space_run(args = (8usize), setup = setup_native_0afe2dab41f20fa7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0afe2dab41f20fa7)]
    #[bench::alternating(args = (10usize), setup = setup_native_0afe2dab41f20fa7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0afe2dab41f20fa7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0afe2dab41f20fa7)]
    fn native_0afe2dab41f20fa7(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0afe2dab41f20fa7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0afe2dab41f20fa7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0AFE2DAB41F20FA7, GROUP_NAME, "count_rust_s_t_0afe2dab41f20fa7")]
    #[bench::empty(args = (0usize), setup = setup_rust_0afe2dab41f20fa7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0afe2dab41f20fa7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0afe2dab41f20fa7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0afe2dab41f20fa7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0afe2dab41f20fa7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0afe2dab41f20fa7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0afe2dab41f20fa7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0afe2dab41f20fa7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0afe2dab41f20fa7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0afe2dab41f20fa7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0afe2dab41f20fa7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0afe2dab41f20fa7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0afe2dab41f20fa7)]
    fn rust_0afe2dab41f20fa7(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0afe2dab41f20fa7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0afe2dab41f20fa7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0AFE2DAB41F20FA7,
        GROUP_NAME,
        "count_rust_s_t_0afe2dab41f20fa7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0afe2dab41f20fa7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0afe2dab41f20fa7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0afe2dab41f20fa7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0afe2dab41f20fa7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0afe2dab41f20fa7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0afe2dab41f20fa7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0afe2dab41f20fa7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0afe2dab41f20fa7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0afe2dab41f20fa7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0afe2dab41f20fa7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0afe2dab41f20fa7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0afe2dab41f20fa7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0afe2dab41f20fa7)]
    fn reference_0afe2dab41f20fa7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0afe2dab41f20fa7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9c47a301efb72bbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9C47A301EFB72BBB,
        GROUP_NAME,
        "count_python_s_t_9c47a301efb72bbb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9c47a301efb72bbb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9c47a301efb72bbb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9c47a301efb72bbb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9c47a301efb72bbb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9c47a301efb72bbb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9c47a301efb72bbb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9c47a301efb72bbb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9c47a301efb72bbb)]
    #[bench::space_run(args = (8usize), setup = setup_native_9c47a301efb72bbb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9c47a301efb72bbb)]
    #[bench::alternating(args = (10usize), setup = setup_native_9c47a301efb72bbb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9c47a301efb72bbb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9c47a301efb72bbb)]
    fn native_9c47a301efb72bbb(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9c47a301efb72bbb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9c47a301efb72bbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9C47A301EFB72BBB, GROUP_NAME, "count_rust_s_t_9c47a301efb72bbb")]
    #[bench::empty(args = (0usize), setup = setup_rust_9c47a301efb72bbb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9c47a301efb72bbb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9c47a301efb72bbb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9c47a301efb72bbb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9c47a301efb72bbb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9c47a301efb72bbb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9c47a301efb72bbb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9c47a301efb72bbb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9c47a301efb72bbb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9c47a301efb72bbb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9c47a301efb72bbb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9c47a301efb72bbb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9c47a301efb72bbb)]
    fn rust_9c47a301efb72bbb(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9c47a301efb72bbb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9c47a301efb72bbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9C47A301EFB72BBB,
        GROUP_NAME,
        "count_rust_s_t_9c47a301efb72bbb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9c47a301efb72bbb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9c47a301efb72bbb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9c47a301efb72bbb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9c47a301efb72bbb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9c47a301efb72bbb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9c47a301efb72bbb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9c47a301efb72bbb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9c47a301efb72bbb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9c47a301efb72bbb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9c47a301efb72bbb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9c47a301efb72bbb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9c47a301efb72bbb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9c47a301efb72bbb)]
    fn reference_9c47a301efb72bbb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9c47a301efb72bbb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4cd1dd4a9b21d4be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_4CD1DD4A9B21D4BE, GROUP_NAME, "count_python_s_4cd1dd4a9b21d4be")]
    #[bench::empty(args = (0usize), setup = setup_native_4cd1dd4a9b21d4be)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4cd1dd4a9b21d4be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4cd1dd4a9b21d4be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4cd1dd4a9b21d4be)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4cd1dd4a9b21d4be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4cd1dd4a9b21d4be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4cd1dd4a9b21d4be)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4cd1dd4a9b21d4be)]
    #[bench::space_run(args = (8usize), setup = setup_native_4cd1dd4a9b21d4be)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4cd1dd4a9b21d4be)]
    #[bench::alternating(args = (10usize), setup = setup_native_4cd1dd4a9b21d4be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4cd1dd4a9b21d4be)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4cd1dd4a9b21d4be)]
    fn native_4cd1dd4a9b21d4be(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4cd1dd4a9b21d4be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4cd1dd4a9b21d4be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4CD1DD4A9B21D4BE, GROUP_NAME, "count_rust_s_4cd1dd4a9b21d4be")]
    #[bench::empty(args = (0usize), setup = setup_rust_4cd1dd4a9b21d4be)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4cd1dd4a9b21d4be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4cd1dd4a9b21d4be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4cd1dd4a9b21d4be)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4cd1dd4a9b21d4be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4cd1dd4a9b21d4be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4cd1dd4a9b21d4be)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4cd1dd4a9b21d4be)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4cd1dd4a9b21d4be)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4cd1dd4a9b21d4be)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4cd1dd4a9b21d4be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4cd1dd4a9b21d4be)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4cd1dd4a9b21d4be)]
    fn rust_4cd1dd4a9b21d4be(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4cd1dd4a9b21d4be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4cd1dd4a9b21d4be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4CD1DD4A9B21D4BE,
        GROUP_NAME,
        "count_rust_s_4cd1dd4a9b21d4be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4cd1dd4a9b21d4be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4cd1dd4a9b21d4be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4cd1dd4a9b21d4be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4cd1dd4a9b21d4be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4cd1dd4a9b21d4be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4cd1dd4a9b21d4be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4cd1dd4a9b21d4be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4cd1dd4a9b21d4be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4cd1dd4a9b21d4be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4cd1dd4a9b21d4be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4cd1dd4a9b21d4be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4cd1dd4a9b21d4be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4cd1dd4a9b21d4be)]
    fn reference_4cd1dd4a9b21d4be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4cd1dd4a9b21d4be"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3190465db340d756(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3190465DB340D756,
        GROUP_NAME,
        "count_python_d_d_d_d_3190465db340d756"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3190465db340d756)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3190465db340d756)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3190465db340d756)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3190465db340d756)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3190465db340d756)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3190465db340d756)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3190465db340d756)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3190465db340d756)]
    #[bench::space_run(args = (8usize), setup = setup_native_3190465db340d756)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3190465db340d756)]
    #[bench::alternating(args = (10usize), setup = setup_native_3190465db340d756)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3190465db340d756)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3190465db340d756)]
    fn native_3190465db340d756(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3190465db340d756"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3190465db340d756(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3190465DB340D756,
        GROUP_NAME,
        "count_rust_d_d_d_d_3190465db340d756"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3190465db340d756)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3190465db340d756)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3190465db340d756)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3190465db340d756)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3190465db340d756)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3190465db340d756)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3190465db340d756)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3190465db340d756)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3190465db340d756)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3190465db340d756)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3190465db340d756)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3190465db340d756)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3190465db340d756)]
    fn rust_3190465db340d756(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3190465db340d756"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3190465db340d756(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3190465DB340D756,
        GROUP_NAME,
        "count_rust_d_d_d_d_3190465db340d756"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3190465db340d756)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3190465db340d756)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3190465db340d756)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3190465db340d756)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3190465db340d756)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3190465db340d756)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3190465db340d756)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3190465db340d756)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3190465db340d756)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3190465db340d756)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3190465db340d756)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3190465db340d756)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3190465db340d756)]
    fn reference_3190465db340d756(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3190465db340d756"
        );
        std::hint::black_box(result)
    }
    fn setup_native_86a7408565b13450(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_86A7408565B13450,
        GROUP_NAME,
        "count_python_a_z_d_2_86a7408565b13450"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_86a7408565b13450)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_86a7408565b13450)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_86a7408565b13450)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_86a7408565b13450)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_86a7408565b13450)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_86a7408565b13450)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_86a7408565b13450)]
    #[bench::zero_run(args = (7usize), setup = setup_native_86a7408565b13450)]
    #[bench::space_run(args = (8usize), setup = setup_native_86a7408565b13450)]
    #[bench::newline_run(args = (9usize), setup = setup_native_86a7408565b13450)]
    #[bench::alternating(args = (10usize), setup = setup_native_86a7408565b13450)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_86a7408565b13450)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_86a7408565b13450)]
    fn native_86a7408565b13450(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_86a7408565b13450"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_86a7408565b13450(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_86A7408565B13450,
        GROUP_NAME,
        "count_rust_a_z_d_2_86a7408565b13450"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_86a7408565b13450)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_86a7408565b13450)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_86a7408565b13450)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_86a7408565b13450)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_86a7408565b13450)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_86a7408565b13450)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_86a7408565b13450)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_86a7408565b13450)]
    #[bench::space_run(args = (8usize), setup = setup_rust_86a7408565b13450)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_86a7408565b13450)]
    #[bench::alternating(args = (10usize), setup = setup_rust_86a7408565b13450)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_86a7408565b13450)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_86a7408565b13450)]
    fn rust_86a7408565b13450(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_86a7408565b13450"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_86a7408565b13450(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_86A7408565B13450,
        GROUP_NAME,
        "count_rust_a_z_d_2_86a7408565b13450"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_86a7408565b13450)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_86a7408565b13450)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_86a7408565b13450)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_86a7408565b13450)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_86a7408565b13450)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_86a7408565b13450)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_86a7408565b13450)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_86a7408565b13450)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_86a7408565b13450)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_86a7408565b13450)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_86a7408565b13450)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_86a7408565b13450)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_86a7408565b13450)]
    fn reference_86a7408565b13450(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_86a7408565b13450"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b1a33ad0f2c9d7e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B1A33AD0F2C9D7E6,
        GROUP_NAME,
        "count_python_0_3_p_key_b1a33ad0f2c9d7e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b1a33ad0f2c9d7e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b1a33ad0f2c9d7e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b1a33ad0f2c9d7e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b1a33ad0f2c9d7e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b1a33ad0f2c9d7e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b1a33ad0f2c9d7e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b1a33ad0f2c9d7e6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b1a33ad0f2c9d7e6)]
    #[bench::space_run(args = (8usize), setup = setup_native_b1a33ad0f2c9d7e6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b1a33ad0f2c9d7e6)]
    #[bench::alternating(args = (10usize), setup = setup_native_b1a33ad0f2c9d7e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b1a33ad0f2c9d7e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b1a33ad0f2c9d7e6)]
    fn native_b1a33ad0f2c9d7e6(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b1a33ad0f2c9d7e6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b1a33ad0f2c9d7e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B1A33AD0F2C9D7E6,
        GROUP_NAME,
        "count_rust_0_3_p_key_b1a33ad0f2c9d7e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b1a33ad0f2c9d7e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b1a33ad0f2c9d7e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b1a33ad0f2c9d7e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b1a33ad0f2c9d7e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b1a33ad0f2c9d7e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b1a33ad0f2c9d7e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b1a33ad0f2c9d7e6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b1a33ad0f2c9d7e6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b1a33ad0f2c9d7e6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b1a33ad0f2c9d7e6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b1a33ad0f2c9d7e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b1a33ad0f2c9d7e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b1a33ad0f2c9d7e6)]
    fn rust_b1a33ad0f2c9d7e6(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b1a33ad0f2c9d7e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b1a33ad0f2c9d7e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B1A33AD0F2C9D7E6,
        GROUP_NAME,
        "count_rust_0_3_p_key_b1a33ad0f2c9d7e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b1a33ad0f2c9d7e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b1a33ad0f2c9d7e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b1a33ad0f2c9d7e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b1a33ad0f2c9d7e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b1a33ad0f2c9d7e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b1a33ad0f2c9d7e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b1a33ad0f2c9d7e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b1a33ad0f2c9d7e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b1a33ad0f2c9d7e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b1a33ad0f2c9d7e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b1a33ad0f2c9d7e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b1a33ad0f2c9d7e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b1a33ad0f2c9d7e6)]
    fn reference_b1a33ad0f2c9d7e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b1a33ad0f2c9d7e6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4321ec7debbe6400(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4321EC7DEBBE6400,
        GROUP_NAME,
        "count_python_s_project_s_s_4321ec7debbe6400"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4321ec7debbe6400)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4321ec7debbe6400)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4321ec7debbe6400)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4321ec7debbe6400)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4321ec7debbe6400)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4321ec7debbe6400)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4321ec7debbe6400)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4321ec7debbe6400)]
    #[bench::space_run(args = (8usize), setup = setup_native_4321ec7debbe6400)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4321ec7debbe6400)]
    #[bench::alternating(args = (10usize), setup = setup_native_4321ec7debbe6400)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4321ec7debbe6400)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4321ec7debbe6400)]
    fn native_4321ec7debbe6400(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4321ec7debbe6400"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4321ec7debbe6400(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4321EC7DEBBE6400,
        GROUP_NAME,
        "count_rust_s_project_s_s_4321ec7debbe6400"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4321ec7debbe6400)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4321ec7debbe6400)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4321ec7debbe6400)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4321ec7debbe6400)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4321ec7debbe6400)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4321ec7debbe6400)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4321ec7debbe6400)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4321ec7debbe6400)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4321ec7debbe6400)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4321ec7debbe6400)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4321ec7debbe6400)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4321ec7debbe6400)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4321ec7debbe6400)]
    fn rust_4321ec7debbe6400(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4321ec7debbe6400"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4321ec7debbe6400(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4321EC7DEBBE6400,
        GROUP_NAME,
        "count_rust_s_project_s_s_4321ec7debbe6400"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4321ec7debbe6400)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4321ec7debbe6400)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4321ec7debbe6400)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4321ec7debbe6400)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4321ec7debbe6400)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4321ec7debbe6400)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4321ec7debbe6400)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4321ec7debbe6400)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4321ec7debbe6400)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4321ec7debbe6400)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4321ec7debbe6400)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4321ec7debbe6400)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4321ec7debbe6400)]
    fn reference_4321ec7debbe6400(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4321ec7debbe6400"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f4226aba52e1d0da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_F4226ABA52E1D0DA, GROUP_NAME, "count_python_d_f4226aba52e1d0da")]
    #[bench::empty(args = (0usize), setup = setup_native_f4226aba52e1d0da)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f4226aba52e1d0da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f4226aba52e1d0da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f4226aba52e1d0da)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f4226aba52e1d0da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f4226aba52e1d0da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f4226aba52e1d0da)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f4226aba52e1d0da)]
    #[bench::space_run(args = (8usize), setup = setup_native_f4226aba52e1d0da)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f4226aba52e1d0da)]
    #[bench::alternating(args = (10usize), setup = setup_native_f4226aba52e1d0da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f4226aba52e1d0da)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f4226aba52e1d0da)]
    fn native_f4226aba52e1d0da(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f4226aba52e1d0da"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f4226aba52e1d0da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F4226ABA52E1D0DA, GROUP_NAME, "count_rust_d_f4226aba52e1d0da")]
    #[bench::empty(args = (0usize), setup = setup_rust_f4226aba52e1d0da)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f4226aba52e1d0da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f4226aba52e1d0da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f4226aba52e1d0da)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f4226aba52e1d0da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f4226aba52e1d0da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f4226aba52e1d0da)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f4226aba52e1d0da)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f4226aba52e1d0da)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f4226aba52e1d0da)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f4226aba52e1d0da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f4226aba52e1d0da)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f4226aba52e1d0da)]
    fn rust_f4226aba52e1d0da(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f4226aba52e1d0da"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f4226aba52e1d0da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F4226ABA52E1D0DA,
        GROUP_NAME,
        "count_rust_d_f4226aba52e1d0da"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f4226aba52e1d0da)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f4226aba52e1d0da)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f4226aba52e1d0da)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f4226aba52e1d0da)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f4226aba52e1d0da)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f4226aba52e1d0da)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f4226aba52e1d0da)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f4226aba52e1d0da)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f4226aba52e1d0da)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f4226aba52e1d0da)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f4226aba52e1d0da)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f4226aba52e1d0da)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f4226aba52e1d0da)]
    fn reference_f4226aba52e1d0da(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f4226aba52e1d0da"
        );
        std::hint::black_box(result)
    }
    fn setup_native_15ec7f1dfdb01120(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_15EC7F1DFDB01120, GROUP_NAME, "count_python_s_15ec7f1dfdb01120")]
    #[bench::empty(args = (0usize), setup = setup_native_15ec7f1dfdb01120)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_15ec7f1dfdb01120)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_15ec7f1dfdb01120)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_15ec7f1dfdb01120)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_15ec7f1dfdb01120)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_15ec7f1dfdb01120)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_15ec7f1dfdb01120)]
    #[bench::zero_run(args = (7usize), setup = setup_native_15ec7f1dfdb01120)]
    #[bench::space_run(args = (8usize), setup = setup_native_15ec7f1dfdb01120)]
    #[bench::newline_run(args = (9usize), setup = setup_native_15ec7f1dfdb01120)]
    #[bench::alternating(args = (10usize), setup = setup_native_15ec7f1dfdb01120)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_15ec7f1dfdb01120)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_15ec7f1dfdb01120)]
    fn native_15ec7f1dfdb01120(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_15ec7f1dfdb01120"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_15ec7f1dfdb01120(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_15EC7F1DFDB01120, GROUP_NAME, "count_rust_s_15ec7f1dfdb01120")]
    #[bench::empty(args = (0usize), setup = setup_rust_15ec7f1dfdb01120)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_15ec7f1dfdb01120)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_15ec7f1dfdb01120)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_15ec7f1dfdb01120)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_15ec7f1dfdb01120)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_15ec7f1dfdb01120)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_15ec7f1dfdb01120)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_15ec7f1dfdb01120)]
    #[bench::space_run(args = (8usize), setup = setup_rust_15ec7f1dfdb01120)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_15ec7f1dfdb01120)]
    #[bench::alternating(args = (10usize), setup = setup_rust_15ec7f1dfdb01120)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_15ec7f1dfdb01120)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_15ec7f1dfdb01120)]
    fn rust_15ec7f1dfdb01120(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_15ec7f1dfdb01120"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_15ec7f1dfdb01120(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_15EC7F1DFDB01120,
        GROUP_NAME,
        "count_rust_s_15ec7f1dfdb01120"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_15ec7f1dfdb01120)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_15ec7f1dfdb01120)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_15ec7f1dfdb01120)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_15ec7f1dfdb01120)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_15ec7f1dfdb01120)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_15ec7f1dfdb01120)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_15ec7f1dfdb01120)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_15ec7f1dfdb01120)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_15ec7f1dfdb01120)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_15ec7f1dfdb01120)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_15ec7f1dfdb01120)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_15ec7f1dfdb01120)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_15ec7f1dfdb01120)]
    fn reference_15ec7f1dfdb01120(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_15ec7f1dfdb01120"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_72f3dae15d12cd7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_72F3DAE15D12CD7E,
        GROUP_NAME,
        "count_rust_start_badges_end_badges_72f3dae15d12cd7e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_72f3dae15d12cd7e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_72f3dae15d12cd7e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_72f3dae15d12cd7e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_72f3dae15d12cd7e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_72f3dae15d12cd7e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_72f3dae15d12cd7e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_72f3dae15d12cd7e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_72f3dae15d12cd7e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_72f3dae15d12cd7e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_72f3dae15d12cd7e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_72f3dae15d12cd7e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_72f3dae15d12cd7e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_72f3dae15d12cd7e)]
    fn rust_72f3dae15d12cd7e(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_72f3dae15d12cd7e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_72f3dae15d12cd7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_72F3DAE15D12CD7E,
        GROUP_NAME,
        "count_rust_start_badges_end_badges_72f3dae15d12cd7e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_72f3dae15d12cd7e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_72f3dae15d12cd7e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_72f3dae15d12cd7e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_72f3dae15d12cd7e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_72f3dae15d12cd7e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_72f3dae15d12cd7e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_72f3dae15d12cd7e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_72f3dae15d12cd7e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_72f3dae15d12cd7e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_72f3dae15d12cd7e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_72f3dae15d12cd7e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_72f3dae15d12cd7e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_72f3dae15d12cd7e)]
    fn reference_72f3dae15d12cd7e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_72f3dae15d12cd7e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3a22f4acb6a4894b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3A22F4ACB6A4894B,
        GROUP_NAME,
        "count_python_lwp_cookies_d_d_3a22f4acb6a4894b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3a22f4acb6a4894b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3a22f4acb6a4894b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3a22f4acb6a4894b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3a22f4acb6a4894b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3a22f4acb6a4894b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3a22f4acb6a4894b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3a22f4acb6a4894b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3a22f4acb6a4894b)]
    #[bench::space_run(args = (8usize), setup = setup_native_3a22f4acb6a4894b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3a22f4acb6a4894b)]
    #[bench::alternating(args = (10usize), setup = setup_native_3a22f4acb6a4894b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3a22f4acb6a4894b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3a22f4acb6a4894b)]
    fn native_3a22f4acb6a4894b(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3a22f4acb6a4894b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3a22f4acb6a4894b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3A22F4ACB6A4894B,
        GROUP_NAME,
        "count_rust_lwp_cookies_d_d_3a22f4acb6a4894b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3a22f4acb6a4894b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3a22f4acb6a4894b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3a22f4acb6a4894b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3a22f4acb6a4894b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3a22f4acb6a4894b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3a22f4acb6a4894b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3a22f4acb6a4894b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3a22f4acb6a4894b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3a22f4acb6a4894b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3a22f4acb6a4894b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3a22f4acb6a4894b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3a22f4acb6a4894b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3a22f4acb6a4894b)]
    fn rust_3a22f4acb6a4894b(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3a22f4acb6a4894b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3a22f4acb6a4894b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3A22F4ACB6A4894B,
        GROUP_NAME,
        "count_rust_lwp_cookies_d_d_3a22f4acb6a4894b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3a22f4acb6a4894b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3a22f4acb6a4894b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3a22f4acb6a4894b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3a22f4acb6a4894b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3a22f4acb6a4894b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3a22f4acb6a4894b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3a22f4acb6a4894b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3a22f4acb6a4894b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3a22f4acb6a4894b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3a22f4acb6a4894b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3a22f4acb6a4894b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3a22f4acb6a4894b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3a22f4acb6a4894b)]
    fn reference_3a22f4acb6a4894b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3a22f4acb6a4894b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7537f8d20a5f0a0a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7537F8D20A5F0A0A,
        GROUP_NAME,
        "count_python_v_d_d_d_7537f8d20a5f0a0a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7537f8d20a5f0a0a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7537f8d20a5f0a0a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7537f8d20a5f0a0a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7537f8d20a5f0a0a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7537f8d20a5f0a0a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7537f8d20a5f0a0a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7537f8d20a5f0a0a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7537f8d20a5f0a0a)]
    #[bench::space_run(args = (8usize), setup = setup_native_7537f8d20a5f0a0a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7537f8d20a5f0a0a)]
    #[bench::alternating(args = (10usize), setup = setup_native_7537f8d20a5f0a0a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7537f8d20a5f0a0a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7537f8d20a5f0a0a)]
    fn native_7537f8d20a5f0a0a(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7537f8d20a5f0a0a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7537f8d20a5f0a0a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7537F8D20A5F0A0A,
        GROUP_NAME,
        "count_rust_v_d_d_d_7537f8d20a5f0a0a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7537f8d20a5f0a0a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7537f8d20a5f0a0a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7537f8d20a5f0a0a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7537f8d20a5f0a0a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7537f8d20a5f0a0a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7537f8d20a5f0a0a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7537f8d20a5f0a0a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7537f8d20a5f0a0a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7537f8d20a5f0a0a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7537f8d20a5f0a0a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7537f8d20a5f0a0a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7537f8d20a5f0a0a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7537f8d20a5f0a0a)]
    fn rust_7537f8d20a5f0a0a(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7537f8d20a5f0a0a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7537f8d20a5f0a0a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7537F8D20A5F0A0A,
        GROUP_NAME,
        "count_rust_v_d_d_d_7537f8d20a5f0a0a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7537f8d20a5f0a0a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7537f8d20a5f0a0a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7537f8d20a5f0a0a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7537f8d20a5f0a0a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7537f8d20a5f0a0a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7537f8d20a5f0a0a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7537f8d20a5f0a0a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7537f8d20a5f0a0a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7537f8d20a5f0a0a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7537f8d20a5f0a0a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7537f8d20a5f0a0a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7537f8d20a5f0a0a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7537f8d20a5f0a0a)]
    fn reference_7537f8d20a5f0a0a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7537f8d20a5f0a0a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d016a758803748ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D016A758803748AB,
        GROUP_NAME,
        "count_python_data_image_a_za_d016a758803748ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d016a758803748ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d016a758803748ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d016a758803748ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d016a758803748ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d016a758803748ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d016a758803748ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d016a758803748ab)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d016a758803748ab)]
    #[bench::space_run(args = (8usize), setup = setup_native_d016a758803748ab)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d016a758803748ab)]
    #[bench::alternating(args = (10usize), setup = setup_native_d016a758803748ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d016a758803748ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d016a758803748ab)]
    fn native_d016a758803748ab(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d016a758803748ab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d016a758803748ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D016A758803748AB,
        GROUP_NAME,
        "count_rust_data_image_a_za_d016a758803748ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d016a758803748ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d016a758803748ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d016a758803748ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d016a758803748ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d016a758803748ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d016a758803748ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d016a758803748ab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d016a758803748ab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d016a758803748ab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d016a758803748ab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d016a758803748ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d016a758803748ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d016a758803748ab)]
    fn rust_d016a758803748ab(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d016a758803748ab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d016a758803748ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D016A758803748AB,
        GROUP_NAME,
        "count_rust_data_image_a_za_d016a758803748ab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d016a758803748ab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d016a758803748ab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d016a758803748ab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d016a758803748ab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d016a758803748ab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d016a758803748ab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d016a758803748ab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d016a758803748ab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d016a758803748ab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d016a758803748ab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d016a758803748ab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d016a758803748ab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d016a758803748ab)]
    fn reference_d016a758803748ab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d016a758803748ab"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a3bace43a37b1b8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A3BACE43A37B1B8F,
        GROUP_NAME,
        "count_python_m_d_s_s_a3bace43a37b1b8f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a3bace43a37b1b8f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a3bace43a37b1b8f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a3bace43a37b1b8f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a3bace43a37b1b8f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a3bace43a37b1b8f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a3bace43a37b1b8f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a3bace43a37b1b8f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a3bace43a37b1b8f)]
    #[bench::space_run(args = (8usize), setup = setup_native_a3bace43a37b1b8f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a3bace43a37b1b8f)]
    #[bench::alternating(args = (10usize), setup = setup_native_a3bace43a37b1b8f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a3bace43a37b1b8f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a3bace43a37b1b8f)]
    fn native_a3bace43a37b1b8f(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a3bace43a37b1b8f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a3bace43a37b1b8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A3BACE43A37B1B8F,
        GROUP_NAME,
        "count_rust_m_d_s_s_a3bace43a37b1b8f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a3bace43a37b1b8f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a3bace43a37b1b8f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a3bace43a37b1b8f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a3bace43a37b1b8f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a3bace43a37b1b8f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a3bace43a37b1b8f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a3bace43a37b1b8f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a3bace43a37b1b8f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a3bace43a37b1b8f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a3bace43a37b1b8f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a3bace43a37b1b8f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a3bace43a37b1b8f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a3bace43a37b1b8f)]
    fn rust_a3bace43a37b1b8f(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a3bace43a37b1b8f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a3bace43a37b1b8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A3BACE43A37B1B8F,
        GROUP_NAME,
        "count_rust_m_d_s_s_a3bace43a37b1b8f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a3bace43a37b1b8f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a3bace43a37b1b8f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a3bace43a37b1b8f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a3bace43a37b1b8f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a3bace43a37b1b8f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a3bace43a37b1b8f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a3bace43a37b1b8f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a3bace43a37b1b8f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a3bace43a37b1b8f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a3bace43a37b1b8f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a3bace43a37b1b8f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a3bace43a37b1b8f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a3bace43a37b1b8f)]
    fn reference_a3bace43a37b1b8f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a3bace43a37b1b8f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4e4f3bfe0697dd0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4E4F3BFE0697DD0F,
        GROUP_NAME,
        "count_python_m_d_rc_d_4e4f3bfe0697dd0f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4e4f3bfe0697dd0f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4e4f3bfe0697dd0f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4e4f3bfe0697dd0f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4e4f3bfe0697dd0f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4e4f3bfe0697dd0f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4e4f3bfe0697dd0f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4e4f3bfe0697dd0f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4e4f3bfe0697dd0f)]
    #[bench::space_run(args = (8usize), setup = setup_native_4e4f3bfe0697dd0f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4e4f3bfe0697dd0f)]
    #[bench::alternating(args = (10usize), setup = setup_native_4e4f3bfe0697dd0f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4e4f3bfe0697dd0f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4e4f3bfe0697dd0f)]
    fn native_4e4f3bfe0697dd0f(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4e4f3bfe0697dd0f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4e4f3bfe0697dd0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4E4F3BFE0697DD0F,
        GROUP_NAME,
        "count_rust_m_d_rc_d_4e4f3bfe0697dd0f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4e4f3bfe0697dd0f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4e4f3bfe0697dd0f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4e4f3bfe0697dd0f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4e4f3bfe0697dd0f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4e4f3bfe0697dd0f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4e4f3bfe0697dd0f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4e4f3bfe0697dd0f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4e4f3bfe0697dd0f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4e4f3bfe0697dd0f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4e4f3bfe0697dd0f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4e4f3bfe0697dd0f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4e4f3bfe0697dd0f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4e4f3bfe0697dd0f)]
    fn rust_4e4f3bfe0697dd0f(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4e4f3bfe0697dd0f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4e4f3bfe0697dd0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4E4F3BFE0697DD0F,
        GROUP_NAME,
        "count_rust_m_d_rc_d_4e4f3bfe0697dd0f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4e4f3bfe0697dd0f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4e4f3bfe0697dd0f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4e4f3bfe0697dd0f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4e4f3bfe0697dd0f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4e4f3bfe0697dd0f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4e4f3bfe0697dd0f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4e4f3bfe0697dd0f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4e4f3bfe0697dd0f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4e4f3bfe0697dd0f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4e4f3bfe0697dd0f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4e4f3bfe0697dd0f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4e4f3bfe0697dd0f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4e4f3bfe0697dd0f)]
    fn reference_4e4f3bfe0697dd0f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4e4f3bfe0697dd0f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_00729e193980fc13(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_00729E193980FC13,
        GROUP_NAME,
        "count_python_error_tests_00729e193980fc13"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_00729e193980fc13)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_00729e193980fc13)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_00729e193980fc13)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_00729e193980fc13)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_00729e193980fc13)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_00729e193980fc13)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_00729e193980fc13)]
    #[bench::zero_run(args = (7usize), setup = setup_native_00729e193980fc13)]
    #[bench::space_run(args = (8usize), setup = setup_native_00729e193980fc13)]
    #[bench::newline_run(args = (9usize), setup = setup_native_00729e193980fc13)]
    #[bench::alternating(args = (10usize), setup = setup_native_00729e193980fc13)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_00729e193980fc13)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_00729e193980fc13)]
    fn native_00729e193980fc13(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_00729e193980fc13"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_00729e193980fc13(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_00729E193980FC13,
        GROUP_NAME,
        "count_rust_error_tests_00729e193980fc13"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_00729e193980fc13)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_00729e193980fc13)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_00729e193980fc13)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_00729e193980fc13)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_00729e193980fc13)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_00729e193980fc13)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_00729e193980fc13)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_00729e193980fc13)]
    #[bench::space_run(args = (8usize), setup = setup_rust_00729e193980fc13)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_00729e193980fc13)]
    #[bench::alternating(args = (10usize), setup = setup_rust_00729e193980fc13)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_00729e193980fc13)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_00729e193980fc13)]
    fn rust_00729e193980fc13(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_00729e193980fc13"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_00729e193980fc13(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_00729E193980FC13,
        GROUP_NAME,
        "count_rust_error_tests_00729e193980fc13"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_00729e193980fc13)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_00729e193980fc13)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_00729e193980fc13)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_00729e193980fc13)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_00729e193980fc13)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_00729e193980fc13)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_00729e193980fc13)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_00729e193980fc13)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_00729e193980fc13)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_00729e193980fc13)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_00729e193980fc13)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_00729e193980fc13)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_00729e193980fc13)]
    fn reference_00729e193980fc13(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_00729e193980fc13"
        );
        std::hint::black_box(result)
    }
    fn setup_native_74593f66406800a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_74593F66406800A4,
        GROUP_NAME,
        "count_python_failed_tests_74593f66406800a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_74593f66406800a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_74593f66406800a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_74593f66406800a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_74593f66406800a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_74593f66406800a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_74593f66406800a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_74593f66406800a4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_74593f66406800a4)]
    #[bench::space_run(args = (8usize), setup = setup_native_74593f66406800a4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_74593f66406800a4)]
    #[bench::alternating(args = (10usize), setup = setup_native_74593f66406800a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_74593f66406800a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_74593f66406800a4)]
    fn native_74593f66406800a4(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_74593f66406800a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_74593f66406800a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_74593F66406800A4,
        GROUP_NAME,
        "count_rust_failed_tests_74593f66406800a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_74593f66406800a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_74593f66406800a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_74593f66406800a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_74593f66406800a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_74593f66406800a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_74593f66406800a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_74593f66406800a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_74593f66406800a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_74593f66406800a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_74593f66406800a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_74593f66406800a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_74593f66406800a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_74593f66406800a4)]
    fn rust_74593f66406800a4(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_74593f66406800a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_74593f66406800a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_74593F66406800A4,
        GROUP_NAME,
        "count_rust_failed_tests_74593f66406800a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_74593f66406800a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_74593f66406800a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_74593f66406800a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_74593f66406800a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_74593f66406800a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_74593f66406800a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_74593f66406800a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_74593f66406800a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_74593f66406800a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_74593f66406800a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_74593f66406800a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_74593f66406800a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_74593f66406800a4)]
    fn reference_74593f66406800a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_74593f66406800a4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_acc81061562360f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ACC81061562360F7,
        GROUP_NAME,
        "count_python_competitor_eval_candidate_p_acc81061562360f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_acc81061562360f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_acc81061562360f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_acc81061562360f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_acc81061562360f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_acc81061562360f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_acc81061562360f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_acc81061562360f7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_acc81061562360f7)]
    #[bench::space_run(args = (8usize), setup = setup_native_acc81061562360f7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_acc81061562360f7)]
    #[bench::alternating(args = (10usize), setup = setup_native_acc81061562360f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_acc81061562360f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_acc81061562360f7)]
    fn native_acc81061562360f7(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_acc81061562360f7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_acc81061562360f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ACC81061562360F7,
        GROUP_NAME,
        "count_rust_competitor_eval_candidate_p_acc81061562360f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_acc81061562360f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_acc81061562360f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_acc81061562360f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_acc81061562360f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_acc81061562360f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_acc81061562360f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_acc81061562360f7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_acc81061562360f7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_acc81061562360f7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_acc81061562360f7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_acc81061562360f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_acc81061562360f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_acc81061562360f7)]
    fn rust_acc81061562360f7(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_acc81061562360f7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_acc81061562360f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ACC81061562360F7,
        GROUP_NAME,
        "count_rust_competitor_eval_candidate_p_acc81061562360f7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_acc81061562360f7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_acc81061562360f7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_acc81061562360f7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_acc81061562360f7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_acc81061562360f7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_acc81061562360f7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_acc81061562360f7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_acc81061562360f7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_acc81061562360f7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_acc81061562360f7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_acc81061562360f7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_acc81061562360f7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_acc81061562360f7)]
    fn reference_acc81061562360f7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_acc81061562360f7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4b1eda076f973f30(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4B1EDA076F973F30,
        GROUP_NAME,
        "count_rust_t0_t_pp_q_4b1eda076f973f30"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4b1eda076f973f30)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4b1eda076f973f30)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4b1eda076f973f30)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4b1eda076f973f30)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4b1eda076f973f30)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4b1eda076f973f30)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4b1eda076f973f30)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4b1eda076f973f30)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4b1eda076f973f30)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4b1eda076f973f30)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4b1eda076f973f30)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4b1eda076f973f30)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4b1eda076f973f30)]
    fn rust_4b1eda076f973f30(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4b1eda076f973f30"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4b1eda076f973f30(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4B1EDA076F973F30,
        GROUP_NAME,
        "count_rust_t0_t_pp_q_4b1eda076f973f30"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4b1eda076f973f30)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4b1eda076f973f30)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4b1eda076f973f30)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4b1eda076f973f30)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4b1eda076f973f30)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4b1eda076f973f30)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4b1eda076f973f30)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4b1eda076f973f30)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4b1eda076f973f30)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4b1eda076f973f30)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4b1eda076f973f30)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4b1eda076f973f30)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4b1eda076f973f30)]
    fn reference_4b1eda076f973f30(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4b1eda076f973f30"
        );
        std::hint::black_box(result)
    }
    fn setup_native_89aa328d63d77d02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_89AA328D63D77D02,
        GROUP_NAME,
        "count_python_pattern_89aa328d63d77d02"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_89aa328d63d77d02)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_89aa328d63d77d02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_89aa328d63d77d02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_89aa328d63d77d02)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_89aa328d63d77d02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_89aa328d63d77d02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_89aa328d63d77d02)]
    #[bench::zero_run(args = (7usize), setup = setup_native_89aa328d63d77d02)]
    #[bench::space_run(args = (8usize), setup = setup_native_89aa328d63d77d02)]
    #[bench::newline_run(args = (9usize), setup = setup_native_89aa328d63d77d02)]
    #[bench::alternating(args = (10usize), setup = setup_native_89aa328d63d77d02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_89aa328d63d77d02)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_89aa328d63d77d02)]
    fn native_89aa328d63d77d02(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_89aa328d63d77d02"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_89aa328d63d77d02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_89AA328D63D77D02,
        GROUP_NAME,
        "count_rust_pattern_89aa328d63d77d02"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_89aa328d63d77d02)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_89aa328d63d77d02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_89aa328d63d77d02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_89aa328d63d77d02)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_89aa328d63d77d02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_89aa328d63d77d02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_89aa328d63d77d02)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_89aa328d63d77d02)]
    #[bench::space_run(args = (8usize), setup = setup_rust_89aa328d63d77d02)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_89aa328d63d77d02)]
    #[bench::alternating(args = (10usize), setup = setup_rust_89aa328d63d77d02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_89aa328d63d77d02)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_89aa328d63d77d02)]
    fn rust_89aa328d63d77d02(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_89aa328d63d77d02"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_89aa328d63d77d02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_89AA328D63D77D02,
        GROUP_NAME,
        "count_rust_pattern_89aa328d63d77d02"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_89aa328d63d77d02)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_89aa328d63d77d02)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_89aa328d63d77d02)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_89aa328d63d77d02)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_89aa328d63d77d02)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_89aa328d63d77d02)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_89aa328d63d77d02)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_89aa328d63d77d02)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_89aa328d63d77d02)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_89aa328d63d77d02)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_89aa328d63d77d02)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_89aa328d63d77d02)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_89aa328d63d77d02)]
    fn reference_89aa328d63d77d02(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_89aa328d63d77d02"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c778c9052d9855f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C778C9052D9855F3,
        GROUP_NAME,
        "count_python_summary_d_summary_c778c9052d9855f3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c778c9052d9855f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c778c9052d9855f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c778c9052d9855f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c778c9052d9855f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c778c9052d9855f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c778c9052d9855f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c778c9052d9855f3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c778c9052d9855f3)]
    #[bench::space_run(args = (8usize), setup = setup_native_c778c9052d9855f3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c778c9052d9855f3)]
    #[bench::alternating(args = (10usize), setup = setup_native_c778c9052d9855f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c778c9052d9855f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c778c9052d9855f3)]
    fn native_c778c9052d9855f3(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c778c9052d9855f3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c778c9052d9855f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C778C9052D9855F3,
        GROUP_NAME,
        "count_rust_summary_d_summary_c778c9052d9855f3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c778c9052d9855f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c778c9052d9855f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c778c9052d9855f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c778c9052d9855f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c778c9052d9855f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c778c9052d9855f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c778c9052d9855f3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c778c9052d9855f3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c778c9052d9855f3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c778c9052d9855f3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c778c9052d9855f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c778c9052d9855f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c778c9052d9855f3)]
    fn rust_c778c9052d9855f3(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c778c9052d9855f3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c778c9052d9855f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C778C9052D9855F3,
        GROUP_NAME,
        "count_rust_summary_d_summary_c778c9052d9855f3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c778c9052d9855f3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c778c9052d9855f3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c778c9052d9855f3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c778c9052d9855f3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c778c9052d9855f3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c778c9052d9855f3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c778c9052d9855f3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c778c9052d9855f3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c778c9052d9855f3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c778c9052d9855f3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c778c9052d9855f3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c778c9052d9855f3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c778c9052d9855f3)]
    fn reference_c778c9052d9855f3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c778c9052d9855f3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a24943a2e15e7513(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_A24943A2E15E7513, GROUP_NAME, "count_python_s_a24943a2e15e7513")]
    #[bench::empty(args = (0usize), setup = setup_native_a24943a2e15e7513)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a24943a2e15e7513)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a24943a2e15e7513)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a24943a2e15e7513)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a24943a2e15e7513)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a24943a2e15e7513)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a24943a2e15e7513)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a24943a2e15e7513)]
    #[bench::space_run(args = (8usize), setup = setup_native_a24943a2e15e7513)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a24943a2e15e7513)]
    #[bench::alternating(args = (10usize), setup = setup_native_a24943a2e15e7513)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a24943a2e15e7513)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a24943a2e15e7513)]
    fn native_a24943a2e15e7513(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a24943a2e15e7513"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a24943a2e15e7513(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A24943A2E15E7513, GROUP_NAME, "count_rust_s_a24943a2e15e7513")]
    #[bench::empty(args = (0usize), setup = setup_rust_a24943a2e15e7513)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a24943a2e15e7513)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a24943a2e15e7513)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a24943a2e15e7513)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a24943a2e15e7513)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a24943a2e15e7513)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a24943a2e15e7513)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a24943a2e15e7513)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a24943a2e15e7513)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a24943a2e15e7513)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a24943a2e15e7513)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a24943a2e15e7513)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a24943a2e15e7513)]
    fn rust_a24943a2e15e7513(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a24943a2e15e7513"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a24943a2e15e7513(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A24943A2E15E7513,
        GROUP_NAME,
        "count_rust_s_a24943a2e15e7513"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a24943a2e15e7513)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a24943a2e15e7513)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a24943a2e15e7513)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a24943a2e15e7513)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a24943a2e15e7513)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a24943a2e15e7513)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a24943a2e15e7513)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a24943a2e15e7513)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a24943a2e15e7513)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a24943a2e15e7513)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a24943a2e15e7513)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a24943a2e15e7513)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a24943a2e15e7513)]
    fn reference_a24943a2e15e7513(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a24943a2e15e7513"
        );
        std::hint::black_box(result)
    }
    fn setup_native_429313d788ff16de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_429313D788FF16DE,
        GROUP_NAME,
        "count_python_coverage_p_attempt_0_429313d788ff16de"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_429313d788ff16de)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_429313d788ff16de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_429313d788ff16de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_429313d788ff16de)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_429313d788ff16de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_429313d788ff16de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_429313d788ff16de)]
    #[bench::zero_run(args = (7usize), setup = setup_native_429313d788ff16de)]
    #[bench::space_run(args = (8usize), setup = setup_native_429313d788ff16de)]
    #[bench::newline_run(args = (9usize), setup = setup_native_429313d788ff16de)]
    #[bench::alternating(args = (10usize), setup = setup_native_429313d788ff16de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_429313d788ff16de)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_429313d788ff16de)]
    fn native_429313d788ff16de(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_429313d788ff16de"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_429313d788ff16de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_429313D788FF16DE,
        GROUP_NAME,
        "count_rust_coverage_p_attempt_0_429313d788ff16de"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_429313d788ff16de)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_429313d788ff16de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_429313d788ff16de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_429313d788ff16de)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_429313d788ff16de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_429313d788ff16de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_429313d788ff16de)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_429313d788ff16de)]
    #[bench::space_run(args = (8usize), setup = setup_rust_429313d788ff16de)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_429313d788ff16de)]
    #[bench::alternating(args = (10usize), setup = setup_rust_429313d788ff16de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_429313d788ff16de)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_429313d788ff16de)]
    fn rust_429313d788ff16de(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_429313d788ff16de"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_429313d788ff16de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_429313D788FF16DE,
        GROUP_NAME,
        "count_rust_coverage_p_attempt_0_429313d788ff16de"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_429313d788ff16de)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_429313d788ff16de)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_429313d788ff16de)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_429313d788ff16de)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_429313d788ff16de)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_429313d788ff16de)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_429313d788ff16de)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_429313d788ff16de)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_429313d788ff16de)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_429313d788ff16de)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_429313d788ff16de)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_429313d788ff16de)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_429313d788ff16de)]
    fn reference_429313d788ff16de(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_429313d788ff16de"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6e996b3d26e9a0fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6E996B3D26E9A0FC,
        GROUP_NAME,
        "count_python_sensor_write_register_0x_6e996b3d26e9a0fc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6e996b3d26e9a0fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6e996b3d26e9a0fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6e996b3d26e9a0fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6e996b3d26e9a0fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6e996b3d26e9a0fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6e996b3d26e9a0fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6e996b3d26e9a0fc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6e996b3d26e9a0fc)]
    #[bench::space_run(args = (8usize), setup = setup_native_6e996b3d26e9a0fc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6e996b3d26e9a0fc)]
    #[bench::alternating(args = (10usize), setup = setup_native_6e996b3d26e9a0fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6e996b3d26e9a0fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6e996b3d26e9a0fc)]
    fn native_6e996b3d26e9a0fc(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6e996b3d26e9a0fc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6e996b3d26e9a0fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6E996B3D26E9A0FC,
        GROUP_NAME,
        "count_rust_sensor_write_register_0x_6e996b3d26e9a0fc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6e996b3d26e9a0fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6e996b3d26e9a0fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6e996b3d26e9a0fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6e996b3d26e9a0fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6e996b3d26e9a0fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6e996b3d26e9a0fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6e996b3d26e9a0fc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6e996b3d26e9a0fc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6e996b3d26e9a0fc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6e996b3d26e9a0fc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6e996b3d26e9a0fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6e996b3d26e9a0fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6e996b3d26e9a0fc)]
    fn rust_6e996b3d26e9a0fc(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6e996b3d26e9a0fc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6e996b3d26e9a0fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6E996B3D26E9A0FC,
        GROUP_NAME,
        "count_rust_sensor_write_register_0x_6e996b3d26e9a0fc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6e996b3d26e9a0fc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6e996b3d26e9a0fc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6e996b3d26e9a0fc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6e996b3d26e9a0fc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6e996b3d26e9a0fc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6e996b3d26e9a0fc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6e996b3d26e9a0fc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6e996b3d26e9a0fc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6e996b3d26e9a0fc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6e996b3d26e9a0fc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6e996b3d26e9a0fc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6e996b3d26e9a0fc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6e996b3d26e9a0fc)]
    fn reference_6e996b3d26e9a0fc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6e996b3d26e9a0fc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_228508db0a5b32d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_228508DB0A5B32D9,
        GROUP_NAME,
        "count_python_ipython_input_0_9_228508db0a5b32d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_228508db0a5b32d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_228508db0a5b32d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_228508db0a5b32d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_228508db0a5b32d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_228508db0a5b32d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_228508db0a5b32d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_228508db0a5b32d9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_228508db0a5b32d9)]
    #[bench::space_run(args = (8usize), setup = setup_native_228508db0a5b32d9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_228508db0a5b32d9)]
    #[bench::alternating(args = (10usize), setup = setup_native_228508db0a5b32d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_228508db0a5b32d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_228508db0a5b32d9)]
    fn native_228508db0a5b32d9(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_228508db0a5b32d9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_228508db0a5b32d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_228508DB0A5B32D9,
        GROUP_NAME,
        "count_rust_ipython_input_0_9_228508db0a5b32d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_228508db0a5b32d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_228508db0a5b32d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_228508db0a5b32d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_228508db0a5b32d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_228508db0a5b32d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_228508db0a5b32d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_228508db0a5b32d9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_228508db0a5b32d9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_228508db0a5b32d9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_228508db0a5b32d9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_228508db0a5b32d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_228508db0a5b32d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_228508db0a5b32d9)]
    fn rust_228508db0a5b32d9(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_228508db0a5b32d9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_228508db0a5b32d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_228508DB0A5B32D9,
        GROUP_NAME,
        "count_rust_ipython_input_0_9_228508db0a5b32d9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_228508db0a5b32d9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_228508db0a5b32d9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_228508db0a5b32d9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_228508db0a5b32d9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_228508db0a5b32d9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_228508db0a5b32d9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_228508db0a5b32d9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_228508db0a5b32d9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_228508db0a5b32d9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_228508db0a5b32d9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_228508db0a5b32d9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_228508db0a5b32d9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_228508db0a5b32d9)]
    fn reference_228508db0a5b32d9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_228508db0a5b32d9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5e8239c1ab88293c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5E8239C1AB88293C,
        GROUP_NAME,
        "count_python_sensor_read_register_0x_5e8239c1ab88293c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5e8239c1ab88293c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5e8239c1ab88293c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5e8239c1ab88293c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5e8239c1ab88293c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5e8239c1ab88293c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5e8239c1ab88293c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5e8239c1ab88293c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5e8239c1ab88293c)]
    #[bench::space_run(args = (8usize), setup = setup_native_5e8239c1ab88293c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5e8239c1ab88293c)]
    #[bench::alternating(args = (10usize), setup = setup_native_5e8239c1ab88293c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5e8239c1ab88293c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5e8239c1ab88293c)]
    fn native_5e8239c1ab88293c(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5e8239c1ab88293c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5e8239c1ab88293c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5E8239C1AB88293C,
        GROUP_NAME,
        "count_rust_sensor_read_register_0x_5e8239c1ab88293c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5e8239c1ab88293c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5e8239c1ab88293c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5e8239c1ab88293c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5e8239c1ab88293c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5e8239c1ab88293c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5e8239c1ab88293c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5e8239c1ab88293c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5e8239c1ab88293c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5e8239c1ab88293c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5e8239c1ab88293c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5e8239c1ab88293c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5e8239c1ab88293c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5e8239c1ab88293c)]
    fn rust_5e8239c1ab88293c(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5e8239c1ab88293c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5e8239c1ab88293c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5E8239C1AB88293C,
        GROUP_NAME,
        "count_rust_sensor_read_register_0x_5e8239c1ab88293c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5e8239c1ab88293c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5e8239c1ab88293c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5e8239c1ab88293c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5e8239c1ab88293c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5e8239c1ab88293c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5e8239c1ab88293c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5e8239c1ab88293c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5e8239c1ab88293c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5e8239c1ab88293c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5e8239c1ab88293c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5e8239c1ab88293c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5e8239c1ab88293c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5e8239c1ab88293c)]
    fn reference_5e8239c1ab88293c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5e8239c1ab88293c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_79ea3ee60fc9f487(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_79EA3EE60FC9F487,
        GROUP_NAME,
        "count_python_sensor_read_register_0x_79ea3ee60fc9f487"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_79ea3ee60fc9f487)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_79ea3ee60fc9f487)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_79ea3ee60fc9f487)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_79ea3ee60fc9f487)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_79ea3ee60fc9f487)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_79ea3ee60fc9f487)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_79ea3ee60fc9f487)]
    #[bench::zero_run(args = (7usize), setup = setup_native_79ea3ee60fc9f487)]
    #[bench::space_run(args = (8usize), setup = setup_native_79ea3ee60fc9f487)]
    #[bench::newline_run(args = (9usize), setup = setup_native_79ea3ee60fc9f487)]
    #[bench::alternating(args = (10usize), setup = setup_native_79ea3ee60fc9f487)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_79ea3ee60fc9f487)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_79ea3ee60fc9f487)]
    fn native_79ea3ee60fc9f487(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_79ea3ee60fc9f487"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_79ea3ee60fc9f487(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_79EA3EE60FC9F487,
        GROUP_NAME,
        "count_rust_sensor_read_register_0x_79ea3ee60fc9f487"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_79ea3ee60fc9f487)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_79ea3ee60fc9f487)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_79ea3ee60fc9f487)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_79ea3ee60fc9f487)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_79ea3ee60fc9f487)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_79ea3ee60fc9f487)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_79ea3ee60fc9f487)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_79ea3ee60fc9f487)]
    #[bench::space_run(args = (8usize), setup = setup_rust_79ea3ee60fc9f487)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_79ea3ee60fc9f487)]
    #[bench::alternating(args = (10usize), setup = setup_rust_79ea3ee60fc9f487)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_79ea3ee60fc9f487)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_79ea3ee60fc9f487)]
    fn rust_79ea3ee60fc9f487(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_79ea3ee60fc9f487"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_79ea3ee60fc9f487(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_79EA3EE60FC9F487,
        GROUP_NAME,
        "count_rust_sensor_read_register_0x_79ea3ee60fc9f487"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_79ea3ee60fc9f487)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_79ea3ee60fc9f487)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_79ea3ee60fc9f487)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_79ea3ee60fc9f487)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_79ea3ee60fc9f487)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_79ea3ee60fc9f487)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_79ea3ee60fc9f487)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_79ea3ee60fc9f487)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_79ea3ee60fc9f487)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_79ea3ee60fc9f487)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_79ea3ee60fc9f487)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_79ea3ee60fc9f487)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_79ea3ee60fc9f487)]
    fn reference_79ea3ee60fc9f487(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_79ea3ee60fc9f487"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1b0d9dcddb5fbb7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1B0D9DCDDB5FBB7D,
        GROUP_NAME,
        "count_python_glyph_d_1b0d9dcddb5fbb7d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1b0d9dcddb5fbb7d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1b0d9dcddb5fbb7d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1b0d9dcddb5fbb7d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1b0d9dcddb5fbb7d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1b0d9dcddb5fbb7d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1b0d9dcddb5fbb7d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1b0d9dcddb5fbb7d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1b0d9dcddb5fbb7d)]
    #[bench::space_run(args = (8usize), setup = setup_native_1b0d9dcddb5fbb7d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1b0d9dcddb5fbb7d)]
    #[bench::alternating(args = (10usize), setup = setup_native_1b0d9dcddb5fbb7d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1b0d9dcddb5fbb7d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1b0d9dcddb5fbb7d)]
    fn native_1b0d9dcddb5fbb7d(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1b0d9dcddb5fbb7d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b0d9dcddb5fbb7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1B0D9DCDDB5FBB7D,
        GROUP_NAME,
        "count_rust_glyph_d_1b0d9dcddb5fbb7d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1b0d9dcddb5fbb7d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b0d9dcddb5fbb7d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b0d9dcddb5fbb7d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b0d9dcddb5fbb7d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b0d9dcddb5fbb7d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b0d9dcddb5fbb7d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b0d9dcddb5fbb7d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b0d9dcddb5fbb7d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b0d9dcddb5fbb7d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b0d9dcddb5fbb7d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b0d9dcddb5fbb7d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b0d9dcddb5fbb7d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b0d9dcddb5fbb7d)]
    fn rust_1b0d9dcddb5fbb7d(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b0d9dcddb5fbb7d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b0d9dcddb5fbb7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B0D9DCDDB5FBB7D,
        GROUP_NAME,
        "count_rust_glyph_d_1b0d9dcddb5fbb7d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b0d9dcddb5fbb7d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b0d9dcddb5fbb7d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b0d9dcddb5fbb7d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b0d9dcddb5fbb7d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b0d9dcddb5fbb7d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b0d9dcddb5fbb7d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b0d9dcddb5fbb7d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b0d9dcddb5fbb7d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b0d9dcddb5fbb7d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b0d9dcddb5fbb7d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b0d9dcddb5fbb7d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b0d9dcddb5fbb7d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b0d9dcddb5fbb7d)]
    fn reference_1b0d9dcddb5fbb7d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b0d9dcddb5fbb7d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4d7371d61430e4fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4D7371D61430E4FC,
        GROUP_NAME,
        "count_python_top_d_4d7371d61430e4fc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4d7371d61430e4fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4d7371d61430e4fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4d7371d61430e4fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4d7371d61430e4fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4d7371d61430e4fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4d7371d61430e4fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4d7371d61430e4fc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4d7371d61430e4fc)]
    #[bench::space_run(args = (8usize), setup = setup_native_4d7371d61430e4fc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4d7371d61430e4fc)]
    #[bench::alternating(args = (10usize), setup = setup_native_4d7371d61430e4fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4d7371d61430e4fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4d7371d61430e4fc)]
    fn native_4d7371d61430e4fc(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4d7371d61430e4fc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4d7371d61430e4fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4D7371D61430E4FC, GROUP_NAME, "count_rust_top_d_4d7371d61430e4fc")]
    #[bench::empty(args = (0usize), setup = setup_rust_4d7371d61430e4fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4d7371d61430e4fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4d7371d61430e4fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4d7371d61430e4fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4d7371d61430e4fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4d7371d61430e4fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4d7371d61430e4fc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4d7371d61430e4fc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4d7371d61430e4fc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4d7371d61430e4fc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4d7371d61430e4fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4d7371d61430e4fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4d7371d61430e4fc)]
    fn rust_4d7371d61430e4fc(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4d7371d61430e4fc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4d7371d61430e4fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4D7371D61430E4FC,
        GROUP_NAME,
        "count_rust_top_d_4d7371d61430e4fc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4d7371d61430e4fc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4d7371d61430e4fc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4d7371d61430e4fc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4d7371d61430e4fc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4d7371d61430e4fc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4d7371d61430e4fc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4d7371d61430e4fc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4d7371d61430e4fc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4d7371d61430e4fc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4d7371d61430e4fc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4d7371d61430e4fc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4d7371d61430e4fc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4d7371d61430e4fc)]
    fn reference_4d7371d61430e4fc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4d7371d61430e4fc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c7bee16eb2a786af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C7BEE16EB2A786AF,
        GROUP_NAME,
        "count_python_get_p_name_c7bee16eb2a786af"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c7bee16eb2a786af)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c7bee16eb2a786af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c7bee16eb2a786af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c7bee16eb2a786af)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c7bee16eb2a786af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c7bee16eb2a786af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c7bee16eb2a786af)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c7bee16eb2a786af)]
    #[bench::space_run(args = (8usize), setup = setup_native_c7bee16eb2a786af)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c7bee16eb2a786af)]
    #[bench::alternating(args = (10usize), setup = setup_native_c7bee16eb2a786af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c7bee16eb2a786af)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c7bee16eb2a786af)]
    fn native_c7bee16eb2a786af(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c7bee16eb2a786af"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c7bee16eb2a786af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C7BEE16EB2A786AF,
        GROUP_NAME,
        "count_rust_get_p_name_c7bee16eb2a786af"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c7bee16eb2a786af)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c7bee16eb2a786af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c7bee16eb2a786af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c7bee16eb2a786af)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c7bee16eb2a786af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c7bee16eb2a786af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c7bee16eb2a786af)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c7bee16eb2a786af)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c7bee16eb2a786af)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c7bee16eb2a786af)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c7bee16eb2a786af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c7bee16eb2a786af)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c7bee16eb2a786af)]
    fn rust_c7bee16eb2a786af(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c7bee16eb2a786af"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c7bee16eb2a786af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C7BEE16EB2A786AF,
        GROUP_NAME,
        "count_rust_get_p_name_c7bee16eb2a786af"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c7bee16eb2a786af)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c7bee16eb2a786af)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c7bee16eb2a786af)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c7bee16eb2a786af)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c7bee16eb2a786af)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c7bee16eb2a786af)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c7bee16eb2a786af)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c7bee16eb2a786af)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c7bee16eb2a786af)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c7bee16eb2a786af)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c7bee16eb2a786af)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c7bee16eb2a786af)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c7bee16eb2a786af)]
    fn reference_c7bee16eb2a786af(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c7bee16eb2a786af"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e7856bf3baf8adcb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E7856BF3BAF8ADCB,
        GROUP_NAME,
        "count_python_skipped_d_tests_e7856bf3baf8adcb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e7856bf3baf8adcb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e7856bf3baf8adcb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e7856bf3baf8adcb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e7856bf3baf8adcb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e7856bf3baf8adcb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e7856bf3baf8adcb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e7856bf3baf8adcb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e7856bf3baf8adcb)]
    #[bench::space_run(args = (8usize), setup = setup_native_e7856bf3baf8adcb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e7856bf3baf8adcb)]
    #[bench::alternating(args = (10usize), setup = setup_native_e7856bf3baf8adcb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e7856bf3baf8adcb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e7856bf3baf8adcb)]
    fn native_e7856bf3baf8adcb(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e7856bf3baf8adcb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e7856bf3baf8adcb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E7856BF3BAF8ADCB,
        GROUP_NAME,
        "count_rust_skipped_d_tests_e7856bf3baf8adcb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e7856bf3baf8adcb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e7856bf3baf8adcb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e7856bf3baf8adcb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e7856bf3baf8adcb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e7856bf3baf8adcb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e7856bf3baf8adcb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e7856bf3baf8adcb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e7856bf3baf8adcb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e7856bf3baf8adcb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e7856bf3baf8adcb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e7856bf3baf8adcb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e7856bf3baf8adcb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e7856bf3baf8adcb)]
    fn rust_e7856bf3baf8adcb(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e7856bf3baf8adcb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e7856bf3baf8adcb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E7856BF3BAF8ADCB,
        GROUP_NAME,
        "count_rust_skipped_d_tests_e7856bf3baf8adcb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e7856bf3baf8adcb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e7856bf3baf8adcb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e7856bf3baf8adcb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e7856bf3baf8adcb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e7856bf3baf8adcb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e7856bf3baf8adcb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e7856bf3baf8adcb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e7856bf3baf8adcb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e7856bf3baf8adcb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e7856bf3baf8adcb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e7856bf3baf8adcb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e7856bf3baf8adcb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e7856bf3baf8adcb)]
    fn reference_e7856bf3baf8adcb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e7856bf3baf8adcb"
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
                criterion::BenchmarkId::new(NATIVE_E1FACFAAF8A7B382.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e1facfaaf8a7b382(regime);
                    bencher.iter(|| native_e1facfaaf8a7b382(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E1FACFAAF8A7B382.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e1facfaaf8a7b382(regime);
                    bencher.iter(|| rust_e1facfaaf8a7b382(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E1FACFAAF8A7B382.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e1facfaaf8a7b382(regime);
                    bencher.iter(|| reference_e1facfaaf8a7b382(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0AFE2DAB41F20FA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0afe2dab41f20fa7(regime);
                    bencher.iter(|| native_0afe2dab41f20fa7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0AFE2DAB41F20FA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0afe2dab41f20fa7(regime);
                    bencher.iter(|| rust_0afe2dab41f20fa7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0AFE2DAB41F20FA7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0afe2dab41f20fa7(regime);
                    bencher.iter(|| reference_0afe2dab41f20fa7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9C47A301EFB72BBB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9c47a301efb72bbb(regime);
                    bencher.iter(|| native_9c47a301efb72bbb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9C47A301EFB72BBB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9c47a301efb72bbb(regime);
                    bencher.iter(|| rust_9c47a301efb72bbb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9C47A301EFB72BBB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9c47a301efb72bbb(regime);
                    bencher.iter(|| reference_9c47a301efb72bbb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4CD1DD4A9B21D4BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4cd1dd4a9b21d4be(regime);
                    bencher.iter(|| native_4cd1dd4a9b21d4be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4CD1DD4A9B21D4BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4cd1dd4a9b21d4be(regime);
                    bencher.iter(|| rust_4cd1dd4a9b21d4be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4CD1DD4A9B21D4BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4cd1dd4a9b21d4be(regime);
                    bencher.iter(|| reference_4cd1dd4a9b21d4be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3190465DB340D756.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3190465db340d756(regime);
                    bencher.iter(|| native_3190465db340d756(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3190465DB340D756.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3190465db340d756(regime);
                    bencher.iter(|| rust_3190465db340d756(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3190465DB340D756.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3190465db340d756(regime);
                    bencher.iter(|| reference_3190465db340d756(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_86A7408565B13450.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_86a7408565b13450(regime);
                    bencher.iter(|| native_86a7408565b13450(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_86A7408565B13450.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_86a7408565b13450(regime);
                    bencher.iter(|| rust_86a7408565b13450(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_86A7408565B13450.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_86a7408565b13450(regime);
                    bencher.iter(|| reference_86a7408565b13450(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B1A33AD0F2C9D7E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b1a33ad0f2c9d7e6(regime);
                    bencher.iter(|| native_b1a33ad0f2c9d7e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B1A33AD0F2C9D7E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b1a33ad0f2c9d7e6(regime);
                    bencher.iter(|| rust_b1a33ad0f2c9d7e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B1A33AD0F2C9D7E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b1a33ad0f2c9d7e6(regime);
                    bencher.iter(|| reference_b1a33ad0f2c9d7e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4321EC7DEBBE6400.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4321ec7debbe6400(regime);
                    bencher.iter(|| native_4321ec7debbe6400(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4321EC7DEBBE6400.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4321ec7debbe6400(regime);
                    bencher.iter(|| rust_4321ec7debbe6400(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4321EC7DEBBE6400.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4321ec7debbe6400(regime);
                    bencher.iter(|| reference_4321ec7debbe6400(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F4226ABA52E1D0DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f4226aba52e1d0da(regime);
                    bencher.iter(|| native_f4226aba52e1d0da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F4226ABA52E1D0DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f4226aba52e1d0da(regime);
                    bencher.iter(|| rust_f4226aba52e1d0da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F4226ABA52E1D0DA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f4226aba52e1d0da(regime);
                    bencher.iter(|| reference_f4226aba52e1d0da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_15EC7F1DFDB01120.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_15ec7f1dfdb01120(regime);
                    bencher.iter(|| native_15ec7f1dfdb01120(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_15EC7F1DFDB01120.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_15ec7f1dfdb01120(regime);
                    bencher.iter(|| rust_15ec7f1dfdb01120(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_15EC7F1DFDB01120.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_15ec7f1dfdb01120(regime);
                    bencher.iter(|| reference_15ec7f1dfdb01120(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_72F3DAE15D12CD7E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_72f3dae15d12cd7e(regime);
                    bencher.iter(|| rust_72f3dae15d12cd7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_72F3DAE15D12CD7E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_72f3dae15d12cd7e(regime);
                    bencher.iter(|| reference_72f3dae15d12cd7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3A22F4ACB6A4894B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3a22f4acb6a4894b(regime);
                    bencher.iter(|| native_3a22f4acb6a4894b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3A22F4ACB6A4894B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3a22f4acb6a4894b(regime);
                    bencher.iter(|| rust_3a22f4acb6a4894b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3A22F4ACB6A4894B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3a22f4acb6a4894b(regime);
                    bencher.iter(|| reference_3a22f4acb6a4894b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7537F8D20A5F0A0A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7537f8d20a5f0a0a(regime);
                    bencher.iter(|| native_7537f8d20a5f0a0a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7537F8D20A5F0A0A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7537f8d20a5f0a0a(regime);
                    bencher.iter(|| rust_7537f8d20a5f0a0a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7537F8D20A5F0A0A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7537f8d20a5f0a0a(regime);
                    bencher.iter(|| reference_7537f8d20a5f0a0a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D016A758803748AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d016a758803748ab(regime);
                    bencher.iter(|| native_d016a758803748ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D016A758803748AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d016a758803748ab(regime);
                    bencher.iter(|| rust_d016a758803748ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D016A758803748AB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d016a758803748ab(regime);
                    bencher.iter(|| reference_d016a758803748ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A3BACE43A37B1B8F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a3bace43a37b1b8f(regime);
                    bencher.iter(|| native_a3bace43a37b1b8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A3BACE43A37B1B8F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a3bace43a37b1b8f(regime);
                    bencher.iter(|| rust_a3bace43a37b1b8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A3BACE43A37B1B8F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a3bace43a37b1b8f(regime);
                    bencher.iter(|| reference_a3bace43a37b1b8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4E4F3BFE0697DD0F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4e4f3bfe0697dd0f(regime);
                    bencher.iter(|| native_4e4f3bfe0697dd0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4E4F3BFE0697DD0F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4e4f3bfe0697dd0f(regime);
                    bencher.iter(|| rust_4e4f3bfe0697dd0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4E4F3BFE0697DD0F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4e4f3bfe0697dd0f(regime);
                    bencher.iter(|| reference_4e4f3bfe0697dd0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_00729E193980FC13.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_00729e193980fc13(regime);
                    bencher.iter(|| native_00729e193980fc13(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_00729E193980FC13.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_00729e193980fc13(regime);
                    bencher.iter(|| rust_00729e193980fc13(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_00729E193980FC13.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_00729e193980fc13(regime);
                    bencher.iter(|| reference_00729e193980fc13(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_74593F66406800A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_74593f66406800a4(regime);
                    bencher.iter(|| native_74593f66406800a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_74593F66406800A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_74593f66406800a4(regime);
                    bencher.iter(|| rust_74593f66406800a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_74593F66406800A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_74593f66406800a4(regime);
                    bencher.iter(|| reference_74593f66406800a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ACC81061562360F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_acc81061562360f7(regime);
                    bencher.iter(|| native_acc81061562360f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ACC81061562360F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_acc81061562360f7(regime);
                    bencher.iter(|| rust_acc81061562360f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ACC81061562360F7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_acc81061562360f7(regime);
                    bencher.iter(|| reference_acc81061562360f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4B1EDA076F973F30.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4b1eda076f973f30(regime);
                    bencher.iter(|| rust_4b1eda076f973f30(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4B1EDA076F973F30.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4b1eda076f973f30(regime);
                    bencher.iter(|| reference_4b1eda076f973f30(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_89AA328D63D77D02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_89aa328d63d77d02(regime);
                    bencher.iter(|| native_89aa328d63d77d02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_89AA328D63D77D02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_89aa328d63d77d02(regime);
                    bencher.iter(|| rust_89aa328d63d77d02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_89AA328D63D77D02.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_89aa328d63d77d02(regime);
                    bencher.iter(|| reference_89aa328d63d77d02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C778C9052D9855F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c778c9052d9855f3(regime);
                    bencher.iter(|| native_c778c9052d9855f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C778C9052D9855F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c778c9052d9855f3(regime);
                    bencher.iter(|| rust_c778c9052d9855f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C778C9052D9855F3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c778c9052d9855f3(regime);
                    bencher.iter(|| reference_c778c9052d9855f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A24943A2E15E7513.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a24943a2e15e7513(regime);
                    bencher.iter(|| native_a24943a2e15e7513(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A24943A2E15E7513.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a24943a2e15e7513(regime);
                    bencher.iter(|| rust_a24943a2e15e7513(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A24943A2E15E7513.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a24943a2e15e7513(regime);
                    bencher.iter(|| reference_a24943a2e15e7513(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_429313D788FF16DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_429313d788ff16de(regime);
                    bencher.iter(|| native_429313d788ff16de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_429313D788FF16DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_429313d788ff16de(regime);
                    bencher.iter(|| rust_429313d788ff16de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_429313D788FF16DE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_429313d788ff16de(regime);
                    bencher.iter(|| reference_429313d788ff16de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6E996B3D26E9A0FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6e996b3d26e9a0fc(regime);
                    bencher.iter(|| native_6e996b3d26e9a0fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6E996B3D26E9A0FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6e996b3d26e9a0fc(regime);
                    bencher.iter(|| rust_6e996b3d26e9a0fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6E996B3D26E9A0FC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6e996b3d26e9a0fc(regime);
                    bencher.iter(|| reference_6e996b3d26e9a0fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_228508DB0A5B32D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_228508db0a5b32d9(regime);
                    bencher.iter(|| native_228508db0a5b32d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_228508DB0A5B32D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_228508db0a5b32d9(regime);
                    bencher.iter(|| rust_228508db0a5b32d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_228508DB0A5B32D9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_228508db0a5b32d9(regime);
                    bencher.iter(|| reference_228508db0a5b32d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5E8239C1AB88293C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5e8239c1ab88293c(regime);
                    bencher.iter(|| native_5e8239c1ab88293c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5E8239C1AB88293C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5e8239c1ab88293c(regime);
                    bencher.iter(|| rust_5e8239c1ab88293c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5E8239C1AB88293C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5e8239c1ab88293c(regime);
                    bencher.iter(|| reference_5e8239c1ab88293c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_79EA3EE60FC9F487.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_79ea3ee60fc9f487(regime);
                    bencher.iter(|| native_79ea3ee60fc9f487(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_79EA3EE60FC9F487.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_79ea3ee60fc9f487(regime);
                    bencher.iter(|| rust_79ea3ee60fc9f487(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_79EA3EE60FC9F487.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_79ea3ee60fc9f487(regime);
                    bencher.iter(|| reference_79ea3ee60fc9f487(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1B0D9DCDDB5FBB7D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1b0d9dcddb5fbb7d(regime);
                    bencher.iter(|| native_1b0d9dcddb5fbb7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B0D9DCDDB5FBB7D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b0d9dcddb5fbb7d(regime);
                    bencher.iter(|| rust_1b0d9dcddb5fbb7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B0D9DCDDB5FBB7D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b0d9dcddb5fbb7d(regime);
                    bencher.iter(|| reference_1b0d9dcddb5fbb7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4D7371D61430E4FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4d7371d61430e4fc(regime);
                    bencher.iter(|| native_4d7371d61430e4fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4D7371D61430E4FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4d7371d61430e4fc(regime);
                    bencher.iter(|| rust_4d7371d61430e4fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4D7371D61430E4FC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4d7371d61430e4fc(regime);
                    bencher.iter(|| reference_4d7371d61430e4fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C7BEE16EB2A786AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c7bee16eb2a786af(regime);
                    bencher.iter(|| native_c7bee16eb2a786af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C7BEE16EB2A786AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c7bee16eb2a786af(regime);
                    bencher.iter(|| rust_c7bee16eb2a786af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C7BEE16EB2A786AF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c7bee16eb2a786af(regime);
                    bencher.iter(|| reference_c7bee16eb2a786af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E7856BF3BAF8ADCB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e7856bf3baf8adcb(regime);
                    bencher.iter(|| native_e7856bf3baf8adcb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E7856BF3BAF8ADCB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e7856bf3baf8adcb(regime);
                    bencher.iter(|| rust_e7856bf3baf8adcb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E7856BF3BAF8ADCB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e7856bf3baf8adcb(regime);
                    bencher.iter(|| reference_e7856bf3baf8adcb(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_E1FACFAAF8A7B382 , RUST_E1FACFAAF8A7B382 , REFERENCE_E1FACFAAF8A7B382 , NATIVE_0AFE2DAB41F20FA7 , RUST_0AFE2DAB41F20FA7 , REFERENCE_0AFE2DAB41F20FA7 , NATIVE_9C47A301EFB72BBB , RUST_9C47A301EFB72BBB , REFERENCE_9C47A301EFB72BBB , NATIVE_4CD1DD4A9B21D4BE , RUST_4CD1DD4A9B21D4BE , REFERENCE_4CD1DD4A9B21D4BE , NATIVE_3190465DB340D756 , RUST_3190465DB340D756 , REFERENCE_3190465DB340D756 , NATIVE_86A7408565B13450 , RUST_86A7408565B13450 , REFERENCE_86A7408565B13450 , NATIVE_B1A33AD0F2C9D7E6 , RUST_B1A33AD0F2C9D7E6 , REFERENCE_B1A33AD0F2C9D7E6 , NATIVE_4321EC7DEBBE6400 , RUST_4321EC7DEBBE6400 , REFERENCE_4321EC7DEBBE6400 , NATIVE_F4226ABA52E1D0DA , RUST_F4226ABA52E1D0DA , REFERENCE_F4226ABA52E1D0DA , NATIVE_15EC7F1DFDB01120 , RUST_15EC7F1DFDB01120 , REFERENCE_15EC7F1DFDB01120 , RUST_72F3DAE15D12CD7E , REFERENCE_72F3DAE15D12CD7E , NATIVE_3A22F4ACB6A4894B , RUST_3A22F4ACB6A4894B , REFERENCE_3A22F4ACB6A4894B , NATIVE_7537F8D20A5F0A0A , RUST_7537F8D20A5F0A0A , REFERENCE_7537F8D20A5F0A0A , NATIVE_D016A758803748AB , RUST_D016A758803748AB , REFERENCE_D016A758803748AB , NATIVE_A3BACE43A37B1B8F , RUST_A3BACE43A37B1B8F , REFERENCE_A3BACE43A37B1B8F , NATIVE_4E4F3BFE0697DD0F , RUST_4E4F3BFE0697DD0F , REFERENCE_4E4F3BFE0697DD0F , NATIVE_00729E193980FC13 , RUST_00729E193980FC13 , REFERENCE_00729E193980FC13 , NATIVE_74593F66406800A4 , RUST_74593F66406800A4 , REFERENCE_74593F66406800A4 , NATIVE_ACC81061562360F7 , RUST_ACC81061562360F7 , REFERENCE_ACC81061562360F7 , RUST_4B1EDA076F973F30 , REFERENCE_4B1EDA076F973F30 , NATIVE_89AA328D63D77D02 , RUST_89AA328D63D77D02 , REFERENCE_89AA328D63D77D02 , NATIVE_C778C9052D9855F3 , RUST_C778C9052D9855F3 , REFERENCE_C778C9052D9855F3 , NATIVE_A24943A2E15E7513 , RUST_A24943A2E15E7513 , REFERENCE_A24943A2E15E7513 , NATIVE_429313D788FF16DE , RUST_429313D788FF16DE , REFERENCE_429313D788FF16DE , NATIVE_6E996B3D26E9A0FC , RUST_6E996B3D26E9A0FC , REFERENCE_6E996B3D26E9A0FC , NATIVE_228508DB0A5B32D9 , RUST_228508DB0A5B32D9 , REFERENCE_228508DB0A5B32D9 , NATIVE_5E8239C1AB88293C , RUST_5E8239C1AB88293C , REFERENCE_5E8239C1AB88293C , NATIVE_79EA3EE60FC9F487 , RUST_79EA3EE60FC9F487 , REFERENCE_79EA3EE60FC9F487 , NATIVE_1B0D9DCDDB5FBB7D , RUST_1B0D9DCDDB5FBB7D , REFERENCE_1B0D9DCDDB5FBB7D , NATIVE_4D7371D61430E4FC , RUST_4D7371D61430E4FC , REFERENCE_4D7371D61430E4FC , NATIVE_C7BEE16EB2A786AF , RUST_C7BEE16EB2A786AF , REFERENCE_C7BEE16EB2A786AF , NATIVE_E7856BF3BAF8ADCB , RUST_E7856BF3BAF8ADCB , REFERENCE_E7856BF3BAF8ADCB] , } , } ,);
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
