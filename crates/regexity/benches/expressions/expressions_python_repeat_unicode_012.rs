//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_repeat_unicode_012";
regexity::regex!(
    Native0,
    "Tool `gmail` returned:.*Quarterly update",
    dialect = Python
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "Tool `gmail` returned:.*Quarterly update",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "customize:\\s*install skills viewer widget",
    dialect = Python
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "customize:\\s*install skills viewer widget",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "customize:\\s*move tab bar to left",
    dialect = Python
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "customize:\\s*move tab bar to left", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "#\\s*coding[:=]\\s*([-\\w.]+)", dialect = Python);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "#\\s*coding[:=]\\s*([-\\w.]+)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "-\\s*\\[x\\].*?If AI tools were used",
    dialect = Python
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "-\\s*\\[x\\].*?If AI tools were used",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "-\\s*\\[x\\].*?No AI tools were used",
    dialect = Python
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "-\\s*\\[x\\].*?No AI tools were used",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "-----BEGIN[^-]*-----.*?-----END[^-]*-----",
    dialect = Python
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "-----BEGIN[^-]*-----.*?-----END[^-]*-----",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(?:DISTRIB_ID\\s*=)\\s*(.*)", dialect = Python);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(?:DISTRIB_ID\\s*=)\\s*(.*)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "(?:DISTRIB_RELEASE\\s*=)\\s*(.*)",
    dialect = Python
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(?:DISTRIB_RELEASE\\s*=)\\s*(.*)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "(?:DISTRIB_CODENAME\\s*=)\\s*(.*)",
    dialect = Python
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "(?:DISTRIB_CODENAME\\s*=)\\s*(.*)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "p\\s*cnf\\s*(\\d*)\\s*(\\d*)", dialect = Python);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "p\\s*cnf\\s*(\\d*)\\s*(\\d*)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "dofile\\s*\\(\\s*['\"]([^'\"]+)['\"]\\s*\\)",
    dialect = Python
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "dofile\\s*\\(\\s*['\"]([^'\"]+)['\"]\\s*\\)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "require\\s*\\(\\s*['\"]([^'\"]+)['\"]\\s*\\)",
    dialect = Python
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "require\\s*\\(\\s*['\"]([^'\"]+)['\"]\\s*\\)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "href\\s*=\\s*['\"]?([^'\"> ]+)", dialect = Python);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "href\\s*=\\s*['\"]?([^'\"> ]+)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "data-url\\s*=\\s*\"(https?://(?:www\\.)?atscaleconference\\.com/videos/[^\"]+)\"",
    dialect = Python
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "data-url\\s*=\\s*\"(https?://(?:www\\.)?atscaleconference\\.com/videos/[^\"]+)\"",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "//\\s*parsed by web/gen/web_columns\\s*\\n([\\s\\w,]+)",
    dialect = Python
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "//\\s*parsed by web/gen/web_columns\\s*\\n([\\s\\w,]+)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "\\[!INCLUDE\\s*\\[[^\\]]*\\]\\(includes/([^)]+)\\)\\]",
    dialect = Python
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "\\[!INCLUDE\\s*\\[[^\\]]*\\]\\(includes/([^)]+)\\)\\]",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "PRAGMA\\s*key\\s*=", dialect = Python);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "PRAGMA\\s*key\\s*=", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\[PLAN MODE\\].*create.*plan", dialect = Python);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\[PLAN MODE\\].*create.*plan", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "-\\*-\\s*fix\\s*-\\*-", dialect = Python);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "-\\*-\\s*fix\\s*-\\*-", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "-\\*-\\s*fortran\\s*-\\*-", dialect = Python);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "-\\*-\\s*fortran\\s*-\\*-", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "-\\*-\\s*f90\\s*-\\*-", dialect = Python);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "-\\*-\\s*f90\\s*-\\*-", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "]\\s*]\\s*>", dialect = Python);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "]\\s*]\\s*>", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "class=\"[^\"]*-label\"[^>]*>\\s*([^<>]{1,40}?)\\s*</span>\\s*<span[^>]*class=\"[^\"]*-value\"[^>]*>\\s*([^<>]{1,50}?)\\s*<",
    dialect = Python
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "class=\"[^\"]*-label\"[^>]*>\\s*([^<>]{1,40}?)\\s*</span>\\s*<span[^>]*class=\"[^\"]*-value\"[^>]*>\\s*([^<>]{1,50}?)\\s*<",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "\\[!INCLUDE\\[applies-to[^\\]]*\\]\\([^)]*\\)\\]\\s*\\n?",
    dialect = Python
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "\\[!INCLUDE\\[applies-to[^\\]]*\\]\\([^)]*\\)\\]\\s*\\n?",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "if:\\s*\\$\\{\\{\\s*startsWith\\(github\\.ref, 'refs/tags/'\\)\\s*\\|\\|",
    dialect = Python
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "if:\\s*\\$\\{\\{\\s*startsWith\\(github\\.ref, 'refs/tags/'\\)\\s*\\|\\|",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "\\{[^}]*docs_src/[^}]*_py39[^}]*\\.py[^}]*\\}",
    dialect = Python
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "\\{[^}]*docs_src/[^}]*_py39[^}]*\\.py[^}]*\\}",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "Cannot .* on (?:a )?closed connection",
    dialect = Python
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "Cannot .* on (?:a )?closed connection",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "(?s)<div class=\"video-embed[^\"]*\"..*?rel:bf_bucket_data=\\'([^\\']+)\\'",
    dialect = Python
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "(?s)<div class=\"video-embed[^\"]*\"..*?rel:bf_bucket_data=\\'([^\\']+)\\'",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "# *define +(?P<macro>\\w+)", dialect = Python);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "# *define +(?P<macro>\\w+)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "CODENAME *= *([^\n]+)", dialect = Python);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "CODENAME *= *([^\n]+)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "\n  =\\?                   # literal =?\n  (?P<charset>[^?]*?)   # non-greedy up to the next ? is the charset\n  \\?                    # literal ?\n  (?P<encoding>[qQbB])  # either a \"q\" or a \"b\", case insensitive\n  \\?                    # literal ?\n  (?P<encoded>.*?)      # non-greedy up to the next ?= is the encoded string\n  \\?=                   # literal ?=\n  ",
    dialect = Python
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "\n  =\\?                   # literal =?\n  (?P<charset>[^?]*?)   # non-greedy up to the next ? is the charset\n  \\?                    # literal ?\n  (?P<encoding>[qQbB])  # either a \"q\" or a \"b\", case insensitive\n  \\?                    # literal ?\n  (?P<encoded>.*?)      # non-greedy up to the next ?= is the encoded string\n  \\?=                   # literal ?=\n  ",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 15207usize,
        id: "d5248b00ac9b1e72",
        pattern: "Tool `gmail` returned:.*Quarterly update",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L66",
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
        index: 15263usize,
        id: "e2a8d8b9875a8ada",
        pattern: "customize:\\s*install skills viewer widget",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L924",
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
        index: 15262usize,
        id: "ec20c55249176846",
        pattern: "customize:\\s*move tab bar to left",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L891",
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
        index: 331usize,
        id: "09c54bebd466e575",
        pattern: "#\\s*coding[:=]\\s*([-\\w.]+)",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/core/macro.py#L13",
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
        index: 3384usize,
        id: "22a1ff0fd0fbd436",
        pattern: "-\\s*\\[x\\].*?If AI tools were used",
        engine: "Python re",
        url: "https://github.com/django/django/blob/0b40210e4808937a7c0922e8b7502bff4752faa3/scripts/pr_quality/check_pr.py#L370",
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
        index: 3385usize,
        id: "50a780ca417c74be",
        pattern: "-\\s*\\[x\\].*?No AI tools were used",
        engine: "Python re",
        url: "https://github.com/django/django/blob/0b40210e4808937a7c0922e8b7502bff4752faa3/scripts/pr_quality/check_pr.py#L367",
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
        index: 15108usize,
        id: "bd0dd0a9f612204e",
        pattern: "-----BEGIN[^-]*-----.*?-----END[^-]*-----",
        engine: "Python re",
        url: "https://github.com/Haripratiik/prediction-market-trading-engine/blob/1f948c7b03f9d30dadbbe8dd27be1a6c8ea7bb21/monitor/alerts.py#L49",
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
        index: 905usize,
        id: "2bd6552abc986922",
        pattern: "(?:DISTRIB_ID\\s*=)\\s*(.*)",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/compat.py#L483",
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
        index: 906usize,
        id: "30d426377449f052",
        pattern: "(?:DISTRIB_RELEASE\\s*=)\\s*(.*)",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/compat.py#L484",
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
        index: 904usize,
        id: "9c72e478201ce3d5",
        pattern: "(?:DISTRIB_CODENAME\\s*=)\\s*(.*)",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/compat.py#L485",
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
        index: 13621usize,
        id: "72da861ed3ef1435",
        pattern: "p\\s*cnf\\s*(\\d*)\\s*(\\d*)",
        engine: "Python re",
        url: "https://github.com/sympy/sympy/blob/5746517ff8774ae6a1de9c4addd23be77161c7f8/sympy/logic/utilities/dimacs.py#L35",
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
        index: 14992usize,
        id: "063f3e5d96b1b033",
        pattern: "dofile\\s*\\(\\s*['\"]([^'\"]+)['\"]\\s*\\)",
        engine: "Python re",
        url: "https://github.com/BlueManCZ/hyprmod/blob/ffd47d804d8996cf3852dbb7ca1c949c424a57fb/hyprmod/core/setup.py#L24",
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
        index: 14993usize,
        id: "db38f0dfaa9adb3d",
        pattern: "require\\s*\\(\\s*['\"]([^'\"]+)['\"]\\s*\\)",
        engine: "Python re",
        url: "https://github.com/BlueManCZ/hyprmod/blob/ffd47d804d8996cf3852dbb7ca1c949c424a57fb/hyprmod/core/setup.py#L25",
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
        index: 15537usize,
        id: "d49166f23369e246",
        pattern: "href\\s*=\\s*['\"]?([^'\"> ]+)",
        engine: "Python re",
        url: "https://github.com/qaisamro/Project2TempMon/blob/b73948b7c6353477bc530dcb938709fa0716e125/.local/share/virtualenv/wheel/3.10/image/1/CopyPipInstall/setuptools-59.6.0-py3-none-any/setuptools/package_index.py#L34",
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
        index: 13182usize,
        id: "b4c96a02b34070ce",
        pattern: "data-url\\s*=\\s*\"(https?://(?:www\\.)?atscaleconference\\.com/videos/[^\"]+)\"",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/atscaleconf.py#L32",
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
        index: 3589usize,
        id: "2dfca4e328ca2045",
        pattern: "//\\s*parsed by web/gen/web_columns\\s*\\n([\\s\\w,]+)",
        engine: "Python re",
        url: "https://github.com/mitmproxy/mitmproxy/blob/2ac5b089d953585c66026a53f678270e094e48e5/web/gen/web_columns.py#L20",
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
        index: 15353usize,
        id: "a3e15c31e5c3b1f8",
        pattern: "\\[!INCLUDE\\s*\\[[^\\]]*\\]\\(includes/([^)]+)\\)\\]",
        engine: "Python re",
        url: "https://github.com/CSalcedoDataBI/dax-for-agents/blob/1df40774fb1814232af16338d54612ade4b09c59/skills/dax-reference/scripts/sync_query_docs.py#L644",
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
        index: 15366usize,
        id: "0462d63ed0211b09",
        pattern: "PRAGMA\\s*key\\s*=",
        engine: "Python re",
        url: "https://github.com/gomesrocha/MobiSec/blob/b133221b6450ecd421f1d65588a07441278a0cda/androbugs/androbugs.py#L1148",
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
        index: 15259usize,
        id: "1e10d5a09d6c7cbe",
        pattern: "\\[PLAN MODE\\].*create.*plan",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L825",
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
        index: 3377usize,
        id: "3841a244df1b90e2",
        pattern: "-\\*-\\s*fix\\s*-\\*-",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L293",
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
        index: 3378usize,
        id: "540722ab3b8c586d",
        pattern: "-\\*-\\s*fortran\\s*-\\*-",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L291",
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
        index: 3376usize,
        id: "77757a7ad4f24bea",
        pattern: "-\\*-\\s*f90\\s*-\\*-",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L292",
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
        index: 8564usize,
        id: "88c5dd7b305e2ca1",
        pattern: "]\\s*]\\s*>",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/_markupbase.py#L13",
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
        index: 15478usize,
        id: "31b79a1dbfbe9fdd",
        pattern: "class=\"[^\"]*-label\"[^>]*>\\s*([^<>]{1,40}?)\\s*</span>\\s*<span[^>]*class=\"[^\"]*-value\"[^>]*>\\s*([^<>]{1,50}?)\\s*<",
        engine: "Python re",
        url: "https://github.com/SpatariuRares/agente_immobiliare/blob/24694c4113619ebb00c51cba1ec6ecc81284ce4a/plugins/valuta-immobile/core/listing_parser.py#L49",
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
        index: 15347usize,
        id: "037662b420cc8b4f",
        pattern: "\\[!INCLUDE\\[applies-to[^\\]]*\\]\\([^)]*\\)\\]\\s*\\n?",
        engine: "Python re",
        url: "https://github.com/CSalcedoDataBI/dax-for-agents/blob/1df40774fb1814232af16338d54612ade4b09c59/skills/dax-reference/scripts/sync_query_docs.py#L432",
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
        index: 15084usize,
        id: "0c01597943613274",
        pattern: "if:\\s*\\$\\{\\{\\s*startsWith\\(github\\.ref, 'refs/tags/'\\)\\s*\\|\\|",
        engine: "Python re",
        url: "https://github.com/Tanz0rz/haxe-fmod/blob/796105d0ee64c959acf5a0076e33a090b3539c07/ci/workflow-invariants.py#L65",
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
        index: 8492usize,
        id: "31becb94aa97d433",
        pattern: "\\{[^}]*docs_src/[^}]*_py39[^}]*\\.py[^}]*\\}",
        engine: "Python re",
        url: "https://github.com/fastapi/fastapi/blob/9a8a13f50f710c2f31845182a277a0b6dba8e146/scripts/docs.py#L710",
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
        index: 4757usize,
        id: "182e3246b1297e89",
        pattern: "Cannot .* on (?:a )?closed connection",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/dialects/mssql/mssqlpython.py#L199",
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
        index: 1722usize,
        id: "565ec5ebd9cf57ad",
        pattern: "(?s)<div class=\"video-embed[^\"]*\"..*?rel:bf_bucket_data=\\'([^\\']+)\\'",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/buzzfeed.py#L72",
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
        index: 15266usize,
        id: "fa2a7976e833a368",
        pattern: "# *define +(?P<macro>\\w+)",
        engine: "Python re",
        url: "https://github.com/ruuvi/ruuvi.gateway_esp.c/blob/3530e6e650a07c6bec5a7a6a9974fcd279f5cd96/components/mbedtls/mbedtls/tests/scripts/check_names.py#L389",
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
        index: 4740usize,
        id: "a827e1d1f6e09e92",
        pattern: "CODENAME *= *([^\n]+)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/facts/system/distribution.py#L300",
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
        index: 66usize,
        id: "9f6620f3914d28c4",
        pattern: "\n  =\\?                   # literal =?\n  (?P<charset>[^?]*?)   # non-greedy up to the next ? is the charset\n  \\?                    # literal ?\n  (?P<encoding>[qQbB])  # either a \"q\" or a \"b\", case insensitive\n  \\?                    # literal ?\n  (?P<encoded>.*?)      # non-greedy up to the next ?= is the encoded string\n  \\?=                   # literal ?=\n  ",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/email/header.py#L35",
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
    fn setup_rust_d5248b00ac9b1e72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D5248B00AC9B1E72,
        GROUP_NAME,
        "count_rust_tool_gmail_returned_quarterl_d5248b00ac9b1e72"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d5248b00ac9b1e72)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d5248b00ac9b1e72)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d5248b00ac9b1e72)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d5248b00ac9b1e72)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d5248b00ac9b1e72)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d5248b00ac9b1e72)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d5248b00ac9b1e72)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d5248b00ac9b1e72)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d5248b00ac9b1e72)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d5248b00ac9b1e72)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d5248b00ac9b1e72)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d5248b00ac9b1e72)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d5248b00ac9b1e72)]
    fn rust_d5248b00ac9b1e72(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d5248b00ac9b1e72"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d5248b00ac9b1e72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D5248B00AC9B1E72,
        GROUP_NAME,
        "count_rust_tool_gmail_returned_quarterl_d5248b00ac9b1e72"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d5248b00ac9b1e72)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d5248b00ac9b1e72)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d5248b00ac9b1e72)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d5248b00ac9b1e72)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d5248b00ac9b1e72)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d5248b00ac9b1e72)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d5248b00ac9b1e72)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d5248b00ac9b1e72)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d5248b00ac9b1e72)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d5248b00ac9b1e72)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d5248b00ac9b1e72)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d5248b00ac9b1e72)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d5248b00ac9b1e72)]
    fn reference_d5248b00ac9b1e72(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d5248b00ac9b1e72"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e2a8d8b9875a8ada(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E2A8D8B9875A8ADA,
        GROUP_NAME,
        "count_python_customize_s_install_skills_e2a8d8b9875a8ada"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e2a8d8b9875a8ada)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e2a8d8b9875a8ada)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e2a8d8b9875a8ada)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e2a8d8b9875a8ada)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e2a8d8b9875a8ada)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e2a8d8b9875a8ada)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e2a8d8b9875a8ada)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e2a8d8b9875a8ada)]
    #[bench::space_run(args = (8usize), setup = setup_native_e2a8d8b9875a8ada)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e2a8d8b9875a8ada)]
    #[bench::alternating(args = (10usize), setup = setup_native_e2a8d8b9875a8ada)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e2a8d8b9875a8ada)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e2a8d8b9875a8ada)]
    fn native_e2a8d8b9875a8ada(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e2a8d8b9875a8ada"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e2a8d8b9875a8ada(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E2A8D8B9875A8ADA,
        GROUP_NAME,
        "count_rust_customize_s_install_skills_e2a8d8b9875a8ada"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e2a8d8b9875a8ada)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e2a8d8b9875a8ada)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e2a8d8b9875a8ada)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e2a8d8b9875a8ada)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e2a8d8b9875a8ada)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e2a8d8b9875a8ada)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e2a8d8b9875a8ada)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e2a8d8b9875a8ada)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e2a8d8b9875a8ada)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e2a8d8b9875a8ada)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e2a8d8b9875a8ada)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e2a8d8b9875a8ada)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e2a8d8b9875a8ada)]
    fn rust_e2a8d8b9875a8ada(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e2a8d8b9875a8ada"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e2a8d8b9875a8ada(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E2A8D8B9875A8ADA,
        GROUP_NAME,
        "count_rust_customize_s_install_skills_e2a8d8b9875a8ada"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e2a8d8b9875a8ada)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e2a8d8b9875a8ada)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e2a8d8b9875a8ada)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e2a8d8b9875a8ada)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e2a8d8b9875a8ada)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e2a8d8b9875a8ada)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e2a8d8b9875a8ada)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e2a8d8b9875a8ada)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e2a8d8b9875a8ada)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e2a8d8b9875a8ada)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e2a8d8b9875a8ada)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e2a8d8b9875a8ada)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e2a8d8b9875a8ada)]
    fn reference_e2a8d8b9875a8ada(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e2a8d8b9875a8ada"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ec20c55249176846(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EC20C55249176846,
        GROUP_NAME,
        "count_python_customize_s_move_tab_ec20c55249176846"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ec20c55249176846)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ec20c55249176846)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ec20c55249176846)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ec20c55249176846)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ec20c55249176846)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ec20c55249176846)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ec20c55249176846)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ec20c55249176846)]
    #[bench::space_run(args = (8usize), setup = setup_native_ec20c55249176846)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ec20c55249176846)]
    #[bench::alternating(args = (10usize), setup = setup_native_ec20c55249176846)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ec20c55249176846)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ec20c55249176846)]
    fn native_ec20c55249176846(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ec20c55249176846"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec20c55249176846(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EC20C55249176846,
        GROUP_NAME,
        "count_rust_customize_s_move_tab_ec20c55249176846"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ec20c55249176846)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec20c55249176846)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec20c55249176846)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec20c55249176846)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec20c55249176846)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec20c55249176846)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec20c55249176846)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec20c55249176846)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec20c55249176846)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec20c55249176846)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec20c55249176846)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec20c55249176846)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec20c55249176846)]
    fn rust_ec20c55249176846(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec20c55249176846"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec20c55249176846(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC20C55249176846,
        GROUP_NAME,
        "count_rust_customize_s_move_tab_ec20c55249176846"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec20c55249176846)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec20c55249176846)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec20c55249176846)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec20c55249176846)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec20c55249176846)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec20c55249176846)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec20c55249176846)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec20c55249176846)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec20c55249176846)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec20c55249176846)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec20c55249176846)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec20c55249176846)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec20c55249176846)]
    fn reference_ec20c55249176846(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec20c55249176846"
        );
        std::hint::black_box(result)
    }
    fn setup_native_09c54bebd466e575(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_09C54BEBD466E575,
        GROUP_NAME,
        "count_python_s_coding_s_w_09c54bebd466e575"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_09c54bebd466e575)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_09c54bebd466e575)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_09c54bebd466e575)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_09c54bebd466e575)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_09c54bebd466e575)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_09c54bebd466e575)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_09c54bebd466e575)]
    #[bench::zero_run(args = (7usize), setup = setup_native_09c54bebd466e575)]
    #[bench::space_run(args = (8usize), setup = setup_native_09c54bebd466e575)]
    #[bench::newline_run(args = (9usize), setup = setup_native_09c54bebd466e575)]
    #[bench::alternating(args = (10usize), setup = setup_native_09c54bebd466e575)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_09c54bebd466e575)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_09c54bebd466e575)]
    fn native_09c54bebd466e575(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_09c54bebd466e575"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09c54bebd466e575(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_09C54BEBD466E575,
        GROUP_NAME,
        "count_rust_s_coding_s_w_09c54bebd466e575"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_09c54bebd466e575)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09c54bebd466e575)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09c54bebd466e575)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09c54bebd466e575)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09c54bebd466e575)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09c54bebd466e575)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09c54bebd466e575)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09c54bebd466e575)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09c54bebd466e575)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09c54bebd466e575)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09c54bebd466e575)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09c54bebd466e575)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09c54bebd466e575)]
    fn rust_09c54bebd466e575(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09c54bebd466e575"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09c54bebd466e575(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09C54BEBD466E575,
        GROUP_NAME,
        "count_rust_s_coding_s_w_09c54bebd466e575"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09c54bebd466e575)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09c54bebd466e575)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09c54bebd466e575)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09c54bebd466e575)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09c54bebd466e575)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09c54bebd466e575)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09c54bebd466e575)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09c54bebd466e575)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09c54bebd466e575)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09c54bebd466e575)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09c54bebd466e575)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09c54bebd466e575)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09c54bebd466e575)]
    fn reference_09c54bebd466e575(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09c54bebd466e575"
        );
        std::hint::black_box(result)
    }
    fn setup_native_22a1ff0fd0fbd436(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_22A1FF0FD0FBD436,
        GROUP_NAME,
        "count_python_s_x_if_ai_22a1ff0fd0fbd436"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_22a1ff0fd0fbd436)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_22a1ff0fd0fbd436)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_22a1ff0fd0fbd436)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_22a1ff0fd0fbd436)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_22a1ff0fd0fbd436)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_22a1ff0fd0fbd436)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_22a1ff0fd0fbd436)]
    #[bench::zero_run(args = (7usize), setup = setup_native_22a1ff0fd0fbd436)]
    #[bench::space_run(args = (8usize), setup = setup_native_22a1ff0fd0fbd436)]
    #[bench::newline_run(args = (9usize), setup = setup_native_22a1ff0fd0fbd436)]
    #[bench::alternating(args = (10usize), setup = setup_native_22a1ff0fd0fbd436)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_22a1ff0fd0fbd436)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_22a1ff0fd0fbd436)]
    fn native_22a1ff0fd0fbd436(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_22a1ff0fd0fbd436"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_22a1ff0fd0fbd436(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_22A1FF0FD0FBD436,
        GROUP_NAME,
        "count_rust_s_x_if_ai_22a1ff0fd0fbd436"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_22a1ff0fd0fbd436)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_22a1ff0fd0fbd436)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_22a1ff0fd0fbd436)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_22a1ff0fd0fbd436)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_22a1ff0fd0fbd436)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_22a1ff0fd0fbd436)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_22a1ff0fd0fbd436)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_22a1ff0fd0fbd436)]
    #[bench::space_run(args = (8usize), setup = setup_rust_22a1ff0fd0fbd436)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_22a1ff0fd0fbd436)]
    #[bench::alternating(args = (10usize), setup = setup_rust_22a1ff0fd0fbd436)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_22a1ff0fd0fbd436)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_22a1ff0fd0fbd436)]
    fn rust_22a1ff0fd0fbd436(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_22a1ff0fd0fbd436"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_22a1ff0fd0fbd436(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_22A1FF0FD0FBD436,
        GROUP_NAME,
        "count_rust_s_x_if_ai_22a1ff0fd0fbd436"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_22a1ff0fd0fbd436)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_22a1ff0fd0fbd436)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_22a1ff0fd0fbd436)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_22a1ff0fd0fbd436)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_22a1ff0fd0fbd436)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_22a1ff0fd0fbd436)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_22a1ff0fd0fbd436)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_22a1ff0fd0fbd436)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_22a1ff0fd0fbd436)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_22a1ff0fd0fbd436)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_22a1ff0fd0fbd436)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_22a1ff0fd0fbd436)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_22a1ff0fd0fbd436)]
    fn reference_22a1ff0fd0fbd436(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_22a1ff0fd0fbd436"
        );
        std::hint::black_box(result)
    }
    fn setup_native_50a780ca417c74be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_50A780CA417C74BE,
        GROUP_NAME,
        "count_python_s_x_no_ai_50a780ca417c74be"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_50a780ca417c74be)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_50a780ca417c74be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_50a780ca417c74be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_50a780ca417c74be)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_50a780ca417c74be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_50a780ca417c74be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_50a780ca417c74be)]
    #[bench::zero_run(args = (7usize), setup = setup_native_50a780ca417c74be)]
    #[bench::space_run(args = (8usize), setup = setup_native_50a780ca417c74be)]
    #[bench::newline_run(args = (9usize), setup = setup_native_50a780ca417c74be)]
    #[bench::alternating(args = (10usize), setup = setup_native_50a780ca417c74be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_50a780ca417c74be)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_50a780ca417c74be)]
    fn native_50a780ca417c74be(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_50a780ca417c74be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_50a780ca417c74be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_50A780CA417C74BE,
        GROUP_NAME,
        "count_rust_s_x_no_ai_50a780ca417c74be"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_50a780ca417c74be)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_50a780ca417c74be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_50a780ca417c74be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_50a780ca417c74be)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_50a780ca417c74be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_50a780ca417c74be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_50a780ca417c74be)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_50a780ca417c74be)]
    #[bench::space_run(args = (8usize), setup = setup_rust_50a780ca417c74be)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_50a780ca417c74be)]
    #[bench::alternating(args = (10usize), setup = setup_rust_50a780ca417c74be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_50a780ca417c74be)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_50a780ca417c74be)]
    fn rust_50a780ca417c74be(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_50a780ca417c74be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_50a780ca417c74be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_50A780CA417C74BE,
        GROUP_NAME,
        "count_rust_s_x_no_ai_50a780ca417c74be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_50a780ca417c74be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_50a780ca417c74be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_50a780ca417c74be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_50a780ca417c74be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_50a780ca417c74be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_50a780ca417c74be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_50a780ca417c74be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_50a780ca417c74be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_50a780ca417c74be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_50a780ca417c74be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_50a780ca417c74be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_50a780ca417c74be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_50a780ca417c74be)]
    fn reference_50a780ca417c74be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_50a780ca417c74be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bd0dd0a9f612204e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BD0DD0A9F612204E,
        GROUP_NAME,
        "count_rust_begin_end_bd0dd0a9f612204e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bd0dd0a9f612204e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bd0dd0a9f612204e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bd0dd0a9f612204e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bd0dd0a9f612204e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bd0dd0a9f612204e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bd0dd0a9f612204e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bd0dd0a9f612204e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bd0dd0a9f612204e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bd0dd0a9f612204e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bd0dd0a9f612204e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bd0dd0a9f612204e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bd0dd0a9f612204e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bd0dd0a9f612204e)]
    fn rust_bd0dd0a9f612204e(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bd0dd0a9f612204e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd0dd0a9f612204e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD0DD0A9F612204E,
        GROUP_NAME,
        "count_rust_begin_end_bd0dd0a9f612204e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd0dd0a9f612204e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd0dd0a9f612204e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd0dd0a9f612204e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd0dd0a9f612204e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd0dd0a9f612204e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd0dd0a9f612204e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd0dd0a9f612204e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd0dd0a9f612204e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd0dd0a9f612204e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd0dd0a9f612204e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd0dd0a9f612204e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd0dd0a9f612204e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd0dd0a9f612204e)]
    fn reference_bd0dd0a9f612204e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd0dd0a9f612204e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2bd6552abc986922(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2BD6552ABC986922,
        GROUP_NAME,
        "count_python_distrib_id_s_s_2bd6552abc986922"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2bd6552abc986922)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2bd6552abc986922)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2bd6552abc986922)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2bd6552abc986922)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2bd6552abc986922)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2bd6552abc986922)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2bd6552abc986922)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2bd6552abc986922)]
    #[bench::space_run(args = (8usize), setup = setup_native_2bd6552abc986922)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2bd6552abc986922)]
    #[bench::alternating(args = (10usize), setup = setup_native_2bd6552abc986922)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2bd6552abc986922)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2bd6552abc986922)]
    fn native_2bd6552abc986922(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2bd6552abc986922"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2bd6552abc986922(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2BD6552ABC986922,
        GROUP_NAME,
        "count_rust_distrib_id_s_s_2bd6552abc986922"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2bd6552abc986922)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2bd6552abc986922)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2bd6552abc986922)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2bd6552abc986922)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2bd6552abc986922)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2bd6552abc986922)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2bd6552abc986922)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2bd6552abc986922)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2bd6552abc986922)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2bd6552abc986922)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2bd6552abc986922)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2bd6552abc986922)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2bd6552abc986922)]
    fn rust_2bd6552abc986922(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2bd6552abc986922"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2bd6552abc986922(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2BD6552ABC986922,
        GROUP_NAME,
        "count_rust_distrib_id_s_s_2bd6552abc986922"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2bd6552abc986922)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2bd6552abc986922)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2bd6552abc986922)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2bd6552abc986922)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2bd6552abc986922)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2bd6552abc986922)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2bd6552abc986922)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2bd6552abc986922)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2bd6552abc986922)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2bd6552abc986922)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2bd6552abc986922)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2bd6552abc986922)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2bd6552abc986922)]
    fn reference_2bd6552abc986922(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2bd6552abc986922"
        );
        std::hint::black_box(result)
    }
    fn setup_native_30d426377449f052(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_30D426377449F052,
        GROUP_NAME,
        "count_python_distrib_release_s_s_30d426377449f052"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_30d426377449f052)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_30d426377449f052)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_30d426377449f052)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_30d426377449f052)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_30d426377449f052)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_30d426377449f052)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_30d426377449f052)]
    #[bench::zero_run(args = (7usize), setup = setup_native_30d426377449f052)]
    #[bench::space_run(args = (8usize), setup = setup_native_30d426377449f052)]
    #[bench::newline_run(args = (9usize), setup = setup_native_30d426377449f052)]
    #[bench::alternating(args = (10usize), setup = setup_native_30d426377449f052)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_30d426377449f052)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_30d426377449f052)]
    fn native_30d426377449f052(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_30d426377449f052"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_30d426377449f052(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_30D426377449F052,
        GROUP_NAME,
        "count_rust_distrib_release_s_s_30d426377449f052"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_30d426377449f052)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_30d426377449f052)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_30d426377449f052)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_30d426377449f052)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_30d426377449f052)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_30d426377449f052)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_30d426377449f052)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_30d426377449f052)]
    #[bench::space_run(args = (8usize), setup = setup_rust_30d426377449f052)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_30d426377449f052)]
    #[bench::alternating(args = (10usize), setup = setup_rust_30d426377449f052)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_30d426377449f052)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_30d426377449f052)]
    fn rust_30d426377449f052(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_30d426377449f052"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_30d426377449f052(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_30D426377449F052,
        GROUP_NAME,
        "count_rust_distrib_release_s_s_30d426377449f052"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_30d426377449f052)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_30d426377449f052)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_30d426377449f052)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_30d426377449f052)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_30d426377449f052)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_30d426377449f052)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_30d426377449f052)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_30d426377449f052)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_30d426377449f052)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_30d426377449f052)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_30d426377449f052)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_30d426377449f052)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_30d426377449f052)]
    fn reference_30d426377449f052(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_30d426377449f052"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9c72e478201ce3d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9C72E478201CE3D5,
        GROUP_NAME,
        "count_python_distrib_codename_s_s_9c72e478201ce3d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9c72e478201ce3d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9c72e478201ce3d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9c72e478201ce3d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9c72e478201ce3d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9c72e478201ce3d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9c72e478201ce3d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9c72e478201ce3d5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9c72e478201ce3d5)]
    #[bench::space_run(args = (8usize), setup = setup_native_9c72e478201ce3d5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9c72e478201ce3d5)]
    #[bench::alternating(args = (10usize), setup = setup_native_9c72e478201ce3d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9c72e478201ce3d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9c72e478201ce3d5)]
    fn native_9c72e478201ce3d5(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9c72e478201ce3d5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9c72e478201ce3d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9C72E478201CE3D5,
        GROUP_NAME,
        "count_rust_distrib_codename_s_s_9c72e478201ce3d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9c72e478201ce3d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9c72e478201ce3d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9c72e478201ce3d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9c72e478201ce3d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9c72e478201ce3d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9c72e478201ce3d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9c72e478201ce3d5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9c72e478201ce3d5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9c72e478201ce3d5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9c72e478201ce3d5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9c72e478201ce3d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9c72e478201ce3d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9c72e478201ce3d5)]
    fn rust_9c72e478201ce3d5(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9c72e478201ce3d5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9c72e478201ce3d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9C72E478201CE3D5,
        GROUP_NAME,
        "count_rust_distrib_codename_s_s_9c72e478201ce3d5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9c72e478201ce3d5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9c72e478201ce3d5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9c72e478201ce3d5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9c72e478201ce3d5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9c72e478201ce3d5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9c72e478201ce3d5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9c72e478201ce3d5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9c72e478201ce3d5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9c72e478201ce3d5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9c72e478201ce3d5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9c72e478201ce3d5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9c72e478201ce3d5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9c72e478201ce3d5)]
    fn reference_9c72e478201ce3d5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9c72e478201ce3d5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_72da861ed3ef1435(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_72DA861ED3EF1435,
        GROUP_NAME,
        "count_python_p_s_cnf_s_72da861ed3ef1435"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_72da861ed3ef1435)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_72da861ed3ef1435)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_72da861ed3ef1435)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_72da861ed3ef1435)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_72da861ed3ef1435)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_72da861ed3ef1435)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_72da861ed3ef1435)]
    #[bench::zero_run(args = (7usize), setup = setup_native_72da861ed3ef1435)]
    #[bench::space_run(args = (8usize), setup = setup_native_72da861ed3ef1435)]
    #[bench::newline_run(args = (9usize), setup = setup_native_72da861ed3ef1435)]
    #[bench::alternating(args = (10usize), setup = setup_native_72da861ed3ef1435)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_72da861ed3ef1435)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_72da861ed3ef1435)]
    fn native_72da861ed3ef1435(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_72da861ed3ef1435"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_72da861ed3ef1435(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_72DA861ED3EF1435,
        GROUP_NAME,
        "count_rust_p_s_cnf_s_72da861ed3ef1435"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_72da861ed3ef1435)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_72da861ed3ef1435)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_72da861ed3ef1435)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_72da861ed3ef1435)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_72da861ed3ef1435)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_72da861ed3ef1435)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_72da861ed3ef1435)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_72da861ed3ef1435)]
    #[bench::space_run(args = (8usize), setup = setup_rust_72da861ed3ef1435)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_72da861ed3ef1435)]
    #[bench::alternating(args = (10usize), setup = setup_rust_72da861ed3ef1435)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_72da861ed3ef1435)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_72da861ed3ef1435)]
    fn rust_72da861ed3ef1435(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_72da861ed3ef1435"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_72da861ed3ef1435(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_72DA861ED3EF1435,
        GROUP_NAME,
        "count_rust_p_s_cnf_s_72da861ed3ef1435"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_72da861ed3ef1435)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_72da861ed3ef1435)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_72da861ed3ef1435)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_72da861ed3ef1435)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_72da861ed3ef1435)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_72da861ed3ef1435)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_72da861ed3ef1435)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_72da861ed3ef1435)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_72da861ed3ef1435)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_72da861ed3ef1435)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_72da861ed3ef1435)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_72da861ed3ef1435)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_72da861ed3ef1435)]
    fn reference_72da861ed3ef1435(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_72da861ed3ef1435"
        );
        std::hint::black_box(result)
    }
    fn setup_native_063f3e5d96b1b033(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_063F3E5D96B1B033,
        GROUP_NAME,
        "count_python_dofile_s_s_s_063f3e5d96b1b033"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_063f3e5d96b1b033)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_063f3e5d96b1b033)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_063f3e5d96b1b033)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_063f3e5d96b1b033)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_063f3e5d96b1b033)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_063f3e5d96b1b033)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_063f3e5d96b1b033)]
    #[bench::zero_run(args = (7usize), setup = setup_native_063f3e5d96b1b033)]
    #[bench::space_run(args = (8usize), setup = setup_native_063f3e5d96b1b033)]
    #[bench::newline_run(args = (9usize), setup = setup_native_063f3e5d96b1b033)]
    #[bench::alternating(args = (10usize), setup = setup_native_063f3e5d96b1b033)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_063f3e5d96b1b033)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_063f3e5d96b1b033)]
    fn native_063f3e5d96b1b033(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_063f3e5d96b1b033"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_063f3e5d96b1b033(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_063F3E5D96B1B033,
        GROUP_NAME,
        "count_rust_dofile_s_s_s_063f3e5d96b1b033"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_063f3e5d96b1b033)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_063f3e5d96b1b033)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_063f3e5d96b1b033)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_063f3e5d96b1b033)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_063f3e5d96b1b033)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_063f3e5d96b1b033)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_063f3e5d96b1b033)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_063f3e5d96b1b033)]
    #[bench::space_run(args = (8usize), setup = setup_rust_063f3e5d96b1b033)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_063f3e5d96b1b033)]
    #[bench::alternating(args = (10usize), setup = setup_rust_063f3e5d96b1b033)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_063f3e5d96b1b033)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_063f3e5d96b1b033)]
    fn rust_063f3e5d96b1b033(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_063f3e5d96b1b033"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_063f3e5d96b1b033(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_063F3E5D96B1B033,
        GROUP_NAME,
        "count_rust_dofile_s_s_s_063f3e5d96b1b033"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_063f3e5d96b1b033)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_063f3e5d96b1b033)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_063f3e5d96b1b033)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_063f3e5d96b1b033)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_063f3e5d96b1b033)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_063f3e5d96b1b033)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_063f3e5d96b1b033)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_063f3e5d96b1b033)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_063f3e5d96b1b033)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_063f3e5d96b1b033)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_063f3e5d96b1b033)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_063f3e5d96b1b033)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_063f3e5d96b1b033)]
    fn reference_063f3e5d96b1b033(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_063f3e5d96b1b033"
        );
        std::hint::black_box(result)
    }
    fn setup_native_db38f0dfaa9adb3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DB38F0DFAA9ADB3D,
        GROUP_NAME,
        "count_python_require_s_s_s_db38f0dfaa9adb3d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_db38f0dfaa9adb3d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_db38f0dfaa9adb3d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_db38f0dfaa9adb3d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_db38f0dfaa9adb3d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_db38f0dfaa9adb3d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_db38f0dfaa9adb3d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_db38f0dfaa9adb3d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_db38f0dfaa9adb3d)]
    #[bench::space_run(args = (8usize), setup = setup_native_db38f0dfaa9adb3d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_db38f0dfaa9adb3d)]
    #[bench::alternating(args = (10usize), setup = setup_native_db38f0dfaa9adb3d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_db38f0dfaa9adb3d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_db38f0dfaa9adb3d)]
    fn native_db38f0dfaa9adb3d(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_db38f0dfaa9adb3d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_db38f0dfaa9adb3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DB38F0DFAA9ADB3D,
        GROUP_NAME,
        "count_rust_require_s_s_s_db38f0dfaa9adb3d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_db38f0dfaa9adb3d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_db38f0dfaa9adb3d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_db38f0dfaa9adb3d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_db38f0dfaa9adb3d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_db38f0dfaa9adb3d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_db38f0dfaa9adb3d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_db38f0dfaa9adb3d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_db38f0dfaa9adb3d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_db38f0dfaa9adb3d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_db38f0dfaa9adb3d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_db38f0dfaa9adb3d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_db38f0dfaa9adb3d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_db38f0dfaa9adb3d)]
    fn rust_db38f0dfaa9adb3d(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_db38f0dfaa9adb3d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_db38f0dfaa9adb3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DB38F0DFAA9ADB3D,
        GROUP_NAME,
        "count_rust_require_s_s_s_db38f0dfaa9adb3d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_db38f0dfaa9adb3d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_db38f0dfaa9adb3d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_db38f0dfaa9adb3d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_db38f0dfaa9adb3d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_db38f0dfaa9adb3d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_db38f0dfaa9adb3d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_db38f0dfaa9adb3d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_db38f0dfaa9adb3d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_db38f0dfaa9adb3d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_db38f0dfaa9adb3d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_db38f0dfaa9adb3d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_db38f0dfaa9adb3d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_db38f0dfaa9adb3d)]
    fn reference_db38f0dfaa9adb3d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_db38f0dfaa9adb3d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d49166f23369e246(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D49166F23369E246,
        GROUP_NAME,
        "count_python_href_s_s_d49166f23369e246"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d49166f23369e246)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d49166f23369e246)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d49166f23369e246)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d49166f23369e246)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d49166f23369e246)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d49166f23369e246)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d49166f23369e246)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d49166f23369e246)]
    #[bench::space_run(args = (8usize), setup = setup_native_d49166f23369e246)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d49166f23369e246)]
    #[bench::alternating(args = (10usize), setup = setup_native_d49166f23369e246)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d49166f23369e246)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d49166f23369e246)]
    fn native_d49166f23369e246(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d49166f23369e246"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d49166f23369e246(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D49166F23369E246,
        GROUP_NAME,
        "count_rust_href_s_s_d49166f23369e246"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d49166f23369e246)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d49166f23369e246)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d49166f23369e246)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d49166f23369e246)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d49166f23369e246)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d49166f23369e246)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d49166f23369e246)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d49166f23369e246)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d49166f23369e246)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d49166f23369e246)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d49166f23369e246)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d49166f23369e246)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d49166f23369e246)]
    fn rust_d49166f23369e246(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d49166f23369e246"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d49166f23369e246(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D49166F23369E246,
        GROUP_NAME,
        "count_rust_href_s_s_d49166f23369e246"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d49166f23369e246)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d49166f23369e246)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d49166f23369e246)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d49166f23369e246)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d49166f23369e246)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d49166f23369e246)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d49166f23369e246)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d49166f23369e246)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d49166f23369e246)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d49166f23369e246)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d49166f23369e246)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d49166f23369e246)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d49166f23369e246)]
    fn reference_d49166f23369e246(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d49166f23369e246"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b4c96a02b34070ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B4C96A02B34070CE,
        GROUP_NAME,
        "count_python_data_url_s_s_b4c96a02b34070ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b4c96a02b34070ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b4c96a02b34070ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b4c96a02b34070ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b4c96a02b34070ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b4c96a02b34070ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b4c96a02b34070ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b4c96a02b34070ce)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b4c96a02b34070ce)]
    #[bench::space_run(args = (8usize), setup = setup_native_b4c96a02b34070ce)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b4c96a02b34070ce)]
    #[bench::alternating(args = (10usize), setup = setup_native_b4c96a02b34070ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b4c96a02b34070ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b4c96a02b34070ce)]
    fn native_b4c96a02b34070ce(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b4c96a02b34070ce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b4c96a02b34070ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B4C96A02B34070CE,
        GROUP_NAME,
        "count_rust_data_url_s_s_b4c96a02b34070ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b4c96a02b34070ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b4c96a02b34070ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b4c96a02b34070ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b4c96a02b34070ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b4c96a02b34070ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b4c96a02b34070ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b4c96a02b34070ce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b4c96a02b34070ce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b4c96a02b34070ce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b4c96a02b34070ce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b4c96a02b34070ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b4c96a02b34070ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b4c96a02b34070ce)]
    fn rust_b4c96a02b34070ce(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b4c96a02b34070ce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b4c96a02b34070ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B4C96A02B34070CE,
        GROUP_NAME,
        "count_rust_data_url_s_s_b4c96a02b34070ce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b4c96a02b34070ce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b4c96a02b34070ce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b4c96a02b34070ce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b4c96a02b34070ce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b4c96a02b34070ce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b4c96a02b34070ce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b4c96a02b34070ce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b4c96a02b34070ce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b4c96a02b34070ce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b4c96a02b34070ce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b4c96a02b34070ce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b4c96a02b34070ce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b4c96a02b34070ce)]
    fn reference_b4c96a02b34070ce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b4c96a02b34070ce"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2dfca4e328ca2045(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2DFCA4E328CA2045,
        GROUP_NAME,
        "count_python_s_parsed_by_web_2dfca4e328ca2045"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2dfca4e328ca2045)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2dfca4e328ca2045)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2dfca4e328ca2045)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2dfca4e328ca2045)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2dfca4e328ca2045)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2dfca4e328ca2045)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2dfca4e328ca2045)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2dfca4e328ca2045)]
    #[bench::space_run(args = (8usize), setup = setup_native_2dfca4e328ca2045)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2dfca4e328ca2045)]
    #[bench::alternating(args = (10usize), setup = setup_native_2dfca4e328ca2045)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2dfca4e328ca2045)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2dfca4e328ca2045)]
    fn native_2dfca4e328ca2045(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2dfca4e328ca2045"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2dfca4e328ca2045(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2DFCA4E328CA2045,
        GROUP_NAME,
        "count_rust_s_parsed_by_web_2dfca4e328ca2045"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2dfca4e328ca2045)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2dfca4e328ca2045)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2dfca4e328ca2045)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2dfca4e328ca2045)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2dfca4e328ca2045)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2dfca4e328ca2045)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2dfca4e328ca2045)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2dfca4e328ca2045)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2dfca4e328ca2045)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2dfca4e328ca2045)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2dfca4e328ca2045)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2dfca4e328ca2045)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2dfca4e328ca2045)]
    fn rust_2dfca4e328ca2045(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2dfca4e328ca2045"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2dfca4e328ca2045(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2DFCA4E328CA2045,
        GROUP_NAME,
        "count_rust_s_parsed_by_web_2dfca4e328ca2045"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2dfca4e328ca2045)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2dfca4e328ca2045)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2dfca4e328ca2045)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2dfca4e328ca2045)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2dfca4e328ca2045)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2dfca4e328ca2045)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2dfca4e328ca2045)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2dfca4e328ca2045)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2dfca4e328ca2045)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2dfca4e328ca2045)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2dfca4e328ca2045)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2dfca4e328ca2045)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2dfca4e328ca2045)]
    fn reference_2dfca4e328ca2045(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2dfca4e328ca2045"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a3e15c31e5c3b1f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A3E15C31E5C3B1F8,
        GROUP_NAME,
        "count_python_include_s_includes_a3e15c31e5c3b1f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a3e15c31e5c3b1f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a3e15c31e5c3b1f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a3e15c31e5c3b1f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a3e15c31e5c3b1f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a3e15c31e5c3b1f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a3e15c31e5c3b1f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a3e15c31e5c3b1f8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a3e15c31e5c3b1f8)]
    #[bench::space_run(args = (8usize), setup = setup_native_a3e15c31e5c3b1f8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a3e15c31e5c3b1f8)]
    #[bench::alternating(args = (10usize), setup = setup_native_a3e15c31e5c3b1f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a3e15c31e5c3b1f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a3e15c31e5c3b1f8)]
    fn native_a3e15c31e5c3b1f8(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a3e15c31e5c3b1f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a3e15c31e5c3b1f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A3E15C31E5C3B1F8,
        GROUP_NAME,
        "count_rust_include_s_includes_a3e15c31e5c3b1f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a3e15c31e5c3b1f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a3e15c31e5c3b1f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a3e15c31e5c3b1f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a3e15c31e5c3b1f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a3e15c31e5c3b1f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a3e15c31e5c3b1f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a3e15c31e5c3b1f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a3e15c31e5c3b1f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a3e15c31e5c3b1f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a3e15c31e5c3b1f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a3e15c31e5c3b1f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a3e15c31e5c3b1f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a3e15c31e5c3b1f8)]
    fn rust_a3e15c31e5c3b1f8(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a3e15c31e5c3b1f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a3e15c31e5c3b1f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A3E15C31E5C3B1F8,
        GROUP_NAME,
        "count_rust_include_s_includes_a3e15c31e5c3b1f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a3e15c31e5c3b1f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a3e15c31e5c3b1f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a3e15c31e5c3b1f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a3e15c31e5c3b1f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a3e15c31e5c3b1f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a3e15c31e5c3b1f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a3e15c31e5c3b1f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a3e15c31e5c3b1f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a3e15c31e5c3b1f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a3e15c31e5c3b1f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a3e15c31e5c3b1f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a3e15c31e5c3b1f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a3e15c31e5c3b1f8)]
    fn reference_a3e15c31e5c3b1f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a3e15c31e5c3b1f8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0462d63ed0211b09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0462D63ED0211B09,
        GROUP_NAME,
        "count_python_pragma_s_key_s_0462d63ed0211b09"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0462d63ed0211b09)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0462d63ed0211b09)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0462d63ed0211b09)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0462d63ed0211b09)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0462d63ed0211b09)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0462d63ed0211b09)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0462d63ed0211b09)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0462d63ed0211b09)]
    #[bench::space_run(args = (8usize), setup = setup_native_0462d63ed0211b09)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0462d63ed0211b09)]
    #[bench::alternating(args = (10usize), setup = setup_native_0462d63ed0211b09)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0462d63ed0211b09)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0462d63ed0211b09)]
    fn native_0462d63ed0211b09(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0462d63ed0211b09"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0462d63ed0211b09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0462D63ED0211B09,
        GROUP_NAME,
        "count_rust_pragma_s_key_s_0462d63ed0211b09"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0462d63ed0211b09)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0462d63ed0211b09)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0462d63ed0211b09)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0462d63ed0211b09)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0462d63ed0211b09)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0462d63ed0211b09)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0462d63ed0211b09)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0462d63ed0211b09)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0462d63ed0211b09)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0462d63ed0211b09)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0462d63ed0211b09)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0462d63ed0211b09)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0462d63ed0211b09)]
    fn rust_0462d63ed0211b09(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0462d63ed0211b09"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0462d63ed0211b09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0462D63ED0211B09,
        GROUP_NAME,
        "count_rust_pragma_s_key_s_0462d63ed0211b09"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0462d63ed0211b09)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0462d63ed0211b09)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0462d63ed0211b09)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0462d63ed0211b09)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0462d63ed0211b09)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0462d63ed0211b09)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0462d63ed0211b09)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0462d63ed0211b09)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0462d63ed0211b09)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0462d63ed0211b09)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0462d63ed0211b09)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0462d63ed0211b09)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0462d63ed0211b09)]
    fn reference_0462d63ed0211b09(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0462d63ed0211b09"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1e10d5a09d6c7cbe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1E10D5A09D6C7CBE,
        GROUP_NAME,
        "count_rust_plan_mode_create_plan_1e10d5a09d6c7cbe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1e10d5a09d6c7cbe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1e10d5a09d6c7cbe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1e10d5a09d6c7cbe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1e10d5a09d6c7cbe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1e10d5a09d6c7cbe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1e10d5a09d6c7cbe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1e10d5a09d6c7cbe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1e10d5a09d6c7cbe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1e10d5a09d6c7cbe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1e10d5a09d6c7cbe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1e10d5a09d6c7cbe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1e10d5a09d6c7cbe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1e10d5a09d6c7cbe)]
    fn rust_1e10d5a09d6c7cbe(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1e10d5a09d6c7cbe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1e10d5a09d6c7cbe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1E10D5A09D6C7CBE,
        GROUP_NAME,
        "count_rust_plan_mode_create_plan_1e10d5a09d6c7cbe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1e10d5a09d6c7cbe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1e10d5a09d6c7cbe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1e10d5a09d6c7cbe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1e10d5a09d6c7cbe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1e10d5a09d6c7cbe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1e10d5a09d6c7cbe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1e10d5a09d6c7cbe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1e10d5a09d6c7cbe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1e10d5a09d6c7cbe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1e10d5a09d6c7cbe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1e10d5a09d6c7cbe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1e10d5a09d6c7cbe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1e10d5a09d6c7cbe)]
    fn reference_1e10d5a09d6c7cbe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1e10d5a09d6c7cbe"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3841a244df1b90e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3841A244DF1B90E2,
        GROUP_NAME,
        "count_python_s_fix_s_3841a244df1b90e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3841a244df1b90e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3841a244df1b90e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3841a244df1b90e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3841a244df1b90e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3841a244df1b90e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3841a244df1b90e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3841a244df1b90e2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3841a244df1b90e2)]
    #[bench::space_run(args = (8usize), setup = setup_native_3841a244df1b90e2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3841a244df1b90e2)]
    #[bench::alternating(args = (10usize), setup = setup_native_3841a244df1b90e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3841a244df1b90e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3841a244df1b90e2)]
    fn native_3841a244df1b90e2(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3841a244df1b90e2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3841a244df1b90e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3841A244DF1B90E2,
        GROUP_NAME,
        "count_rust_s_fix_s_3841a244df1b90e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3841a244df1b90e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3841a244df1b90e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3841a244df1b90e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3841a244df1b90e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3841a244df1b90e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3841a244df1b90e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3841a244df1b90e2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3841a244df1b90e2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3841a244df1b90e2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3841a244df1b90e2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3841a244df1b90e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3841a244df1b90e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3841a244df1b90e2)]
    fn rust_3841a244df1b90e2(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3841a244df1b90e2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3841a244df1b90e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3841A244DF1B90E2,
        GROUP_NAME,
        "count_rust_s_fix_s_3841a244df1b90e2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3841a244df1b90e2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3841a244df1b90e2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3841a244df1b90e2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3841a244df1b90e2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3841a244df1b90e2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3841a244df1b90e2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3841a244df1b90e2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3841a244df1b90e2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3841a244df1b90e2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3841a244df1b90e2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3841a244df1b90e2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3841a244df1b90e2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3841a244df1b90e2)]
    fn reference_3841a244df1b90e2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3841a244df1b90e2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_540722ab3b8c586d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_540722AB3B8C586D,
        GROUP_NAME,
        "count_python_s_fortran_s_540722ab3b8c586d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_540722ab3b8c586d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_540722ab3b8c586d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_540722ab3b8c586d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_540722ab3b8c586d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_540722ab3b8c586d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_540722ab3b8c586d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_540722ab3b8c586d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_540722ab3b8c586d)]
    #[bench::space_run(args = (8usize), setup = setup_native_540722ab3b8c586d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_540722ab3b8c586d)]
    #[bench::alternating(args = (10usize), setup = setup_native_540722ab3b8c586d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_540722ab3b8c586d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_540722ab3b8c586d)]
    fn native_540722ab3b8c586d(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_540722ab3b8c586d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_540722ab3b8c586d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_540722AB3B8C586D,
        GROUP_NAME,
        "count_rust_s_fortran_s_540722ab3b8c586d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_540722ab3b8c586d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_540722ab3b8c586d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_540722ab3b8c586d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_540722ab3b8c586d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_540722ab3b8c586d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_540722ab3b8c586d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_540722ab3b8c586d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_540722ab3b8c586d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_540722ab3b8c586d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_540722ab3b8c586d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_540722ab3b8c586d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_540722ab3b8c586d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_540722ab3b8c586d)]
    fn rust_540722ab3b8c586d(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_540722ab3b8c586d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_540722ab3b8c586d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_540722AB3B8C586D,
        GROUP_NAME,
        "count_rust_s_fortran_s_540722ab3b8c586d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_540722ab3b8c586d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_540722ab3b8c586d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_540722ab3b8c586d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_540722ab3b8c586d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_540722ab3b8c586d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_540722ab3b8c586d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_540722ab3b8c586d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_540722ab3b8c586d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_540722ab3b8c586d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_540722ab3b8c586d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_540722ab3b8c586d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_540722ab3b8c586d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_540722ab3b8c586d)]
    fn reference_540722ab3b8c586d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_540722ab3b8c586d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_77757a7ad4f24bea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_77757A7AD4F24BEA,
        GROUP_NAME,
        "count_python_s_f90_s_77757a7ad4f24bea"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_77757a7ad4f24bea)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_77757a7ad4f24bea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_77757a7ad4f24bea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_77757a7ad4f24bea)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_77757a7ad4f24bea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_77757a7ad4f24bea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_77757a7ad4f24bea)]
    #[bench::zero_run(args = (7usize), setup = setup_native_77757a7ad4f24bea)]
    #[bench::space_run(args = (8usize), setup = setup_native_77757a7ad4f24bea)]
    #[bench::newline_run(args = (9usize), setup = setup_native_77757a7ad4f24bea)]
    #[bench::alternating(args = (10usize), setup = setup_native_77757a7ad4f24bea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_77757a7ad4f24bea)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_77757a7ad4f24bea)]
    fn native_77757a7ad4f24bea(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_77757a7ad4f24bea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_77757a7ad4f24bea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_77757A7AD4F24BEA,
        GROUP_NAME,
        "count_rust_s_f90_s_77757a7ad4f24bea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_77757a7ad4f24bea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_77757a7ad4f24bea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_77757a7ad4f24bea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_77757a7ad4f24bea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_77757a7ad4f24bea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_77757a7ad4f24bea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_77757a7ad4f24bea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_77757a7ad4f24bea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_77757a7ad4f24bea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_77757a7ad4f24bea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_77757a7ad4f24bea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_77757a7ad4f24bea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_77757a7ad4f24bea)]
    fn rust_77757a7ad4f24bea(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_77757a7ad4f24bea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_77757a7ad4f24bea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_77757A7AD4F24BEA,
        GROUP_NAME,
        "count_rust_s_f90_s_77757a7ad4f24bea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_77757a7ad4f24bea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_77757a7ad4f24bea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_77757a7ad4f24bea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_77757a7ad4f24bea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_77757a7ad4f24bea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_77757a7ad4f24bea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_77757a7ad4f24bea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_77757a7ad4f24bea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_77757a7ad4f24bea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_77757a7ad4f24bea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_77757a7ad4f24bea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_77757a7ad4f24bea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_77757a7ad4f24bea)]
    fn reference_77757a7ad4f24bea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_77757a7ad4f24bea"
        );
        std::hint::black_box(result)
    }
    fn setup_native_88c5dd7b305e2ca1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_88C5DD7B305E2CA1,
        GROUP_NAME,
        "count_python_s_s_88c5dd7b305e2ca1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_88c5dd7b305e2ca1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_88c5dd7b305e2ca1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_88c5dd7b305e2ca1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_88c5dd7b305e2ca1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_88c5dd7b305e2ca1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_88c5dd7b305e2ca1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_88c5dd7b305e2ca1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_88c5dd7b305e2ca1)]
    #[bench::space_run(args = (8usize), setup = setup_native_88c5dd7b305e2ca1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_88c5dd7b305e2ca1)]
    #[bench::alternating(args = (10usize), setup = setup_native_88c5dd7b305e2ca1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_88c5dd7b305e2ca1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_88c5dd7b305e2ca1)]
    fn native_88c5dd7b305e2ca1(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_88c5dd7b305e2ca1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_88c5dd7b305e2ca1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_88C5DD7B305E2CA1, GROUP_NAME, "count_rust_s_s_88c5dd7b305e2ca1")]
    #[bench::empty(args = (0usize), setup = setup_rust_88c5dd7b305e2ca1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_88c5dd7b305e2ca1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_88c5dd7b305e2ca1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_88c5dd7b305e2ca1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_88c5dd7b305e2ca1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_88c5dd7b305e2ca1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_88c5dd7b305e2ca1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_88c5dd7b305e2ca1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_88c5dd7b305e2ca1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_88c5dd7b305e2ca1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_88c5dd7b305e2ca1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_88c5dd7b305e2ca1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_88c5dd7b305e2ca1)]
    fn rust_88c5dd7b305e2ca1(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_88c5dd7b305e2ca1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_88c5dd7b305e2ca1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_88C5DD7B305E2CA1,
        GROUP_NAME,
        "count_rust_s_s_88c5dd7b305e2ca1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_88c5dd7b305e2ca1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_88c5dd7b305e2ca1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_88c5dd7b305e2ca1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_88c5dd7b305e2ca1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_88c5dd7b305e2ca1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_88c5dd7b305e2ca1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_88c5dd7b305e2ca1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_88c5dd7b305e2ca1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_88c5dd7b305e2ca1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_88c5dd7b305e2ca1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_88c5dd7b305e2ca1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_88c5dd7b305e2ca1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_88c5dd7b305e2ca1)]
    fn reference_88c5dd7b305e2ca1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_88c5dd7b305e2ca1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_31b79a1dbfbe9fdd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_31B79A1DBFBE9FDD,
        GROUP_NAME,
        "count_python_class_label_s_1_31b79a1dbfbe9fdd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_31b79a1dbfbe9fdd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_31b79a1dbfbe9fdd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_31b79a1dbfbe9fdd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_31b79a1dbfbe9fdd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_31b79a1dbfbe9fdd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_31b79a1dbfbe9fdd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_31b79a1dbfbe9fdd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_31b79a1dbfbe9fdd)]
    #[bench::space_run(args = (8usize), setup = setup_native_31b79a1dbfbe9fdd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_31b79a1dbfbe9fdd)]
    #[bench::alternating(args = (10usize), setup = setup_native_31b79a1dbfbe9fdd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_31b79a1dbfbe9fdd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_31b79a1dbfbe9fdd)]
    fn native_31b79a1dbfbe9fdd(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_31b79a1dbfbe9fdd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_31b79a1dbfbe9fdd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_31B79A1DBFBE9FDD,
        GROUP_NAME,
        "count_rust_class_label_s_1_31b79a1dbfbe9fdd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_31b79a1dbfbe9fdd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_31b79a1dbfbe9fdd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_31b79a1dbfbe9fdd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_31b79a1dbfbe9fdd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_31b79a1dbfbe9fdd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_31b79a1dbfbe9fdd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_31b79a1dbfbe9fdd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_31b79a1dbfbe9fdd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_31b79a1dbfbe9fdd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_31b79a1dbfbe9fdd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_31b79a1dbfbe9fdd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_31b79a1dbfbe9fdd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_31b79a1dbfbe9fdd)]
    fn rust_31b79a1dbfbe9fdd(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_31b79a1dbfbe9fdd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_31b79a1dbfbe9fdd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_31B79A1DBFBE9FDD,
        GROUP_NAME,
        "count_rust_class_label_s_1_31b79a1dbfbe9fdd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_31b79a1dbfbe9fdd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_31b79a1dbfbe9fdd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_31b79a1dbfbe9fdd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_31b79a1dbfbe9fdd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_31b79a1dbfbe9fdd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_31b79a1dbfbe9fdd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_31b79a1dbfbe9fdd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_31b79a1dbfbe9fdd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_31b79a1dbfbe9fdd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_31b79a1dbfbe9fdd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_31b79a1dbfbe9fdd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_31b79a1dbfbe9fdd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_31b79a1dbfbe9fdd)]
    fn reference_31b79a1dbfbe9fdd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_31b79a1dbfbe9fdd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_037662b420cc8b4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_037662B420CC8B4F,
        GROUP_NAME,
        "count_python_include_applies_to_s_037662b420cc8b4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_037662b420cc8b4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_037662b420cc8b4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_037662b420cc8b4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_037662b420cc8b4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_037662b420cc8b4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_037662b420cc8b4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_037662b420cc8b4f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_037662b420cc8b4f)]
    #[bench::space_run(args = (8usize), setup = setup_native_037662b420cc8b4f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_037662b420cc8b4f)]
    #[bench::alternating(args = (10usize), setup = setup_native_037662b420cc8b4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_037662b420cc8b4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_037662b420cc8b4f)]
    fn native_037662b420cc8b4f(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_037662b420cc8b4f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_037662b420cc8b4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_037662B420CC8B4F,
        GROUP_NAME,
        "count_rust_include_applies_to_s_037662b420cc8b4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_037662b420cc8b4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_037662b420cc8b4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_037662b420cc8b4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_037662b420cc8b4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_037662b420cc8b4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_037662b420cc8b4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_037662b420cc8b4f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_037662b420cc8b4f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_037662b420cc8b4f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_037662b420cc8b4f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_037662b420cc8b4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_037662b420cc8b4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_037662b420cc8b4f)]
    fn rust_037662b420cc8b4f(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_037662b420cc8b4f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_037662b420cc8b4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_037662B420CC8B4F,
        GROUP_NAME,
        "count_rust_include_applies_to_s_037662b420cc8b4f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_037662b420cc8b4f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_037662b420cc8b4f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_037662b420cc8b4f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_037662b420cc8b4f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_037662b420cc8b4f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_037662b420cc8b4f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_037662b420cc8b4f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_037662b420cc8b4f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_037662b420cc8b4f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_037662b420cc8b4f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_037662b420cc8b4f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_037662b420cc8b4f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_037662b420cc8b4f)]
    fn reference_037662b420cc8b4f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_037662b420cc8b4f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0c01597943613274(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0C01597943613274,
        GROUP_NAME,
        "count_python_if_s_s_startswith_0c01597943613274"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0c01597943613274)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0c01597943613274)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0c01597943613274)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0c01597943613274)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0c01597943613274)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0c01597943613274)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0c01597943613274)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0c01597943613274)]
    #[bench::space_run(args = (8usize), setup = setup_native_0c01597943613274)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0c01597943613274)]
    #[bench::alternating(args = (10usize), setup = setup_native_0c01597943613274)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0c01597943613274)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0c01597943613274)]
    fn native_0c01597943613274(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0c01597943613274"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0c01597943613274(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0C01597943613274,
        GROUP_NAME,
        "count_rust_if_s_s_startswith_0c01597943613274"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0c01597943613274)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0c01597943613274)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0c01597943613274)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0c01597943613274)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0c01597943613274)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0c01597943613274)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0c01597943613274)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0c01597943613274)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0c01597943613274)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0c01597943613274)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0c01597943613274)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0c01597943613274)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0c01597943613274)]
    fn rust_0c01597943613274(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0c01597943613274"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0c01597943613274(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0C01597943613274,
        GROUP_NAME,
        "count_rust_if_s_s_startswith_0c01597943613274"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0c01597943613274)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0c01597943613274)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0c01597943613274)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0c01597943613274)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0c01597943613274)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0c01597943613274)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0c01597943613274)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0c01597943613274)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0c01597943613274)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0c01597943613274)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0c01597943613274)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0c01597943613274)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0c01597943613274)]
    fn reference_0c01597943613274(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0c01597943613274"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_31becb94aa97d433(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_31BECB94AA97D433,
        GROUP_NAME,
        "count_rust_docs_src_py39_py_31becb94aa97d433"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_31becb94aa97d433)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_31becb94aa97d433)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_31becb94aa97d433)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_31becb94aa97d433)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_31becb94aa97d433)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_31becb94aa97d433)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_31becb94aa97d433)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_31becb94aa97d433)]
    #[bench::space_run(args = (8usize), setup = setup_rust_31becb94aa97d433)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_31becb94aa97d433)]
    #[bench::alternating(args = (10usize), setup = setup_rust_31becb94aa97d433)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_31becb94aa97d433)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_31becb94aa97d433)]
    fn rust_31becb94aa97d433(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_31becb94aa97d433"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_31becb94aa97d433(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_31BECB94AA97D433,
        GROUP_NAME,
        "count_rust_docs_src_py39_py_31becb94aa97d433"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_31becb94aa97d433)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_31becb94aa97d433)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_31becb94aa97d433)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_31becb94aa97d433)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_31becb94aa97d433)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_31becb94aa97d433)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_31becb94aa97d433)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_31becb94aa97d433)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_31becb94aa97d433)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_31becb94aa97d433)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_31becb94aa97d433)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_31becb94aa97d433)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_31becb94aa97d433)]
    fn reference_31becb94aa97d433(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_31becb94aa97d433"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_182e3246b1297e89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_182E3246B1297E89,
        GROUP_NAME,
        "count_rust_cannot_on_a_closed_182e3246b1297e89"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_182e3246b1297e89)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_182e3246b1297e89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_182e3246b1297e89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_182e3246b1297e89)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_182e3246b1297e89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_182e3246b1297e89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_182e3246b1297e89)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_182e3246b1297e89)]
    #[bench::space_run(args = (8usize), setup = setup_rust_182e3246b1297e89)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_182e3246b1297e89)]
    #[bench::alternating(args = (10usize), setup = setup_rust_182e3246b1297e89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_182e3246b1297e89)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_182e3246b1297e89)]
    fn rust_182e3246b1297e89(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_182e3246b1297e89"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_182e3246b1297e89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_182E3246B1297E89,
        GROUP_NAME,
        "count_rust_cannot_on_a_closed_182e3246b1297e89"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_182e3246b1297e89)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_182e3246b1297e89)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_182e3246b1297e89)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_182e3246b1297e89)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_182e3246b1297e89)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_182e3246b1297e89)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_182e3246b1297e89)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_182e3246b1297e89)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_182e3246b1297e89)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_182e3246b1297e89)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_182e3246b1297e89)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_182e3246b1297e89)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_182e3246b1297e89)]
    fn reference_182e3246b1297e89(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_182e3246b1297e89"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_565ec5ebd9cf57ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_565EC5EBD9CF57AD,
        GROUP_NAME,
        "count_rust_s_div_class_video_565ec5ebd9cf57ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_565ec5ebd9cf57ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_565ec5ebd9cf57ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_565ec5ebd9cf57ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_565ec5ebd9cf57ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_565ec5ebd9cf57ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_565ec5ebd9cf57ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_565ec5ebd9cf57ad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_565ec5ebd9cf57ad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_565ec5ebd9cf57ad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_565ec5ebd9cf57ad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_565ec5ebd9cf57ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_565ec5ebd9cf57ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_565ec5ebd9cf57ad)]
    fn rust_565ec5ebd9cf57ad(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_565ec5ebd9cf57ad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_565ec5ebd9cf57ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_565EC5EBD9CF57AD,
        GROUP_NAME,
        "count_rust_s_div_class_video_565ec5ebd9cf57ad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_565ec5ebd9cf57ad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_565ec5ebd9cf57ad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_565ec5ebd9cf57ad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_565ec5ebd9cf57ad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_565ec5ebd9cf57ad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_565ec5ebd9cf57ad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_565ec5ebd9cf57ad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_565ec5ebd9cf57ad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_565ec5ebd9cf57ad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_565ec5ebd9cf57ad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_565ec5ebd9cf57ad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_565ec5ebd9cf57ad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_565ec5ebd9cf57ad)]
    fn reference_565ec5ebd9cf57ad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_565ec5ebd9cf57ad"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fa2a7976e833a368(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FA2A7976E833A368,
        GROUP_NAME,
        "count_python_define_p_macro_w_fa2a7976e833a368"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fa2a7976e833a368)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fa2a7976e833a368)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fa2a7976e833a368)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fa2a7976e833a368)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fa2a7976e833a368)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fa2a7976e833a368)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fa2a7976e833a368)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fa2a7976e833a368)]
    #[bench::space_run(args = (8usize), setup = setup_native_fa2a7976e833a368)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fa2a7976e833a368)]
    #[bench::alternating(args = (10usize), setup = setup_native_fa2a7976e833a368)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fa2a7976e833a368)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fa2a7976e833a368)]
    fn native_fa2a7976e833a368(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fa2a7976e833a368"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fa2a7976e833a368(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FA2A7976E833A368,
        GROUP_NAME,
        "count_rust_define_p_macro_w_fa2a7976e833a368"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fa2a7976e833a368)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fa2a7976e833a368)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fa2a7976e833a368)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fa2a7976e833a368)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fa2a7976e833a368)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fa2a7976e833a368)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fa2a7976e833a368)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fa2a7976e833a368)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fa2a7976e833a368)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fa2a7976e833a368)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fa2a7976e833a368)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fa2a7976e833a368)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fa2a7976e833a368)]
    fn rust_fa2a7976e833a368(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fa2a7976e833a368"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa2a7976e833a368(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA2A7976E833A368,
        GROUP_NAME,
        "count_rust_define_p_macro_w_fa2a7976e833a368"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa2a7976e833a368)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa2a7976e833a368)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa2a7976e833a368)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa2a7976e833a368)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa2a7976e833a368)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa2a7976e833a368)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa2a7976e833a368)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa2a7976e833a368)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa2a7976e833a368)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa2a7976e833a368)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa2a7976e833a368)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa2a7976e833a368)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa2a7976e833a368)]
    fn reference_fa2a7976e833a368(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa2a7976e833a368"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a827e1d1f6e09e92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A827E1D1F6E09E92,
        GROUP_NAME,
        "count_rust_codename_a827e1d1f6e09e92"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a827e1d1f6e09e92)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a827e1d1f6e09e92)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a827e1d1f6e09e92)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a827e1d1f6e09e92)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a827e1d1f6e09e92)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a827e1d1f6e09e92)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a827e1d1f6e09e92)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a827e1d1f6e09e92)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a827e1d1f6e09e92)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a827e1d1f6e09e92)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a827e1d1f6e09e92)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a827e1d1f6e09e92)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a827e1d1f6e09e92)]
    fn rust_a827e1d1f6e09e92(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a827e1d1f6e09e92"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a827e1d1f6e09e92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A827E1D1F6E09E92,
        GROUP_NAME,
        "count_rust_codename_a827e1d1f6e09e92"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a827e1d1f6e09e92)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a827e1d1f6e09e92)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a827e1d1f6e09e92)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a827e1d1f6e09e92)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a827e1d1f6e09e92)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a827e1d1f6e09e92)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a827e1d1f6e09e92)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a827e1d1f6e09e92)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a827e1d1f6e09e92)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a827e1d1f6e09e92)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a827e1d1f6e09e92)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a827e1d1f6e09e92)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a827e1d1f6e09e92)]
    fn reference_a827e1d1f6e09e92(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a827e1d1f6e09e92"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9f6620f3914d28c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9F6620F3914D28C4,
        GROUP_NAME,
        "count_python_literal_p_charset_non_9f6620f3914d28c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9f6620f3914d28c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9f6620f3914d28c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9f6620f3914d28c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9f6620f3914d28c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9f6620f3914d28c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9f6620f3914d28c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9f6620f3914d28c4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9f6620f3914d28c4)]
    #[bench::space_run(args = (8usize), setup = setup_native_9f6620f3914d28c4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9f6620f3914d28c4)]
    #[bench::alternating(args = (10usize), setup = setup_native_9f6620f3914d28c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9f6620f3914d28c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9f6620f3914d28c4)]
    fn native_9f6620f3914d28c4(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9f6620f3914d28c4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9f6620f3914d28c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9F6620F3914D28C4,
        GROUP_NAME,
        "count_rust_literal_p_charset_non_9f6620f3914d28c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9f6620f3914d28c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9f6620f3914d28c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9f6620f3914d28c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9f6620f3914d28c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9f6620f3914d28c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9f6620f3914d28c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9f6620f3914d28c4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9f6620f3914d28c4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9f6620f3914d28c4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9f6620f3914d28c4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9f6620f3914d28c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9f6620f3914d28c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9f6620f3914d28c4)]
    fn rust_9f6620f3914d28c4(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9f6620f3914d28c4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9f6620f3914d28c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9F6620F3914D28C4,
        GROUP_NAME,
        "count_rust_literal_p_charset_non_9f6620f3914d28c4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9f6620f3914d28c4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9f6620f3914d28c4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9f6620f3914d28c4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9f6620f3914d28c4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9f6620f3914d28c4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9f6620f3914d28c4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9f6620f3914d28c4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9f6620f3914d28c4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9f6620f3914d28c4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9f6620f3914d28c4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9f6620f3914d28c4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9f6620f3914d28c4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9f6620f3914d28c4)]
    fn reference_9f6620f3914d28c4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9f6620f3914d28c4"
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
                criterion::BenchmarkId::new(RUST_D5248B00AC9B1E72.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d5248b00ac9b1e72(regime);
                    bencher.iter(|| rust_d5248b00ac9b1e72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D5248B00AC9B1E72.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d5248b00ac9b1e72(regime);
                    bencher.iter(|| reference_d5248b00ac9b1e72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E2A8D8B9875A8ADA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e2a8d8b9875a8ada(regime);
                    bencher.iter(|| native_e2a8d8b9875a8ada(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E2A8D8B9875A8ADA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e2a8d8b9875a8ada(regime);
                    bencher.iter(|| rust_e2a8d8b9875a8ada(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E2A8D8B9875A8ADA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e2a8d8b9875a8ada(regime);
                    bencher.iter(|| reference_e2a8d8b9875a8ada(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EC20C55249176846.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ec20c55249176846(regime);
                    bencher.iter(|| native_ec20c55249176846(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC20C55249176846.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec20c55249176846(regime);
                    bencher.iter(|| rust_ec20c55249176846(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC20C55249176846.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec20c55249176846(regime);
                    bencher.iter(|| reference_ec20c55249176846(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_09C54BEBD466E575.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_09c54bebd466e575(regime);
                    bencher.iter(|| native_09c54bebd466e575(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09C54BEBD466E575.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09c54bebd466e575(regime);
                    bencher.iter(|| rust_09c54bebd466e575(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09C54BEBD466E575.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09c54bebd466e575(regime);
                    bencher.iter(|| reference_09c54bebd466e575(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_22A1FF0FD0FBD436.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_22a1ff0fd0fbd436(regime);
                    bencher.iter(|| native_22a1ff0fd0fbd436(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_22A1FF0FD0FBD436.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_22a1ff0fd0fbd436(regime);
                    bencher.iter(|| rust_22a1ff0fd0fbd436(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_22A1FF0FD0FBD436.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_22a1ff0fd0fbd436(regime);
                    bencher.iter(|| reference_22a1ff0fd0fbd436(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_50A780CA417C74BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_50a780ca417c74be(regime);
                    bencher.iter(|| native_50a780ca417c74be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_50A780CA417C74BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_50a780ca417c74be(regime);
                    bencher.iter(|| rust_50a780ca417c74be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_50A780CA417C74BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_50a780ca417c74be(regime);
                    bencher.iter(|| reference_50a780ca417c74be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BD0DD0A9F612204E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bd0dd0a9f612204e(regime);
                    bencher.iter(|| rust_bd0dd0a9f612204e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD0DD0A9F612204E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd0dd0a9f612204e(regime);
                    bencher.iter(|| reference_bd0dd0a9f612204e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2BD6552ABC986922.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2bd6552abc986922(regime);
                    bencher.iter(|| native_2bd6552abc986922(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2BD6552ABC986922.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2bd6552abc986922(regime);
                    bencher.iter(|| rust_2bd6552abc986922(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2BD6552ABC986922.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2bd6552abc986922(regime);
                    bencher.iter(|| reference_2bd6552abc986922(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_30D426377449F052.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_30d426377449f052(regime);
                    bencher.iter(|| native_30d426377449f052(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_30D426377449F052.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_30d426377449f052(regime);
                    bencher.iter(|| rust_30d426377449f052(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_30D426377449F052.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_30d426377449f052(regime);
                    bencher.iter(|| reference_30d426377449f052(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9C72E478201CE3D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9c72e478201ce3d5(regime);
                    bencher.iter(|| native_9c72e478201ce3d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9C72E478201CE3D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9c72e478201ce3d5(regime);
                    bencher.iter(|| rust_9c72e478201ce3d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9C72E478201CE3D5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9c72e478201ce3d5(regime);
                    bencher.iter(|| reference_9c72e478201ce3d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_72DA861ED3EF1435.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_72da861ed3ef1435(regime);
                    bencher.iter(|| native_72da861ed3ef1435(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_72DA861ED3EF1435.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_72da861ed3ef1435(regime);
                    bencher.iter(|| rust_72da861ed3ef1435(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_72DA861ED3EF1435.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_72da861ed3ef1435(regime);
                    bencher.iter(|| reference_72da861ed3ef1435(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_063F3E5D96B1B033.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_063f3e5d96b1b033(regime);
                    bencher.iter(|| native_063f3e5d96b1b033(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_063F3E5D96B1B033.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_063f3e5d96b1b033(regime);
                    bencher.iter(|| rust_063f3e5d96b1b033(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_063F3E5D96B1B033.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_063f3e5d96b1b033(regime);
                    bencher.iter(|| reference_063f3e5d96b1b033(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DB38F0DFAA9ADB3D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_db38f0dfaa9adb3d(regime);
                    bencher.iter(|| native_db38f0dfaa9adb3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DB38F0DFAA9ADB3D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_db38f0dfaa9adb3d(regime);
                    bencher.iter(|| rust_db38f0dfaa9adb3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DB38F0DFAA9ADB3D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_db38f0dfaa9adb3d(regime);
                    bencher.iter(|| reference_db38f0dfaa9adb3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D49166F23369E246.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d49166f23369e246(regime);
                    bencher.iter(|| native_d49166f23369e246(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D49166F23369E246.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d49166f23369e246(regime);
                    bencher.iter(|| rust_d49166f23369e246(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D49166F23369E246.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d49166f23369e246(regime);
                    bencher.iter(|| reference_d49166f23369e246(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B4C96A02B34070CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b4c96a02b34070ce(regime);
                    bencher.iter(|| native_b4c96a02b34070ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B4C96A02B34070CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b4c96a02b34070ce(regime);
                    bencher.iter(|| rust_b4c96a02b34070ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B4C96A02B34070CE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b4c96a02b34070ce(regime);
                    bencher.iter(|| reference_b4c96a02b34070ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2DFCA4E328CA2045.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2dfca4e328ca2045(regime);
                    bencher.iter(|| native_2dfca4e328ca2045(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2DFCA4E328CA2045.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2dfca4e328ca2045(regime);
                    bencher.iter(|| rust_2dfca4e328ca2045(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2DFCA4E328CA2045.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2dfca4e328ca2045(regime);
                    bencher.iter(|| reference_2dfca4e328ca2045(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A3E15C31E5C3B1F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a3e15c31e5c3b1f8(regime);
                    bencher.iter(|| native_a3e15c31e5c3b1f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A3E15C31E5C3B1F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a3e15c31e5c3b1f8(regime);
                    bencher.iter(|| rust_a3e15c31e5c3b1f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A3E15C31E5C3B1F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a3e15c31e5c3b1f8(regime);
                    bencher.iter(|| reference_a3e15c31e5c3b1f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0462D63ED0211B09.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0462d63ed0211b09(regime);
                    bencher.iter(|| native_0462d63ed0211b09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0462D63ED0211B09.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0462d63ed0211b09(regime);
                    bencher.iter(|| rust_0462d63ed0211b09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0462D63ED0211B09.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0462d63ed0211b09(regime);
                    bencher.iter(|| reference_0462d63ed0211b09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1E10D5A09D6C7CBE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1e10d5a09d6c7cbe(regime);
                    bencher.iter(|| rust_1e10d5a09d6c7cbe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1E10D5A09D6C7CBE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1e10d5a09d6c7cbe(regime);
                    bencher.iter(|| reference_1e10d5a09d6c7cbe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3841A244DF1B90E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3841a244df1b90e2(regime);
                    bencher.iter(|| native_3841a244df1b90e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3841A244DF1B90E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3841a244df1b90e2(regime);
                    bencher.iter(|| rust_3841a244df1b90e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3841A244DF1B90E2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3841a244df1b90e2(regime);
                    bencher.iter(|| reference_3841a244df1b90e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_540722AB3B8C586D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_540722ab3b8c586d(regime);
                    bencher.iter(|| native_540722ab3b8c586d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_540722AB3B8C586D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_540722ab3b8c586d(regime);
                    bencher.iter(|| rust_540722ab3b8c586d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_540722AB3B8C586D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_540722ab3b8c586d(regime);
                    bencher.iter(|| reference_540722ab3b8c586d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_77757A7AD4F24BEA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_77757a7ad4f24bea(regime);
                    bencher.iter(|| native_77757a7ad4f24bea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_77757A7AD4F24BEA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_77757a7ad4f24bea(regime);
                    bencher.iter(|| rust_77757a7ad4f24bea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_77757A7AD4F24BEA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_77757a7ad4f24bea(regime);
                    bencher.iter(|| reference_77757a7ad4f24bea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_88C5DD7B305E2CA1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_88c5dd7b305e2ca1(regime);
                    bencher.iter(|| native_88c5dd7b305e2ca1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_88C5DD7B305E2CA1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_88c5dd7b305e2ca1(regime);
                    bencher.iter(|| rust_88c5dd7b305e2ca1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_88C5DD7B305E2CA1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_88c5dd7b305e2ca1(regime);
                    bencher.iter(|| reference_88c5dd7b305e2ca1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_31B79A1DBFBE9FDD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_31b79a1dbfbe9fdd(regime);
                    bencher.iter(|| native_31b79a1dbfbe9fdd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_31B79A1DBFBE9FDD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_31b79a1dbfbe9fdd(regime);
                    bencher.iter(|| rust_31b79a1dbfbe9fdd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_31B79A1DBFBE9FDD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_31b79a1dbfbe9fdd(regime);
                    bencher.iter(|| reference_31b79a1dbfbe9fdd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_037662B420CC8B4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_037662b420cc8b4f(regime);
                    bencher.iter(|| native_037662b420cc8b4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_037662B420CC8B4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_037662b420cc8b4f(regime);
                    bencher.iter(|| rust_037662b420cc8b4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_037662B420CC8B4F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_037662b420cc8b4f(regime);
                    bencher.iter(|| reference_037662b420cc8b4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0C01597943613274.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0c01597943613274(regime);
                    bencher.iter(|| native_0c01597943613274(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0C01597943613274.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0c01597943613274(regime);
                    bencher.iter(|| rust_0c01597943613274(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0C01597943613274.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0c01597943613274(regime);
                    bencher.iter(|| reference_0c01597943613274(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_31BECB94AA97D433.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_31becb94aa97d433(regime);
                    bencher.iter(|| rust_31becb94aa97d433(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_31BECB94AA97D433.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_31becb94aa97d433(regime);
                    bencher.iter(|| reference_31becb94aa97d433(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_182E3246B1297E89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_182e3246b1297e89(regime);
                    bencher.iter(|| rust_182e3246b1297e89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_182E3246B1297E89.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_182e3246b1297e89(regime);
                    bencher.iter(|| reference_182e3246b1297e89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_565EC5EBD9CF57AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_565ec5ebd9cf57ad(regime);
                    bencher.iter(|| rust_565ec5ebd9cf57ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_565EC5EBD9CF57AD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_565ec5ebd9cf57ad(regime);
                    bencher.iter(|| reference_565ec5ebd9cf57ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FA2A7976E833A368.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fa2a7976e833a368(regime);
                    bencher.iter(|| native_fa2a7976e833a368(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FA2A7976E833A368.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fa2a7976e833a368(regime);
                    bencher.iter(|| rust_fa2a7976e833a368(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA2A7976E833A368.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa2a7976e833a368(regime);
                    bencher.iter(|| reference_fa2a7976e833a368(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A827E1D1F6E09E92.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a827e1d1f6e09e92(regime);
                    bencher.iter(|| rust_a827e1d1f6e09e92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A827E1D1F6E09E92.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a827e1d1f6e09e92(regime);
                    bencher.iter(|| reference_a827e1d1f6e09e92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9F6620F3914D28C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9f6620f3914d28c4(regime);
                    bencher.iter(|| native_9f6620f3914d28c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9F6620F3914D28C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9f6620f3914d28c4(regime);
                    bencher.iter(|| rust_9f6620f3914d28c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9F6620F3914D28C4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9f6620f3914d28c4(regime);
                    bencher.iter(|| reference_9f6620f3914d28c4(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_D5248B00AC9B1E72 , REFERENCE_D5248B00AC9B1E72 , NATIVE_E2A8D8B9875A8ADA , RUST_E2A8D8B9875A8ADA , REFERENCE_E2A8D8B9875A8ADA , NATIVE_EC20C55249176846 , RUST_EC20C55249176846 , REFERENCE_EC20C55249176846 , NATIVE_09C54BEBD466E575 , RUST_09C54BEBD466E575 , REFERENCE_09C54BEBD466E575 , NATIVE_22A1FF0FD0FBD436 , RUST_22A1FF0FD0FBD436 , REFERENCE_22A1FF0FD0FBD436 , NATIVE_50A780CA417C74BE , RUST_50A780CA417C74BE , REFERENCE_50A780CA417C74BE , RUST_BD0DD0A9F612204E , REFERENCE_BD0DD0A9F612204E , NATIVE_2BD6552ABC986922 , RUST_2BD6552ABC986922 , REFERENCE_2BD6552ABC986922 , NATIVE_30D426377449F052 , RUST_30D426377449F052 , REFERENCE_30D426377449F052 , NATIVE_9C72E478201CE3D5 , RUST_9C72E478201CE3D5 , REFERENCE_9C72E478201CE3D5 , NATIVE_72DA861ED3EF1435 , RUST_72DA861ED3EF1435 , REFERENCE_72DA861ED3EF1435 , NATIVE_063F3E5D96B1B033 , RUST_063F3E5D96B1B033 , REFERENCE_063F3E5D96B1B033 , NATIVE_DB38F0DFAA9ADB3D , RUST_DB38F0DFAA9ADB3D , REFERENCE_DB38F0DFAA9ADB3D , NATIVE_D49166F23369E246 , RUST_D49166F23369E246 , REFERENCE_D49166F23369E246 , NATIVE_B4C96A02B34070CE , RUST_B4C96A02B34070CE , REFERENCE_B4C96A02B34070CE , NATIVE_2DFCA4E328CA2045 , RUST_2DFCA4E328CA2045 , REFERENCE_2DFCA4E328CA2045 , NATIVE_A3E15C31E5C3B1F8 , RUST_A3E15C31E5C3B1F8 , REFERENCE_A3E15C31E5C3B1F8 , NATIVE_0462D63ED0211B09 , RUST_0462D63ED0211B09 , REFERENCE_0462D63ED0211B09 , RUST_1E10D5A09D6C7CBE , REFERENCE_1E10D5A09D6C7CBE , NATIVE_3841A244DF1B90E2 , RUST_3841A244DF1B90E2 , REFERENCE_3841A244DF1B90E2 , NATIVE_540722AB3B8C586D , RUST_540722AB3B8C586D , REFERENCE_540722AB3B8C586D , NATIVE_77757A7AD4F24BEA , RUST_77757A7AD4F24BEA , REFERENCE_77757A7AD4F24BEA , NATIVE_88C5DD7B305E2CA1 , RUST_88C5DD7B305E2CA1 , REFERENCE_88C5DD7B305E2CA1 , NATIVE_31B79A1DBFBE9FDD , RUST_31B79A1DBFBE9FDD , REFERENCE_31B79A1DBFBE9FDD , NATIVE_037662B420CC8B4F , RUST_037662B420CC8B4F , REFERENCE_037662B420CC8B4F , NATIVE_0C01597943613274 , RUST_0C01597943613274 , REFERENCE_0C01597943613274 , RUST_31BECB94AA97D433 , REFERENCE_31BECB94AA97D433 , RUST_182E3246B1297E89 , REFERENCE_182E3246B1297E89 , RUST_565EC5EBD9CF57AD , REFERENCE_565EC5EBD9CF57AD , NATIVE_FA2A7976E833A368 , RUST_FA2A7976E833A368 , REFERENCE_FA2A7976E833A368 , RUST_A827E1D1F6E09E92 , REFERENCE_A827E1D1F6E09E92 , NATIVE_9F6620F3914D28C4 , RUST_9F6620F3914D28C4 , REFERENCE_9F6620F3914D28C4] , } , } ,);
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
