//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_nested_repeat_unicode_002";
regexity::regex!(
    Native0,
    "bypass\\s+(the\\s+)?(approval|authorisation|authorization|kyc)",
    dialect = Python
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "bypass\\s+(the\\s+)?(approval|authorisation|authorization|kyc)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "typedef\\s+struct\\s+(?:\\w+\\s*)?\\{(?P<body>[^}]*)\\}\\s*(?P<name>\\w+)\\s*;",
    dialect = Python
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "typedef\\s+struct\\s+(?:\\w+\\s*)?\\{(?P<body>[^}]*)\\}\\s*(?P<name>\\w+)\\s*;",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "%\\([^)]+\\)[-+ #0]*(?:\\d+|\\*)?(?:\\.(?:\\d+|\\*))?[diouxXeEfFgGcrsa]",
    dialect = Python
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "%\\([^)]+\\)[-+ #0]*(?:\\d+|\\*)?(?:\\.(?:\\d+|\\*))?[diouxXeEfFgGcrsa]",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "c:[\\w\\.\\-]+@(\\d+@)?", dialect = Python);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "c:[\\w\\.\\-]+@(\\d+@)?", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "\\[([a-zA-Z]+\\w*\\(([a-zA-Z]+\\w*=.*,\\s*)*([a-zA-Z]+\\w*=.*\\s)?\\),\\s*)*([a-zA-Z]+\\w*\\(([a-zA-Z]+\\w*=.*,\\s*)*([a-zA-Z]+\\w*=.*\\s*)?\\)\\s*)+\\]",
    dialect = Python
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "\\[([a-zA-Z]+\\w*\\(([a-zA-Z]+\\w*=.*,\\s*)*([a-zA-Z]+\\w*=.*\\s)?\\),\\s*)*([a-zA-Z]+\\w*\\(([a-zA-Z]+\\w*=.*,\\s*)*([a-zA-Z]+\\w*=.*\\s*)?\\)\\s*)+\\]",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "\n    [ \\t]*\n    (?: \\# \\S .* )?\n    \\n\n",
    dialect = Python
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "\n    [ \\t]*\n    (?: \\# \\S .* )?\n    \\n\n",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "bind\\(\\s*(?P<lang>[^,]+)(?:\\s*,\\s*name\\s*=\\s*[\"\\'](?P<name>[^\"\\']+)[\"\\']\\s*)?\\)",
    dialect = Python
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "bind\\(\\s*(?P<lang>[^,]+)(?:\\s*,\\s*name\\s*=\\s*[\"\\'](?P<name>[^\"\\']+)[\"\\']\\s*)?\\)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "ref\\(\\s*(?:['\\\"][^'\\\"]+['\\\"]\\s*,\\s*)?['\\\"]([^'\\\"]+)['\\\"]\\s*\\)",
    dialect = Python
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "ref\\(\\s*(?:['\\\"][^'\\\"]+['\\\"]\\s*,\\s*)?['\\\"]([^'\\\"]+)['\\\"]\\s*\\)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "\\*\\*Status:\\*\\*\\s*v([0-9]+(?:\\.[0-9]+)*)",
    dialect = Python
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "\\*\\*Status:\\*\\*\\s*v([0-9]+(?:\\.[0-9]+)*)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "\\[\\s*\\n\\s*((?:\\d+(?:\\.\\d+)?\\s*,\\s*)*\\d+(?:\\.\\d+)?)\\s*\\n\\s*\\]",
    dialect = Python
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "\\[\\s*\\n\\s*((?:\\d+(?:\\.\\d+)?\\s*,\\s*)*\\d+(?:\\.\\d+)?)\\s*\\n\\s*\\]",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "\n    \\s*\n    ((?P<name>\\w+)\\s*=\\s*)?\n    (?P<value>\n        True|False|\n        \\d+.\\d+|\n        \\d+.|\n        \\d+|\n        [\\w\\d_.]+|\n        [urUR]?(?P<stringval>\"[^\"]*?\"|'[^']*')\n    )\\s*,\n    ",
    dialect = Python
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "\n    \\s*\n    ((?P<name>\\w+)\\s*=\\s*)?\n    (?P<value>\n        True|False|\n        \\d+.\\d+|\n        \\d+.|\n        \\d+|\n        [\\w\\d_.]+|\n        [urUR]?(?P<stringval>\"[^\"]*?\"|'[^']*')\n    )\\s*,\n    ",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "\n    \\s*\n    (?:[a-z][a-z0-9]*[-_])?                       # ignored prefix, \"py3-\"\n    v?\n    (?P<release>\\d+(?:\\.\\d+)*)\n    (?:                                           # pre-release\n        [-_.]?\n        (?P<pre_l>alpha|beta|preview|pre|rc|a|b|c)\n        [-_.]?\n        (?P<pre_n>\\d+)?\n    )?\n    (?:                                           # post-release\n        [-_.]?\n        (?P<post_l>post|rev|r)\n        [-_.]?\n        (?P<post_n>\\d+)?\n    )?\n    (?:                                           # developmental release\n        [-_.]?\n        (?P<dev_l>dev)\n        [-_.]?\n        (?P<dev_n>\\d+)?\n    )?\n    ",
    dialect = Python
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "\n    \\s*\n    (?:[a-z][a-z0-9]*[-_])?                       # ignored prefix, \"py3-\"\n    v?\n    (?P<release>\\d+(?:\\.\\d+)*)\n    (?:                                           # pre-release\n        [-_.]?\n        (?P<pre_l>alpha|beta|preview|pre|rc|a|b|c)\n        [-_.]?\n        (?P<pre_n>\\d+)?\n    )?\n    (?:                                           # post-release\n        [-_.]?\n        (?P<post_l>post|rev|r)\n        [-_.]?\n        (?P<post_n>\\d+)?\n    )?\n    (?:                                           # developmental release\n        [-_.]?\n        (?P<dev_l>dev)\n        [-_.]?\n        (?P<dev_n>\\d+)?\n    )?\n    ",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "installer\\.build-config-settings(\\.([^.]+))?",
    dialect = Python
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "installer\\.build-config-settings(\\.([^.]+))?",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "permessage-deflate([^,]+)?", dialect = Python);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "permessage-deflate([^,]+)?", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "'(.*)?'", dialect = Python);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "'(.*)?'", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "https://(www\\.)?zan-live\\.com/([^/]+/)?live/play/(?P<ticket_id>[^/]+)/(?P<live_id>[^/]+)",
    dialect = Python
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "https://(www\\.)?zan-live\\.com/([^/]+/)?live/play/(?P<ticket_id>[^/]+)/(?P<live_id>[^/]+)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "maximum(?:\\s+allowed)?(?:\\s+value)?\\s+of\\s+(\\d+)",
    dialect = Python
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "maximum(?:\\s+allowed)?(?:\\s+value)?\\s+of\\s+(\\d+)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "maximum(?:\\s+value)?(?:\\s+for\\s+\\S+)?\\s+is\\s+(\\d+)",
    dialect = Python
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "maximum(?:\\s+value)?(?:\\s+for\\s+\\S+)?\\s+is\\s+(\\d+)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "<span(?:\\s+class=\"cr-original-review-content\")?>(.+?)</span>",
    dialect = Python
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "<span(?:\\s+class=\"cr-original-review-content\")?>(.+?)</span>",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "\n        (?:\\[(?P<prefix>[^\\]]+)\\]\\ )?\n        (?:(?P<sub_details>`?[\\w.-]+`?): )?\n        (?P<message>.+?)\n        (?:\\ \\((?P<issues>\\#\\d+(?:,\\ \\#\\d+)*)\\))?\n        ",
    dialect = Python
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "\n        (?:\\[(?P<prefix>[^\\]]+)\\]\\ )?\n        (?:(?P<sub_details>`?[\\w.-]+`?): )?\n        (?P<message>.+?)\n        (?:\\ \\((?P<issues>\\#\\d+(?:,\\ \\#\\d+)*)\\))?\n        ",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "\n    (?:\n        (?P<fill>.)?\n        (?P<align>[<>=^])\n    )?\n    (?P<sign>[-+ ]?)\n    # Alt flag forces a slash and denominator in the output, even for\n    # integer-valued Fraction objects.\n    (?P<alt>\\#)?\n    # We don't implement the zeropad flag since there's no single obvious way\n    # to interpret it.\n    (?P<minimumwidth>0|[1-9][0-9]*)?\n    (?P<thousands_sep>[,_])?\n",
    dialect = Python
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "\n    (?:\n        (?P<fill>.)?\n        (?P<align>[<>=^])\n    )?\n    (?P<sign>[-+ ]?)\n    # Alt flag forces a slash and denominator in the output, even for\n    # integer-valued Fraction objects.\n    (?P<alt>\\#)?\n    # We don't implement the zeropad flag since there's no single obvious way\n    # to interpret it.\n    (?P<minimumwidth>0|[1-9][0-9]*)?\n    (?P<thousands_sep>[,_])?\n",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "\u{1b}\\[\n    (?:\n      (?:\\d+;){0,2}\\d*m  # ANSI color code    ('m' is equivalent to '0m')\n    |\n      [012]?K            # ANSI Erase in Line ('K' is equivalent to '0K')\n    )",
    dialect = Python
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "\u{1b}\\[\n    (?:\n      (?:\\d+;){0,2}\\d*m  # ANSI color code    ('m' is equivalent to '0m')\n    |\n      [012]?K            # ANSI Erase in Line ('K' is equivalent to '0K')\n    )",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "\n    (?:\n        (?P<slash>/)                                 # a slash\n      |\n        (?P<static>[^</]+)                           # static rule data\n      |\n        (?:\n          <\n            (?:\n              (?P<converter>[a-zA-Z_][a-zA-Z0-9_]*)   # converter name\n              (?:\\((?P<arguments>.*?)\\))?             # converter arguments\n              :                                       # variable delimiter\n            )?\n            (?P<variable>[a-zA-Z_][a-zA-Z0-9_]*)      # variable name\n           >\n        )\n    )\n    ",
    dialect = Python
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "\n    (?:\n        (?P<slash>/)                                 # a slash\n      |\n        (?P<static>[^</]+)                           # static rule data\n      |\n        (?:\n          <\n            (?:\n              (?P<converter>[a-zA-Z_][a-zA-Z0-9_]*)   # converter name\n              (?:\\((?P<arguments>.*?)\\))?             # converter arguments\n              :                                       # variable delimiter\n            )?\n            (?P<variable>[a-zA-Z_][a-zA-Z0-9_]*)      # variable name\n           >\n        )\n    )\n    ",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "\n        (?i:\n            (?:bug\\s*)?fix(?:es)?(?:\n                \\s+(?:bugs?|regression(?:\\s+introduced)?)\n            )?(?:\\s+(?:in|for|from|by))?\n            |Improve\n        )\\s+([\\da-f]{40})",
    dialect = Python
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "\n        (?i:\n            (?:bug\\s*)?fix(?:es)?(?:\n                \\s+(?:bugs?|regression(?:\\s+introduced)?)\n            )?(?:\\s+(?:in|for|from|by))?\n            |Improve\n        )\\s+([\\da-f]{40})",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "\\[(?:Pasted text|Image|\\.\\.\\.Truncated text) #(\\d+)(?: \\+\\d+ lines)?(?:\\.)*\\]",
    dialect = Python
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "\\[(?:Pasted text|Image|\\.\\.\\.Truncated text) #(\\d+)(?: \\+\\d+ lines)?(?:\\.)*\\]",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "\n    (?: vi | vim | ex ) (?: [<=>]? \\d* )? :\n    .* (?: ft | filetype | syn | syntax ) = ( [^:\\s]+ )\n",
    dialect = Python
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "\n    (?: vi | vim | ex ) (?: [<=>]? \\d* )? :\n    .* (?: ft | filetype | syn | syntax ) = ( [^:\\s]+ )\n",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "(?:(\".+?\")|(?:[\\[`])?([a-z0-9_]+)(?:[\\]`])?)[\\t ]+[a-z0-9_]+(?:[\\t ]+[a-z0-9_]+)*?[\\t ]+UNIQUE",
    dialect = Python
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "(?:(\".+?\")|(?:[\\[`])?([a-z0-9_]+)(?:[\\]`])?)[\\t ]+[a-z0-9_]+(?:[\\t ]+[a-z0-9_]+)*?[\\t ]+UNIQUE",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "(:?\\w|:|\\+|-|\\.|\\[|\\]|\\\\|/)+",
    dialect = Python
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "(:?\\w|:|\\+|-|\\.|\\[|\\]|\\\\|/)+",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "(\\n?<global-img>\\n?|<row_\\d+_col_\\d+>\\n?)+",
    dialect = Python
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "(\\n?<global-img>\\n?|<row_\\d+_col_\\d+>\\n?)+",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "(?:[^\\d]*(\\d+)[^\\d]*)+", dialect = Python);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "(?:[^\\d]*(\\d+)[^\\d]*)+", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
static ENTRIES: [support::Entry; 30usize] = [
    support::Entry {
        local: 0usize,
        index: 15592usize,
        id: "b63e3c139c9f6496",
        pattern: "bypass\\s+(the\\s+)?(approval|authorisation|authorization|kyc)",
        engine: "Python re",
        url: "https://github.com/anjijava16/account_check_agentic_orchestrator/blob/82d048c80f59fd885fe496d41f28aa74b8332b60/app/security/guardrails.py#L39",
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
        index: 15014usize,
        id: "ae8b48359eabb4b6",
        pattern: "typedef\\s+struct\\s+(?:\\w+\\s*)?\\{(?P<body>[^}]*)\\}\\s*(?P<name>\\w+)\\s*;",
        engine: "Python re",
        url: "https://github.com/sp00nznet/ps3recomp/blob/8a26ba66bae110438b0378b715b43c34bf83a2a8/tools/dwarf_abi.py#L135",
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
        index: 405usize,
        id: "22a7daecb40e2afe",
        pattern: "%\\([^)]+\\)[-+ #0]*(?:\\d+|\\*)?(?:\\.(?:\\d+|\\*))?[diouxXeEfFgGcrsa]",
        engine: "Python re",
        url: "https://github.com/scrapy/scrapy/blob/eb778e639bef8a497264201f41bc61d014296820/scrapy/extensions/feedexport.py#L55",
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
        index: 15066usize,
        id: "c785dc367bee0466",
        pattern: "c:[\\w\\.\\-]+@(\\d+@)?",
        engine: "Python re",
        url: "https://github.com/mongodb/mongo/blob/a892cf58cad90c63811cb92f4f4133f5a20aa6b9/modules_poc/mod_scanner.py#L79",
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
        index: 15513usize,
        id: "1d2d362d218a8520",
        pattern: "\\[([a-zA-Z]+\\w*\\(([a-zA-Z]+\\w*=.*,\\s*)*([a-zA-Z]+\\w*=.*\\s)?\\),\\s*)*([a-zA-Z]+\\w*\\(([a-zA-Z]+\\w*=.*,\\s*)*([a-zA-Z]+\\w*=.*\\s*)?\\)\\s*)+\\]",
        engine: "Python re",
        url: "https://github.com/Ammar-Alnagar/Zeroum/blob/73d4da1b7bf02de31c5d309760dcce4c0480c3d5/vllm/tool_parsers/pythonic_tool_parser.py#L48",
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
        index: 48usize,
        id: "004897a94f4c34d2",
        pattern: "\n    [ \\t]*\n    (?: \\# \\S .* )?\n    \\n\n",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/idlelib/pyparse.py#L44",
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
        index: 13105usize,
        id: "5b2ba2bb1aec158e",
        pattern: "bind\\(\\s*(?P<lang>[^,]+)(?:\\s*,\\s*name\\s*=\\s*[\"\\'](?P<name>[^\"\\']+)[\"\\']\\s*)?\\)",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L964",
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
        index: 15326usize,
        id: "0b8fd6c508002701",
        pattern: "ref\\(\\s*(?:['\\\"][^'\\\"]+['\\\"]\\s*,\\s*)?['\\\"]([^'\\\"]+)['\\\"]\\s*\\)",
        engine: "Python re",
        url: "https://github.com/Agenticstiger/forge-cli/blob/21af04556ad9a06dae2f7d44f92b7e90edc83929/fluid_build/cli/import_workflow/dbt.py#L64",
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
        index: 15124usize,
        id: "31828af75931949b",
        pattern: "\\*\\*Status:\\*\\*\\s*v([0-9]+(?:\\.[0-9]+)*)",
        engine: "Python re",
        url: "https://github.com/robford-brookai/pulse/blob/148d467d8582d92849fff2a1c44ba03fc90ba2b3/scripts/workflow.py#L41",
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
        index: 7427usize,
        id: "421bfbfec760fca2",
        pattern: "\\[\\s*\\n\\s*((?:\\d+(?:\\.\\d+)?\\s*,\\s*)*\\d+(?:\\.\\d+)?)\\s*\\n\\s*\\]",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/benchmark_v2/framework/benchmark_runner.py#L70",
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
        index: 58usize,
        id: "217af0de0f1409d9",
        pattern: "\n    \\s*\n    ((?P<name>\\w+)\\s*=\\s*)?\n    (?P<value>\n        True|False|\n        \\d+.\\d+|\n        \\d+.|\n        \\d+|\n        [\\w\\d_.]+|\n        [urUR]?(?P<stringval>\"[^\"]*?\"|'[^']*')\n    )\\s*,\n    ",
        engine: "Python re",
        url: "https://github.com/pallets/werkzeug/blob/0005c79e09bae5f4cc2bd8ccd468d7dafe24a455/src/werkzeug/routing/rules.py#L68",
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
        index: 60usize,
        id: "62466c3f498785d5",
        pattern: "\n    \\s*\n    (?:[a-z][a-z0-9]*[-_])?                       # ignored prefix, \"py3-\"\n    v?\n    (?P<release>\\d+(?:\\.\\d+)*)\n    (?:                                           # pre-release\n        [-_.]?\n        (?P<pre_l>alpha|beta|preview|pre|rc|a|b|c)\n        [-_.]?\n        (?P<pre_n>\\d+)?\n    )?\n    (?:                                           # post-release\n        [-_.]?\n        (?P<post_l>post|rev|r)\n        [-_.]?\n        (?P<post_n>\\d+)?\n    )?\n    (?:                                           # developmental release\n        [-_.]?\n        (?P<dev_l>dev)\n        [-_.]?\n        (?P<dev_n>\\d+)?\n    )?\n    ",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/util/langhelpers.py#L2433",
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
        index: 13478usize,
        id: "038e100215c94404",
        pattern: "installer\\.build-config-settings(\\.([^.]+))?",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/console/commands/config.py#L172",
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
        index: 13635usize,
        id: "a4581877c0e71cbe",
        pattern: "permessage-deflate([^,]+)?",
        engine: "Python re",
        url: "https://github.com/aio-libs/aiohttp/blob/eb38b3cad06db0111bcfc637fae5bc6dfaa88ae9/aiohttp/_websocket/helpers.py#L75",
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
        index: 15552usize,
        id: "9273fe78b51d15c7",
        pattern: "'(.*)?'",
        engine: "Python re",
        url: "https://github.com/portabledevapps/python-portable/blob/a1ecba133eae30661d7c896c496b00172fd80fae/Lib/site-packages/pandas/tests/generic/test_finalize.py#L501",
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
        index: 15051usize,
        id: "8744984cc4ea8bf9",
        pattern: "https://(www\\.)?zan-live\\.com/([^/]+/)?live/play/(?P<ticket_id>[^/]+)/(?P<live_id>[^/]+)",
        engine: "Python re",
        url: "https://github.com/pmrowla/streamlink-plugins/blob/fba8999ee9f9178ac7fbc7913e98e527a23fa380/zan.py#L23",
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
        index: 15324usize,
        id: "5c86779cfccf1897",
        pattern: "maximum(?:\\s+allowed)?(?:\\s+value)?\\s+of\\s+(\\d+)",
        engine: "Python re",
        url: "https://github.com/m-faizan-tariq/free-claude-code-enhanced/blob/127d35320bb5d1f7df41548124dde264d73d57bc/src/free_claude_code/providers/openai_chat/output_cap.py#L34",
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
        index: 15323usize,
        id: "8fa44a413c4fd901",
        pattern: "maximum(?:\\s+value)?(?:\\s+for\\s+\\S+)?\\s+is\\s+(\\d+)",
        engine: "Python re",
        url: "https://github.com/m-faizan-tariq/free-claude-code-enhanced/blob/127d35320bb5d1f7df41548124dde264d73d57bc/src/free_claude_code/providers/openai_chat/output_cap.py#L33",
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
        index: 4463usize,
        id: "34b17480cf1e0f0f",
        pattern: "<span(?:\\s+class=\"cr-original-review-content\")?>(.+?)</span>",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/amazon.py#L161",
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
        index: 28usize,
        id: "242e8e235b99a372",
        pattern: "\n        (?:\\[(?P<prefix>[^\\]]+)\\]\\ )?\n        (?:(?P<sub_details>`?[\\w.-]+`?): )?\n        (?P<message>.+?)\n        (?:\\ \\((?P<issues>\\#\\d+(?:,\\ \\#\\d+)*)\\))?\n        ",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/devscripts/make_changelog.py#L246",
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
        index: 39usize,
        id: "1072e291e757df4c",
        pattern: "\n    (?:\n        (?P<fill>.)?\n        (?P<align>[<>=^])\n    )?\n    (?P<sign>[-+ ]?)\n    # Alt flag forces a slash and denominator in the output, even for\n    # integer-valued Fraction objects.\n    (?P<alt>\\#)?\n    # We don't implement the zeropad flag since there's no single obvious way\n    # to interpret it.\n    (?P<minimumwidth>0|[1-9][0-9]*)?\n    (?P<thousands_sep>[,_])?\n",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/fractions.py#L142",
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
        index: 79usize,
        id: "a747208911df5854",
        pattern: "\u{1b}\\[\n    (?:\n      (?:\\d+;){0,2}\\d*m  # ANSI color code    ('m' is equivalent to '0m')\n    |\n      [012]?K            # ANSI Erase in Line ('K' is equivalent to '0K')\n    )",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/_cli/util/errors.py#L24",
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
        index: 41usize,
        id: "b9174eeb2697208e",
        pattern: "\n    (?:\n        (?P<slash>/)                                 # a slash\n      |\n        (?P<static>[^</]+)                           # static rule data\n      |\n        (?:\n          <\n            (?:\n              (?P<converter>[a-zA-Z_][a-zA-Z0-9_]*)   # converter name\n              (?:\\((?P<arguments>.*?)\\))?             # converter arguments\n              :                                       # variable delimiter\n            )?\n            (?P<variable>[a-zA-Z_][a-zA-Z0-9_]*)      # variable name\n           >\n        )\n    )\n    ",
        engine: "Python re",
        url: "https://github.com/pallets/werkzeug/blob/0005c79e09bae5f4cc2bd8ccd468d7dafe24a455/src/werkzeug/routing/rules.py#L45",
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
        index: 29usize,
        id: "469c23c9d52c9d81",
        pattern: "\n        (?i:\n            (?:bug\\s*)?fix(?:es)?(?:\n                \\s+(?:bugs?|regression(?:\\s+introduced)?)\n            )?(?:\\s+(?:in|for|from|by))?\n            |Improve\n        )\\s+([\\da-f]{40})",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/devscripts/make_changelog.py#L254",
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
        index: 14989usize,
        id: "195dbe21598c7e6c",
        pattern: "\\[(?:Pasted text|Image|\\.\\.\\.Truncated text) #(\\d+)(?: \\+\\d+ lines)?(?:\\.)*\\]",
        engine: "Python re",
        url: "https://github.com/HarnessLab/claw-code-agent/blob/167571da895b2a1a9e36ecfae2876984cef65e0d/src/paste_refs.py#L27",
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
        index: 43usize,
        id: "9443c288aadcf8f1",
        pattern: "\n    (?: vi | vim | ex ) (?: [<=>]? \\d* )? :\n    .* (?: ft | filetype | syn | syntax ) = ( [^:\\s]+ )\n",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/pygments/modeline.py#L16",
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
        index: 848usize,
        id: "c757212f9d2d2344",
        pattern: "(?:(\".+?\")|(?:[\\[`])?([a-z0-9_]+)(?:[\\]`])?)[\\t ]+[a-z0-9_]+(?:[\\t ]+[a-z0-9_]+)*?[\\t ]+UNIQUE",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/dialects/sqlite/base.py#L2856",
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
        index: 760usize,
        id: "10005e6c61acc098",
        pattern: "(:?\\w|:|\\+|-|\\.|\\[|\\]|\\\\|/)+",
        engine: "Python re",
        url: "https://github.com/pytest-dev/pytest/blob/6a30f9e5764d106ce5a37e5bb706e797d46e318f/src/_pytest/mark/expression.py#L114",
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
        index: 2795usize,
        id: "5eb027c49df84b66",
        pattern: "(\\n?<global-img>\\n?|<row_\\d+_col_\\d+>\\n?)+",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/colmodernvbert/processing_colmodernvbert.py#L92",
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
        index: 15558usize,
        id: "df5a266e4df11362",
        pattern: "(?:[^\\d]*(\\d+)[^\\d]*)+",
        engine: "Python re",
        url: "https://github.com/jkang1643/GIS/blob/28f8317e8bea869da6fb56cd6e406e9d5a6506bf/venv/Lib/site-packages/pipenv/vendor/semver.py#L34",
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
];
mod measurements {
    use super::*;
    fn setup_native_b63e3c139c9f6496(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B63E3C139C9F6496,
        GROUP_NAME,
        "count_python_bypass_s_the_s_b63e3c139c9f6496"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b63e3c139c9f6496)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b63e3c139c9f6496)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b63e3c139c9f6496)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b63e3c139c9f6496)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b63e3c139c9f6496)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b63e3c139c9f6496)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b63e3c139c9f6496)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b63e3c139c9f6496)]
    #[bench::space_run(args = (8usize), setup = setup_native_b63e3c139c9f6496)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b63e3c139c9f6496)]
    #[bench::alternating(args = (10usize), setup = setup_native_b63e3c139c9f6496)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b63e3c139c9f6496)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b63e3c139c9f6496)]
    fn native_b63e3c139c9f6496(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b63e3c139c9f6496"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b63e3c139c9f6496(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B63E3C139C9F6496,
        GROUP_NAME,
        "count_rust_bypass_s_the_s_b63e3c139c9f6496"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b63e3c139c9f6496)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b63e3c139c9f6496)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b63e3c139c9f6496)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b63e3c139c9f6496)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b63e3c139c9f6496)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b63e3c139c9f6496)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b63e3c139c9f6496)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b63e3c139c9f6496)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b63e3c139c9f6496)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b63e3c139c9f6496)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b63e3c139c9f6496)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b63e3c139c9f6496)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b63e3c139c9f6496)]
    fn rust_b63e3c139c9f6496(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b63e3c139c9f6496"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b63e3c139c9f6496(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B63E3C139C9F6496,
        GROUP_NAME,
        "count_rust_bypass_s_the_s_b63e3c139c9f6496"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b63e3c139c9f6496)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b63e3c139c9f6496)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b63e3c139c9f6496)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b63e3c139c9f6496)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b63e3c139c9f6496)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b63e3c139c9f6496)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b63e3c139c9f6496)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b63e3c139c9f6496)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b63e3c139c9f6496)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b63e3c139c9f6496)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b63e3c139c9f6496)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b63e3c139c9f6496)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b63e3c139c9f6496)]
    fn reference_b63e3c139c9f6496(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b63e3c139c9f6496"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ae8b48359eabb4b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AE8B48359EABB4B6,
        GROUP_NAME,
        "count_python_typedef_s_struct_s_ae8b48359eabb4b6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ae8b48359eabb4b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ae8b48359eabb4b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ae8b48359eabb4b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ae8b48359eabb4b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ae8b48359eabb4b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ae8b48359eabb4b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ae8b48359eabb4b6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ae8b48359eabb4b6)]
    #[bench::space_run(args = (8usize), setup = setup_native_ae8b48359eabb4b6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ae8b48359eabb4b6)]
    #[bench::alternating(args = (10usize), setup = setup_native_ae8b48359eabb4b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ae8b48359eabb4b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ae8b48359eabb4b6)]
    fn native_ae8b48359eabb4b6(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ae8b48359eabb4b6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ae8b48359eabb4b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AE8B48359EABB4B6,
        GROUP_NAME,
        "count_rust_typedef_s_struct_s_ae8b48359eabb4b6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ae8b48359eabb4b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ae8b48359eabb4b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ae8b48359eabb4b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ae8b48359eabb4b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ae8b48359eabb4b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ae8b48359eabb4b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ae8b48359eabb4b6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ae8b48359eabb4b6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ae8b48359eabb4b6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ae8b48359eabb4b6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ae8b48359eabb4b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ae8b48359eabb4b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ae8b48359eabb4b6)]
    fn rust_ae8b48359eabb4b6(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ae8b48359eabb4b6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ae8b48359eabb4b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AE8B48359EABB4B6,
        GROUP_NAME,
        "count_rust_typedef_s_struct_s_ae8b48359eabb4b6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ae8b48359eabb4b6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ae8b48359eabb4b6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ae8b48359eabb4b6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ae8b48359eabb4b6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ae8b48359eabb4b6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ae8b48359eabb4b6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ae8b48359eabb4b6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ae8b48359eabb4b6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ae8b48359eabb4b6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ae8b48359eabb4b6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ae8b48359eabb4b6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ae8b48359eabb4b6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ae8b48359eabb4b6)]
    fn reference_ae8b48359eabb4b6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ae8b48359eabb4b6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_22a7daecb40e2afe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_22A7DAECB40E2AFE,
        GROUP_NAME,
        "count_rust_0_d_d_diouxxeeffggcrsa_22a7daecb40e2afe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_22a7daecb40e2afe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_22a7daecb40e2afe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_22a7daecb40e2afe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_22a7daecb40e2afe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_22a7daecb40e2afe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_22a7daecb40e2afe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_22a7daecb40e2afe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_22a7daecb40e2afe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_22a7daecb40e2afe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_22a7daecb40e2afe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_22a7daecb40e2afe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_22a7daecb40e2afe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_22a7daecb40e2afe)]
    fn rust_22a7daecb40e2afe(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_22a7daecb40e2afe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_22a7daecb40e2afe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_22A7DAECB40E2AFE,
        GROUP_NAME,
        "count_rust_0_d_d_diouxxeeffggcrsa_22a7daecb40e2afe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_22a7daecb40e2afe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_22a7daecb40e2afe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_22a7daecb40e2afe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_22a7daecb40e2afe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_22a7daecb40e2afe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_22a7daecb40e2afe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_22a7daecb40e2afe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_22a7daecb40e2afe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_22a7daecb40e2afe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_22a7daecb40e2afe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_22a7daecb40e2afe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_22a7daecb40e2afe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_22a7daecb40e2afe)]
    fn reference_22a7daecb40e2afe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_22a7daecb40e2afe"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c785dc367bee0466(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C785DC367BEE0466,
        GROUP_NAME,
        "count_python_c_w_d_c785dc367bee0466"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c785dc367bee0466)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c785dc367bee0466)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c785dc367bee0466)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c785dc367bee0466)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c785dc367bee0466)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c785dc367bee0466)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c785dc367bee0466)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c785dc367bee0466)]
    #[bench::space_run(args = (8usize), setup = setup_native_c785dc367bee0466)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c785dc367bee0466)]
    #[bench::alternating(args = (10usize), setup = setup_native_c785dc367bee0466)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c785dc367bee0466)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c785dc367bee0466)]
    fn native_c785dc367bee0466(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c785dc367bee0466"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c785dc367bee0466(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C785DC367BEE0466, GROUP_NAME, "count_rust_c_w_d_c785dc367bee0466")]
    #[bench::empty(args = (0usize), setup = setup_rust_c785dc367bee0466)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c785dc367bee0466)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c785dc367bee0466)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c785dc367bee0466)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c785dc367bee0466)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c785dc367bee0466)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c785dc367bee0466)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c785dc367bee0466)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c785dc367bee0466)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c785dc367bee0466)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c785dc367bee0466)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c785dc367bee0466)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c785dc367bee0466)]
    fn rust_c785dc367bee0466(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c785dc367bee0466"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c785dc367bee0466(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C785DC367BEE0466,
        GROUP_NAME,
        "count_rust_c_w_d_c785dc367bee0466"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c785dc367bee0466)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c785dc367bee0466)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c785dc367bee0466)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c785dc367bee0466)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c785dc367bee0466)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c785dc367bee0466)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c785dc367bee0466)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c785dc367bee0466)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c785dc367bee0466)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c785dc367bee0466)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c785dc367bee0466)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c785dc367bee0466)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c785dc367bee0466)]
    fn reference_c785dc367bee0466(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c785dc367bee0466"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1d2d362d218a8520(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1D2D362D218A8520,
        GROUP_NAME,
        "count_python_a_za_z_w_1d2d362d218a8520"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1d2d362d218a8520)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1d2d362d218a8520)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1d2d362d218a8520)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1d2d362d218a8520)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1d2d362d218a8520)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1d2d362d218a8520)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1d2d362d218a8520)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1d2d362d218a8520)]
    #[bench::space_run(args = (8usize), setup = setup_native_1d2d362d218a8520)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1d2d362d218a8520)]
    #[bench::alternating(args = (10usize), setup = setup_native_1d2d362d218a8520)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1d2d362d218a8520)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1d2d362d218a8520)]
    fn native_1d2d362d218a8520(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1d2d362d218a8520"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1d2d362d218a8520(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1D2D362D218A8520,
        GROUP_NAME,
        "count_rust_a_za_z_w_1d2d362d218a8520"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1d2d362d218a8520)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1d2d362d218a8520)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1d2d362d218a8520)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1d2d362d218a8520)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1d2d362d218a8520)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1d2d362d218a8520)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1d2d362d218a8520)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1d2d362d218a8520)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1d2d362d218a8520)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1d2d362d218a8520)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1d2d362d218a8520)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1d2d362d218a8520)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1d2d362d218a8520)]
    fn rust_1d2d362d218a8520(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1d2d362d218a8520"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1d2d362d218a8520(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1D2D362D218A8520,
        GROUP_NAME,
        "count_rust_a_za_z_w_1d2d362d218a8520"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1d2d362d218a8520)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1d2d362d218a8520)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1d2d362d218a8520)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1d2d362d218a8520)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1d2d362d218a8520)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1d2d362d218a8520)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1d2d362d218a8520)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1d2d362d218a8520)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1d2d362d218a8520)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1d2d362d218a8520)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1d2d362d218a8520)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1d2d362d218a8520)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1d2d362d218a8520)]
    fn reference_1d2d362d218a8520(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1d2d362d218a8520"
        );
        std::hint::black_box(result)
    }
    fn setup_native_004897a94f4c34d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_004897A94F4C34D2,
        GROUP_NAME,
        "count_python_t_s_n_004897a94f4c34d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_004897a94f4c34d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_004897a94f4c34d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_004897a94f4c34d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_004897a94f4c34d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_004897a94f4c34d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_004897a94f4c34d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_004897a94f4c34d2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_004897a94f4c34d2)]
    #[bench::space_run(args = (8usize), setup = setup_native_004897a94f4c34d2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_004897a94f4c34d2)]
    #[bench::alternating(args = (10usize), setup = setup_native_004897a94f4c34d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_004897a94f4c34d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_004897a94f4c34d2)]
    fn native_004897a94f4c34d2(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_004897a94f4c34d2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_004897a94f4c34d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_004897A94F4C34D2, GROUP_NAME, "count_rust_t_s_n_004897a94f4c34d2")]
    #[bench::empty(args = (0usize), setup = setup_rust_004897a94f4c34d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_004897a94f4c34d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_004897a94f4c34d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_004897a94f4c34d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_004897a94f4c34d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_004897a94f4c34d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_004897a94f4c34d2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_004897a94f4c34d2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_004897a94f4c34d2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_004897a94f4c34d2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_004897a94f4c34d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_004897a94f4c34d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_004897a94f4c34d2)]
    fn rust_004897a94f4c34d2(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_004897a94f4c34d2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_004897a94f4c34d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_004897A94F4C34D2,
        GROUP_NAME,
        "count_rust_t_s_n_004897a94f4c34d2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_004897a94f4c34d2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_004897a94f4c34d2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_004897a94f4c34d2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_004897a94f4c34d2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_004897a94f4c34d2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_004897a94f4c34d2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_004897a94f4c34d2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_004897a94f4c34d2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_004897a94f4c34d2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_004897a94f4c34d2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_004897a94f4c34d2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_004897a94f4c34d2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_004897a94f4c34d2)]
    fn reference_004897a94f4c34d2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_004897a94f4c34d2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5b2ba2bb1aec158e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5B2BA2BB1AEC158E,
        GROUP_NAME,
        "count_python_bind_s_p_lang_5b2ba2bb1aec158e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5b2ba2bb1aec158e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5b2ba2bb1aec158e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5b2ba2bb1aec158e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5b2ba2bb1aec158e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5b2ba2bb1aec158e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5b2ba2bb1aec158e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5b2ba2bb1aec158e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5b2ba2bb1aec158e)]
    #[bench::space_run(args = (8usize), setup = setup_native_5b2ba2bb1aec158e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5b2ba2bb1aec158e)]
    #[bench::alternating(args = (10usize), setup = setup_native_5b2ba2bb1aec158e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5b2ba2bb1aec158e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5b2ba2bb1aec158e)]
    fn native_5b2ba2bb1aec158e(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5b2ba2bb1aec158e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5b2ba2bb1aec158e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5B2BA2BB1AEC158E,
        GROUP_NAME,
        "count_rust_bind_s_p_lang_5b2ba2bb1aec158e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5b2ba2bb1aec158e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5b2ba2bb1aec158e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5b2ba2bb1aec158e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5b2ba2bb1aec158e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5b2ba2bb1aec158e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5b2ba2bb1aec158e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5b2ba2bb1aec158e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5b2ba2bb1aec158e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5b2ba2bb1aec158e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5b2ba2bb1aec158e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5b2ba2bb1aec158e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5b2ba2bb1aec158e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5b2ba2bb1aec158e)]
    fn rust_5b2ba2bb1aec158e(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5b2ba2bb1aec158e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5b2ba2bb1aec158e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5B2BA2BB1AEC158E,
        GROUP_NAME,
        "count_rust_bind_s_p_lang_5b2ba2bb1aec158e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5b2ba2bb1aec158e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5b2ba2bb1aec158e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5b2ba2bb1aec158e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5b2ba2bb1aec158e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5b2ba2bb1aec158e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5b2ba2bb1aec158e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5b2ba2bb1aec158e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5b2ba2bb1aec158e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5b2ba2bb1aec158e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5b2ba2bb1aec158e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5b2ba2bb1aec158e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5b2ba2bb1aec158e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5b2ba2bb1aec158e)]
    fn reference_5b2ba2bb1aec158e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5b2ba2bb1aec158e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0b8fd6c508002701(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0B8FD6C508002701,
        GROUP_NAME,
        "count_python_ref_s_s_s_0b8fd6c508002701"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0b8fd6c508002701)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0b8fd6c508002701)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0b8fd6c508002701)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0b8fd6c508002701)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0b8fd6c508002701)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0b8fd6c508002701)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0b8fd6c508002701)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0b8fd6c508002701)]
    #[bench::space_run(args = (8usize), setup = setup_native_0b8fd6c508002701)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0b8fd6c508002701)]
    #[bench::alternating(args = (10usize), setup = setup_native_0b8fd6c508002701)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0b8fd6c508002701)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0b8fd6c508002701)]
    fn native_0b8fd6c508002701(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0b8fd6c508002701"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0b8fd6c508002701(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0B8FD6C508002701,
        GROUP_NAME,
        "count_rust_ref_s_s_s_0b8fd6c508002701"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0b8fd6c508002701)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0b8fd6c508002701)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0b8fd6c508002701)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0b8fd6c508002701)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0b8fd6c508002701)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0b8fd6c508002701)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0b8fd6c508002701)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0b8fd6c508002701)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0b8fd6c508002701)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0b8fd6c508002701)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0b8fd6c508002701)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0b8fd6c508002701)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0b8fd6c508002701)]
    fn rust_0b8fd6c508002701(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0b8fd6c508002701"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0b8fd6c508002701(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0B8FD6C508002701,
        GROUP_NAME,
        "count_rust_ref_s_s_s_0b8fd6c508002701"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0b8fd6c508002701)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0b8fd6c508002701)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0b8fd6c508002701)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0b8fd6c508002701)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0b8fd6c508002701)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0b8fd6c508002701)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0b8fd6c508002701)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0b8fd6c508002701)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0b8fd6c508002701)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0b8fd6c508002701)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0b8fd6c508002701)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0b8fd6c508002701)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0b8fd6c508002701)]
    fn reference_0b8fd6c508002701(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0b8fd6c508002701"
        );
        std::hint::black_box(result)
    }
    fn setup_native_31828af75931949b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_31828AF75931949B,
        GROUP_NAME,
        "count_python_status_s_v_0_31828af75931949b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_31828af75931949b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_31828af75931949b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_31828af75931949b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_31828af75931949b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_31828af75931949b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_31828af75931949b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_31828af75931949b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_31828af75931949b)]
    #[bench::space_run(args = (8usize), setup = setup_native_31828af75931949b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_31828af75931949b)]
    #[bench::alternating(args = (10usize), setup = setup_native_31828af75931949b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_31828af75931949b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_31828af75931949b)]
    fn native_31828af75931949b(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_31828af75931949b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_31828af75931949b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_31828AF75931949B,
        GROUP_NAME,
        "count_rust_status_s_v_0_31828af75931949b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_31828af75931949b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_31828af75931949b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_31828af75931949b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_31828af75931949b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_31828af75931949b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_31828af75931949b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_31828af75931949b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_31828af75931949b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_31828af75931949b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_31828af75931949b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_31828af75931949b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_31828af75931949b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_31828af75931949b)]
    fn rust_31828af75931949b(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_31828af75931949b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_31828af75931949b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_31828AF75931949B,
        GROUP_NAME,
        "count_rust_status_s_v_0_31828af75931949b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_31828af75931949b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_31828af75931949b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_31828af75931949b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_31828af75931949b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_31828af75931949b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_31828af75931949b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_31828af75931949b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_31828af75931949b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_31828af75931949b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_31828af75931949b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_31828af75931949b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_31828af75931949b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_31828af75931949b)]
    fn reference_31828af75931949b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_31828af75931949b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_421bfbfec760fca2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_421BFBFEC760FCA2,
        GROUP_NAME,
        "count_python_s_n_s_d_421bfbfec760fca2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_421bfbfec760fca2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_421bfbfec760fca2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_421bfbfec760fca2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_421bfbfec760fca2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_421bfbfec760fca2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_421bfbfec760fca2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_421bfbfec760fca2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_421bfbfec760fca2)]
    #[bench::space_run(args = (8usize), setup = setup_native_421bfbfec760fca2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_421bfbfec760fca2)]
    #[bench::alternating(args = (10usize), setup = setup_native_421bfbfec760fca2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_421bfbfec760fca2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_421bfbfec760fca2)]
    fn native_421bfbfec760fca2(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_421bfbfec760fca2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_421bfbfec760fca2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_421BFBFEC760FCA2,
        GROUP_NAME,
        "count_rust_s_n_s_d_421bfbfec760fca2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_421bfbfec760fca2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_421bfbfec760fca2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_421bfbfec760fca2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_421bfbfec760fca2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_421bfbfec760fca2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_421bfbfec760fca2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_421bfbfec760fca2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_421bfbfec760fca2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_421bfbfec760fca2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_421bfbfec760fca2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_421bfbfec760fca2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_421bfbfec760fca2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_421bfbfec760fca2)]
    fn rust_421bfbfec760fca2(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_421bfbfec760fca2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_421bfbfec760fca2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_421BFBFEC760FCA2,
        GROUP_NAME,
        "count_rust_s_n_s_d_421bfbfec760fca2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_421bfbfec760fca2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_421bfbfec760fca2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_421bfbfec760fca2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_421bfbfec760fca2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_421bfbfec760fca2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_421bfbfec760fca2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_421bfbfec760fca2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_421bfbfec760fca2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_421bfbfec760fca2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_421bfbfec760fca2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_421bfbfec760fca2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_421bfbfec760fca2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_421bfbfec760fca2)]
    fn reference_421bfbfec760fca2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_421bfbfec760fca2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_217af0de0f1409d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_217AF0DE0F1409D9,
        GROUP_NAME,
        "count_python_s_p_name_w_217af0de0f1409d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_217af0de0f1409d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_217af0de0f1409d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_217af0de0f1409d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_217af0de0f1409d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_217af0de0f1409d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_217af0de0f1409d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_217af0de0f1409d9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_217af0de0f1409d9)]
    #[bench::space_run(args = (8usize), setup = setup_native_217af0de0f1409d9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_217af0de0f1409d9)]
    #[bench::alternating(args = (10usize), setup = setup_native_217af0de0f1409d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_217af0de0f1409d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_217af0de0f1409d9)]
    fn native_217af0de0f1409d9(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_217af0de0f1409d9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_217af0de0f1409d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_217AF0DE0F1409D9,
        GROUP_NAME,
        "count_rust_s_p_name_w_217af0de0f1409d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_217af0de0f1409d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_217af0de0f1409d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_217af0de0f1409d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_217af0de0f1409d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_217af0de0f1409d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_217af0de0f1409d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_217af0de0f1409d9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_217af0de0f1409d9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_217af0de0f1409d9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_217af0de0f1409d9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_217af0de0f1409d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_217af0de0f1409d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_217af0de0f1409d9)]
    fn rust_217af0de0f1409d9(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_217af0de0f1409d9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_217af0de0f1409d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_217AF0DE0F1409D9,
        GROUP_NAME,
        "count_rust_s_p_name_w_217af0de0f1409d9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_217af0de0f1409d9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_217af0de0f1409d9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_217af0de0f1409d9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_217af0de0f1409d9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_217af0de0f1409d9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_217af0de0f1409d9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_217af0de0f1409d9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_217af0de0f1409d9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_217af0de0f1409d9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_217af0de0f1409d9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_217af0de0f1409d9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_217af0de0f1409d9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_217af0de0f1409d9)]
    fn reference_217af0de0f1409d9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_217af0de0f1409d9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_62466c3f498785d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_62466C3F498785D5,
        GROUP_NAME,
        "count_python_s_a_z_a_62466c3f498785d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_62466c3f498785d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_62466c3f498785d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_62466c3f498785d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_62466c3f498785d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_62466c3f498785d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_62466c3f498785d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_62466c3f498785d5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_62466c3f498785d5)]
    #[bench::space_run(args = (8usize), setup = setup_native_62466c3f498785d5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_62466c3f498785d5)]
    #[bench::alternating(args = (10usize), setup = setup_native_62466c3f498785d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_62466c3f498785d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_62466c3f498785d5)]
    fn native_62466c3f498785d5(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_62466c3f498785d5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_62466c3f498785d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_62466C3F498785D5,
        GROUP_NAME,
        "count_rust_s_a_z_a_62466c3f498785d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_62466c3f498785d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_62466c3f498785d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_62466c3f498785d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_62466c3f498785d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_62466c3f498785d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_62466c3f498785d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_62466c3f498785d5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_62466c3f498785d5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_62466c3f498785d5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_62466c3f498785d5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_62466c3f498785d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_62466c3f498785d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_62466c3f498785d5)]
    fn rust_62466c3f498785d5(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_62466c3f498785d5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_62466c3f498785d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_62466C3F498785D5,
        GROUP_NAME,
        "count_rust_s_a_z_a_62466c3f498785d5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_62466c3f498785d5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_62466c3f498785d5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_62466c3f498785d5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_62466c3f498785d5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_62466c3f498785d5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_62466c3f498785d5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_62466c3f498785d5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_62466c3f498785d5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_62466c3f498785d5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_62466c3f498785d5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_62466c3f498785d5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_62466c3f498785d5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_62466c3f498785d5)]
    fn reference_62466c3f498785d5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_62466c3f498785d5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_038e100215c94404(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_038E100215C94404,
        GROUP_NAME,
        "count_rust_installer_build_config_setti_038e100215c94404"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_038e100215c94404)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_038e100215c94404)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_038e100215c94404)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_038e100215c94404)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_038e100215c94404)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_038e100215c94404)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_038e100215c94404)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_038e100215c94404)]
    #[bench::space_run(args = (8usize), setup = setup_rust_038e100215c94404)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_038e100215c94404)]
    #[bench::alternating(args = (10usize), setup = setup_rust_038e100215c94404)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_038e100215c94404)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_038e100215c94404)]
    fn rust_038e100215c94404(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_038e100215c94404"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_038e100215c94404(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_038E100215C94404,
        GROUP_NAME,
        "count_rust_installer_build_config_setti_038e100215c94404"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_038e100215c94404)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_038e100215c94404)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_038e100215c94404)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_038e100215c94404)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_038e100215c94404)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_038e100215c94404)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_038e100215c94404)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_038e100215c94404)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_038e100215c94404)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_038e100215c94404)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_038e100215c94404)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_038e100215c94404)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_038e100215c94404)]
    fn reference_038e100215c94404(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_038e100215c94404"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a4581877c0e71cbe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A4581877C0E71CBE,
        GROUP_NAME,
        "count_rust_permessage_deflate_a4581877c0e71cbe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a4581877c0e71cbe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a4581877c0e71cbe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a4581877c0e71cbe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a4581877c0e71cbe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a4581877c0e71cbe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a4581877c0e71cbe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a4581877c0e71cbe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a4581877c0e71cbe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a4581877c0e71cbe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a4581877c0e71cbe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a4581877c0e71cbe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a4581877c0e71cbe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a4581877c0e71cbe)]
    fn rust_a4581877c0e71cbe(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a4581877c0e71cbe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a4581877c0e71cbe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A4581877C0E71CBE,
        GROUP_NAME,
        "count_rust_permessage_deflate_a4581877c0e71cbe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a4581877c0e71cbe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a4581877c0e71cbe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a4581877c0e71cbe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a4581877c0e71cbe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a4581877c0e71cbe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a4581877c0e71cbe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a4581877c0e71cbe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a4581877c0e71cbe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a4581877c0e71cbe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a4581877c0e71cbe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a4581877c0e71cbe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a4581877c0e71cbe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a4581877c0e71cbe)]
    fn reference_a4581877c0e71cbe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a4581877c0e71cbe"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9273fe78b51d15c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9273FE78B51D15C7,
        GROUP_NAME,
        "count_python_pattern_9273fe78b51d15c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9273fe78b51d15c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9273fe78b51d15c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9273fe78b51d15c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9273fe78b51d15c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9273fe78b51d15c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9273fe78b51d15c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9273fe78b51d15c7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9273fe78b51d15c7)]
    #[bench::space_run(args = (8usize), setup = setup_native_9273fe78b51d15c7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9273fe78b51d15c7)]
    #[bench::alternating(args = (10usize), setup = setup_native_9273fe78b51d15c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9273fe78b51d15c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9273fe78b51d15c7)]
    fn native_9273fe78b51d15c7(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9273fe78b51d15c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9273fe78b51d15c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9273FE78B51D15C7,
        GROUP_NAME,
        "count_rust_pattern_9273fe78b51d15c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9273fe78b51d15c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9273fe78b51d15c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9273fe78b51d15c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9273fe78b51d15c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9273fe78b51d15c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9273fe78b51d15c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9273fe78b51d15c7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9273fe78b51d15c7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9273fe78b51d15c7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9273fe78b51d15c7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9273fe78b51d15c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9273fe78b51d15c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9273fe78b51d15c7)]
    fn rust_9273fe78b51d15c7(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9273fe78b51d15c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9273fe78b51d15c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9273FE78B51D15C7,
        GROUP_NAME,
        "count_rust_pattern_9273fe78b51d15c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9273fe78b51d15c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9273fe78b51d15c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9273fe78b51d15c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9273fe78b51d15c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9273fe78b51d15c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9273fe78b51d15c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9273fe78b51d15c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9273fe78b51d15c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9273fe78b51d15c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9273fe78b51d15c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9273fe78b51d15c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9273fe78b51d15c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9273fe78b51d15c7)]
    fn reference_9273fe78b51d15c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9273fe78b51d15c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8744984cc4ea8bf9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8744984CC4EA8BF9,
        GROUP_NAME,
        "count_rust_https_www_zan_live_8744984cc4ea8bf9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8744984cc4ea8bf9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8744984cc4ea8bf9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8744984cc4ea8bf9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8744984cc4ea8bf9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8744984cc4ea8bf9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8744984cc4ea8bf9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8744984cc4ea8bf9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8744984cc4ea8bf9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8744984cc4ea8bf9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8744984cc4ea8bf9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8744984cc4ea8bf9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8744984cc4ea8bf9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8744984cc4ea8bf9)]
    fn rust_8744984cc4ea8bf9(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8744984cc4ea8bf9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8744984cc4ea8bf9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8744984CC4EA8BF9,
        GROUP_NAME,
        "count_rust_https_www_zan_live_8744984cc4ea8bf9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8744984cc4ea8bf9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8744984cc4ea8bf9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8744984cc4ea8bf9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8744984cc4ea8bf9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8744984cc4ea8bf9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8744984cc4ea8bf9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8744984cc4ea8bf9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8744984cc4ea8bf9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8744984cc4ea8bf9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8744984cc4ea8bf9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8744984cc4ea8bf9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8744984cc4ea8bf9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8744984cc4ea8bf9)]
    fn reference_8744984cc4ea8bf9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8744984cc4ea8bf9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5c86779cfccf1897(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5C86779CFCCF1897,
        GROUP_NAME,
        "count_python_maximum_s_allowed_s_5c86779cfccf1897"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5c86779cfccf1897)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5c86779cfccf1897)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5c86779cfccf1897)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5c86779cfccf1897)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5c86779cfccf1897)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5c86779cfccf1897)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5c86779cfccf1897)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5c86779cfccf1897)]
    #[bench::space_run(args = (8usize), setup = setup_native_5c86779cfccf1897)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5c86779cfccf1897)]
    #[bench::alternating(args = (10usize), setup = setup_native_5c86779cfccf1897)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5c86779cfccf1897)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5c86779cfccf1897)]
    fn native_5c86779cfccf1897(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5c86779cfccf1897"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5c86779cfccf1897(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5C86779CFCCF1897,
        GROUP_NAME,
        "count_rust_maximum_s_allowed_s_5c86779cfccf1897"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5c86779cfccf1897)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5c86779cfccf1897)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5c86779cfccf1897)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5c86779cfccf1897)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5c86779cfccf1897)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5c86779cfccf1897)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5c86779cfccf1897)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5c86779cfccf1897)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5c86779cfccf1897)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5c86779cfccf1897)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5c86779cfccf1897)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5c86779cfccf1897)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5c86779cfccf1897)]
    fn rust_5c86779cfccf1897(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5c86779cfccf1897"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5c86779cfccf1897(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5C86779CFCCF1897,
        GROUP_NAME,
        "count_rust_maximum_s_allowed_s_5c86779cfccf1897"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5c86779cfccf1897)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5c86779cfccf1897)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5c86779cfccf1897)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5c86779cfccf1897)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5c86779cfccf1897)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5c86779cfccf1897)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5c86779cfccf1897)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5c86779cfccf1897)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5c86779cfccf1897)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5c86779cfccf1897)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5c86779cfccf1897)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5c86779cfccf1897)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5c86779cfccf1897)]
    fn reference_5c86779cfccf1897(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5c86779cfccf1897"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8fa44a413c4fd901(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8FA44A413C4FD901,
        GROUP_NAME,
        "count_python_maximum_s_value_s_8fa44a413c4fd901"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8fa44a413c4fd901)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8fa44a413c4fd901)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8fa44a413c4fd901)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8fa44a413c4fd901)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8fa44a413c4fd901)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8fa44a413c4fd901)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8fa44a413c4fd901)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8fa44a413c4fd901)]
    #[bench::space_run(args = (8usize), setup = setup_native_8fa44a413c4fd901)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8fa44a413c4fd901)]
    #[bench::alternating(args = (10usize), setup = setup_native_8fa44a413c4fd901)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8fa44a413c4fd901)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8fa44a413c4fd901)]
    fn native_8fa44a413c4fd901(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8fa44a413c4fd901"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8fa44a413c4fd901(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8FA44A413C4FD901,
        GROUP_NAME,
        "count_rust_maximum_s_value_s_8fa44a413c4fd901"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8fa44a413c4fd901)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8fa44a413c4fd901)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8fa44a413c4fd901)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8fa44a413c4fd901)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8fa44a413c4fd901)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8fa44a413c4fd901)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8fa44a413c4fd901)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8fa44a413c4fd901)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8fa44a413c4fd901)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8fa44a413c4fd901)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8fa44a413c4fd901)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8fa44a413c4fd901)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8fa44a413c4fd901)]
    fn rust_8fa44a413c4fd901(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8fa44a413c4fd901"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8fa44a413c4fd901(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8FA44A413C4FD901,
        GROUP_NAME,
        "count_rust_maximum_s_value_s_8fa44a413c4fd901"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8fa44a413c4fd901)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8fa44a413c4fd901)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8fa44a413c4fd901)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8fa44a413c4fd901)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8fa44a413c4fd901)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8fa44a413c4fd901)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8fa44a413c4fd901)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8fa44a413c4fd901)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8fa44a413c4fd901)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8fa44a413c4fd901)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8fa44a413c4fd901)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8fa44a413c4fd901)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8fa44a413c4fd901)]
    fn reference_8fa44a413c4fd901(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8fa44a413c4fd901"
        );
        std::hint::black_box(result)
    }
    fn setup_native_34b17480cf1e0f0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_34B17480CF1E0F0F,
        GROUP_NAME,
        "count_python_span_s_class_cr_34b17480cf1e0f0f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_34b17480cf1e0f0f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_34b17480cf1e0f0f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_34b17480cf1e0f0f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_34b17480cf1e0f0f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_34b17480cf1e0f0f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_34b17480cf1e0f0f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_34b17480cf1e0f0f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_34b17480cf1e0f0f)]
    #[bench::space_run(args = (8usize), setup = setup_native_34b17480cf1e0f0f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_34b17480cf1e0f0f)]
    #[bench::alternating(args = (10usize), setup = setup_native_34b17480cf1e0f0f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_34b17480cf1e0f0f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_34b17480cf1e0f0f)]
    fn native_34b17480cf1e0f0f(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_34b17480cf1e0f0f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_34b17480cf1e0f0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_34B17480CF1E0F0F,
        GROUP_NAME,
        "count_rust_span_s_class_cr_34b17480cf1e0f0f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_34b17480cf1e0f0f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_34b17480cf1e0f0f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_34b17480cf1e0f0f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_34b17480cf1e0f0f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_34b17480cf1e0f0f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_34b17480cf1e0f0f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_34b17480cf1e0f0f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_34b17480cf1e0f0f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_34b17480cf1e0f0f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_34b17480cf1e0f0f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_34b17480cf1e0f0f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_34b17480cf1e0f0f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_34b17480cf1e0f0f)]
    fn rust_34b17480cf1e0f0f(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_34b17480cf1e0f0f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_34b17480cf1e0f0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_34B17480CF1E0F0F,
        GROUP_NAME,
        "count_rust_span_s_class_cr_34b17480cf1e0f0f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_34b17480cf1e0f0f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_34b17480cf1e0f0f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_34b17480cf1e0f0f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_34b17480cf1e0f0f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_34b17480cf1e0f0f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_34b17480cf1e0f0f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_34b17480cf1e0f0f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_34b17480cf1e0f0f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_34b17480cf1e0f0f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_34b17480cf1e0f0f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_34b17480cf1e0f0f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_34b17480cf1e0f0f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_34b17480cf1e0f0f)]
    fn reference_34b17480cf1e0f0f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_34b17480cf1e0f0f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_242e8e235b99a372(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_242E8E235B99A372,
        GROUP_NAME,
        "count_python_p_prefix_p_sub_242e8e235b99a372"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_242e8e235b99a372)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_242e8e235b99a372)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_242e8e235b99a372)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_242e8e235b99a372)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_242e8e235b99a372)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_242e8e235b99a372)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_242e8e235b99a372)]
    #[bench::zero_run(args = (7usize), setup = setup_native_242e8e235b99a372)]
    #[bench::space_run(args = (8usize), setup = setup_native_242e8e235b99a372)]
    #[bench::newline_run(args = (9usize), setup = setup_native_242e8e235b99a372)]
    #[bench::alternating(args = (10usize), setup = setup_native_242e8e235b99a372)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_242e8e235b99a372)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_242e8e235b99a372)]
    fn native_242e8e235b99a372(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_242e8e235b99a372"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_242e8e235b99a372(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_242E8E235B99A372,
        GROUP_NAME,
        "count_rust_p_prefix_p_sub_242e8e235b99a372"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_242e8e235b99a372)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_242e8e235b99a372)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_242e8e235b99a372)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_242e8e235b99a372)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_242e8e235b99a372)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_242e8e235b99a372)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_242e8e235b99a372)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_242e8e235b99a372)]
    #[bench::space_run(args = (8usize), setup = setup_rust_242e8e235b99a372)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_242e8e235b99a372)]
    #[bench::alternating(args = (10usize), setup = setup_rust_242e8e235b99a372)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_242e8e235b99a372)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_242e8e235b99a372)]
    fn rust_242e8e235b99a372(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_242e8e235b99a372"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_242e8e235b99a372(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_242E8E235B99A372,
        GROUP_NAME,
        "count_rust_p_prefix_p_sub_242e8e235b99a372"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_242e8e235b99a372)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_242e8e235b99a372)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_242e8e235b99a372)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_242e8e235b99a372)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_242e8e235b99a372)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_242e8e235b99a372)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_242e8e235b99a372)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_242e8e235b99a372)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_242e8e235b99a372)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_242e8e235b99a372)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_242e8e235b99a372)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_242e8e235b99a372)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_242e8e235b99a372)]
    fn reference_242e8e235b99a372(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_242e8e235b99a372"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1072e291e757df4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1072E291E757DF4C,
        GROUP_NAME,
        "count_python_p_fill_p_align_1072e291e757df4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1072e291e757df4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1072e291e757df4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1072e291e757df4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1072e291e757df4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1072e291e757df4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1072e291e757df4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1072e291e757df4c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1072e291e757df4c)]
    #[bench::space_run(args = (8usize), setup = setup_native_1072e291e757df4c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1072e291e757df4c)]
    #[bench::alternating(args = (10usize), setup = setup_native_1072e291e757df4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1072e291e757df4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1072e291e757df4c)]
    fn native_1072e291e757df4c(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1072e291e757df4c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1072e291e757df4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1072E291E757DF4C,
        GROUP_NAME,
        "count_rust_p_fill_p_align_1072e291e757df4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1072e291e757df4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1072e291e757df4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1072e291e757df4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1072e291e757df4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1072e291e757df4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1072e291e757df4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1072e291e757df4c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1072e291e757df4c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1072e291e757df4c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1072e291e757df4c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1072e291e757df4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1072e291e757df4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1072e291e757df4c)]
    fn rust_1072e291e757df4c(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1072e291e757df4c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1072e291e757df4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1072E291E757DF4C,
        GROUP_NAME,
        "count_rust_p_fill_p_align_1072e291e757df4c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1072e291e757df4c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1072e291e757df4c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1072e291e757df4c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1072e291e757df4c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1072e291e757df4c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1072e291e757df4c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1072e291e757df4c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1072e291e757df4c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1072e291e757df4c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1072e291e757df4c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1072e291e757df4c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1072e291e757df4c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1072e291e757df4c)]
    fn reference_1072e291e757df4c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1072e291e757df4c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a747208911df5854(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A747208911DF5854,
        GROUP_NAME,
        "count_rust_d_0_2_d_a747208911df5854"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a747208911df5854)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a747208911df5854)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a747208911df5854)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a747208911df5854)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a747208911df5854)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a747208911df5854)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a747208911df5854)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a747208911df5854)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a747208911df5854)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a747208911df5854)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a747208911df5854)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a747208911df5854)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a747208911df5854)]
    fn rust_a747208911df5854(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a747208911df5854"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a747208911df5854(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A747208911DF5854,
        GROUP_NAME,
        "count_rust_d_0_2_d_a747208911df5854"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a747208911df5854)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a747208911df5854)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a747208911df5854)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a747208911df5854)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a747208911df5854)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a747208911df5854)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a747208911df5854)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a747208911df5854)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a747208911df5854)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a747208911df5854)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a747208911df5854)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a747208911df5854)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a747208911df5854)]
    fn reference_a747208911df5854(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a747208911df5854"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b9174eeb2697208e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B9174EEB2697208E,
        GROUP_NAME,
        "count_python_p_slash_a_slash_b9174eeb2697208e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b9174eeb2697208e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b9174eeb2697208e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b9174eeb2697208e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b9174eeb2697208e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b9174eeb2697208e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b9174eeb2697208e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b9174eeb2697208e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b9174eeb2697208e)]
    #[bench::space_run(args = (8usize), setup = setup_native_b9174eeb2697208e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b9174eeb2697208e)]
    #[bench::alternating(args = (10usize), setup = setup_native_b9174eeb2697208e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b9174eeb2697208e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b9174eeb2697208e)]
    fn native_b9174eeb2697208e(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b9174eeb2697208e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b9174eeb2697208e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B9174EEB2697208E,
        GROUP_NAME,
        "count_rust_p_slash_a_slash_b9174eeb2697208e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b9174eeb2697208e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b9174eeb2697208e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b9174eeb2697208e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b9174eeb2697208e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b9174eeb2697208e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b9174eeb2697208e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b9174eeb2697208e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b9174eeb2697208e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b9174eeb2697208e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b9174eeb2697208e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b9174eeb2697208e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b9174eeb2697208e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b9174eeb2697208e)]
    fn rust_b9174eeb2697208e(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b9174eeb2697208e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b9174eeb2697208e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B9174EEB2697208E,
        GROUP_NAME,
        "count_rust_p_slash_a_slash_b9174eeb2697208e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b9174eeb2697208e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b9174eeb2697208e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b9174eeb2697208e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b9174eeb2697208e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b9174eeb2697208e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b9174eeb2697208e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b9174eeb2697208e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b9174eeb2697208e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b9174eeb2697208e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b9174eeb2697208e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b9174eeb2697208e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b9174eeb2697208e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b9174eeb2697208e)]
    fn reference_b9174eeb2697208e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b9174eeb2697208e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_469c23c9d52c9d81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_469C23C9D52C9D81,
        GROUP_NAME,
        "count_python_i_bug_s_fix_469c23c9d52c9d81"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_469c23c9d52c9d81)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_469c23c9d52c9d81)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_469c23c9d52c9d81)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_469c23c9d52c9d81)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_469c23c9d52c9d81)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_469c23c9d52c9d81)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_469c23c9d52c9d81)]
    #[bench::zero_run(args = (7usize), setup = setup_native_469c23c9d52c9d81)]
    #[bench::space_run(args = (8usize), setup = setup_native_469c23c9d52c9d81)]
    #[bench::newline_run(args = (9usize), setup = setup_native_469c23c9d52c9d81)]
    #[bench::alternating(args = (10usize), setup = setup_native_469c23c9d52c9d81)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_469c23c9d52c9d81)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_469c23c9d52c9d81)]
    fn native_469c23c9d52c9d81(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_469c23c9d52c9d81"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_469c23c9d52c9d81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_469C23C9D52C9D81,
        GROUP_NAME,
        "count_rust_i_bug_s_fix_469c23c9d52c9d81"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_469c23c9d52c9d81)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_469c23c9d52c9d81)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_469c23c9d52c9d81)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_469c23c9d52c9d81)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_469c23c9d52c9d81)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_469c23c9d52c9d81)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_469c23c9d52c9d81)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_469c23c9d52c9d81)]
    #[bench::space_run(args = (8usize), setup = setup_rust_469c23c9d52c9d81)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_469c23c9d52c9d81)]
    #[bench::alternating(args = (10usize), setup = setup_rust_469c23c9d52c9d81)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_469c23c9d52c9d81)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_469c23c9d52c9d81)]
    fn rust_469c23c9d52c9d81(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_469c23c9d52c9d81"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_469c23c9d52c9d81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_469C23C9D52C9D81,
        GROUP_NAME,
        "count_rust_i_bug_s_fix_469c23c9d52c9d81"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_469c23c9d52c9d81)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_469c23c9d52c9d81)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_469c23c9d52c9d81)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_469c23c9d52c9d81)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_469c23c9d52c9d81)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_469c23c9d52c9d81)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_469c23c9d52c9d81)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_469c23c9d52c9d81)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_469c23c9d52c9d81)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_469c23c9d52c9d81)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_469c23c9d52c9d81)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_469c23c9d52c9d81)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_469c23c9d52c9d81)]
    fn reference_469c23c9d52c9d81(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_469c23c9d52c9d81"
        );
        std::hint::black_box(result)
    }
    fn setup_native_195dbe21598c7e6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_195DBE21598C7E6C,
        GROUP_NAME,
        "count_python_pasted_text_image_truncated_195dbe21598c7e6c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_195dbe21598c7e6c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_195dbe21598c7e6c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_195dbe21598c7e6c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_195dbe21598c7e6c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_195dbe21598c7e6c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_195dbe21598c7e6c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_195dbe21598c7e6c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_195dbe21598c7e6c)]
    #[bench::space_run(args = (8usize), setup = setup_native_195dbe21598c7e6c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_195dbe21598c7e6c)]
    #[bench::alternating(args = (10usize), setup = setup_native_195dbe21598c7e6c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_195dbe21598c7e6c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_195dbe21598c7e6c)]
    fn native_195dbe21598c7e6c(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_195dbe21598c7e6c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_195dbe21598c7e6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_195DBE21598C7E6C,
        GROUP_NAME,
        "count_rust_pasted_text_image_truncated_195dbe21598c7e6c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_195dbe21598c7e6c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_195dbe21598c7e6c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_195dbe21598c7e6c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_195dbe21598c7e6c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_195dbe21598c7e6c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_195dbe21598c7e6c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_195dbe21598c7e6c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_195dbe21598c7e6c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_195dbe21598c7e6c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_195dbe21598c7e6c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_195dbe21598c7e6c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_195dbe21598c7e6c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_195dbe21598c7e6c)]
    fn rust_195dbe21598c7e6c(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_195dbe21598c7e6c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_195dbe21598c7e6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_195DBE21598C7E6C,
        GROUP_NAME,
        "count_rust_pasted_text_image_truncated_195dbe21598c7e6c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_195dbe21598c7e6c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_195dbe21598c7e6c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_195dbe21598c7e6c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_195dbe21598c7e6c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_195dbe21598c7e6c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_195dbe21598c7e6c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_195dbe21598c7e6c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_195dbe21598c7e6c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_195dbe21598c7e6c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_195dbe21598c7e6c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_195dbe21598c7e6c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_195dbe21598c7e6c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_195dbe21598c7e6c)]
    fn reference_195dbe21598c7e6c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_195dbe21598c7e6c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9443c288aadcf8f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9443C288AADCF8F1,
        GROUP_NAME,
        "count_python_vi_vim_ex_d_9443c288aadcf8f1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9443c288aadcf8f1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9443c288aadcf8f1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9443c288aadcf8f1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9443c288aadcf8f1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9443c288aadcf8f1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9443c288aadcf8f1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9443c288aadcf8f1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9443c288aadcf8f1)]
    #[bench::space_run(args = (8usize), setup = setup_native_9443c288aadcf8f1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9443c288aadcf8f1)]
    #[bench::alternating(args = (10usize), setup = setup_native_9443c288aadcf8f1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9443c288aadcf8f1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9443c288aadcf8f1)]
    fn native_9443c288aadcf8f1(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9443c288aadcf8f1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9443c288aadcf8f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9443C288AADCF8F1,
        GROUP_NAME,
        "count_rust_vi_vim_ex_d_9443c288aadcf8f1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9443c288aadcf8f1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9443c288aadcf8f1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9443c288aadcf8f1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9443c288aadcf8f1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9443c288aadcf8f1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9443c288aadcf8f1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9443c288aadcf8f1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9443c288aadcf8f1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9443c288aadcf8f1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9443c288aadcf8f1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9443c288aadcf8f1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9443c288aadcf8f1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9443c288aadcf8f1)]
    fn rust_9443c288aadcf8f1(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9443c288aadcf8f1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9443c288aadcf8f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9443C288AADCF8F1,
        GROUP_NAME,
        "count_rust_vi_vim_ex_d_9443c288aadcf8f1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9443c288aadcf8f1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9443c288aadcf8f1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9443c288aadcf8f1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9443c288aadcf8f1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9443c288aadcf8f1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9443c288aadcf8f1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9443c288aadcf8f1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9443c288aadcf8f1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9443c288aadcf8f1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9443c288aadcf8f1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9443c288aadcf8f1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9443c288aadcf8f1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9443c288aadcf8f1)]
    fn reference_9443c288aadcf8f1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9443c288aadcf8f1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c757212f9d2d2344(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C757212F9D2D2344,
        GROUP_NAME,
        "count_python_a_z0_9_t_c757212f9d2d2344"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c757212f9d2d2344)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c757212f9d2d2344)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c757212f9d2d2344)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c757212f9d2d2344)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c757212f9d2d2344)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c757212f9d2d2344)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c757212f9d2d2344)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c757212f9d2d2344)]
    #[bench::space_run(args = (8usize), setup = setup_native_c757212f9d2d2344)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c757212f9d2d2344)]
    #[bench::alternating(args = (10usize), setup = setup_native_c757212f9d2d2344)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c757212f9d2d2344)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c757212f9d2d2344)]
    fn native_c757212f9d2d2344(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c757212f9d2d2344"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c757212f9d2d2344(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C757212F9D2D2344,
        GROUP_NAME,
        "count_rust_a_z0_9_t_c757212f9d2d2344"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c757212f9d2d2344)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c757212f9d2d2344)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c757212f9d2d2344)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c757212f9d2d2344)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c757212f9d2d2344)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c757212f9d2d2344)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c757212f9d2d2344)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c757212f9d2d2344)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c757212f9d2d2344)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c757212f9d2d2344)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c757212f9d2d2344)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c757212f9d2d2344)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c757212f9d2d2344)]
    fn rust_c757212f9d2d2344(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c757212f9d2d2344"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c757212f9d2d2344(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C757212F9D2D2344,
        GROUP_NAME,
        "count_rust_a_z0_9_t_c757212f9d2d2344"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c757212f9d2d2344)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c757212f9d2d2344)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c757212f9d2d2344)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c757212f9d2d2344)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c757212f9d2d2344)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c757212f9d2d2344)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c757212f9d2d2344)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c757212f9d2d2344)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c757212f9d2d2344)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c757212f9d2d2344)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c757212f9d2d2344)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c757212f9d2d2344)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c757212f9d2d2344)]
    fn reference_c757212f9d2d2344(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c757212f9d2d2344"
        );
        std::hint::black_box(result)
    }
    fn setup_native_10005e6c61acc098(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_10005E6C61ACC098, GROUP_NAME, "count_python_w_10005e6c61acc098")]
    #[bench::empty(args = (0usize), setup = setup_native_10005e6c61acc098)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_10005e6c61acc098)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_10005e6c61acc098)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_10005e6c61acc098)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_10005e6c61acc098)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_10005e6c61acc098)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_10005e6c61acc098)]
    #[bench::zero_run(args = (7usize), setup = setup_native_10005e6c61acc098)]
    #[bench::space_run(args = (8usize), setup = setup_native_10005e6c61acc098)]
    #[bench::newline_run(args = (9usize), setup = setup_native_10005e6c61acc098)]
    #[bench::alternating(args = (10usize), setup = setup_native_10005e6c61acc098)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_10005e6c61acc098)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_10005e6c61acc098)]
    fn native_10005e6c61acc098(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_10005e6c61acc098"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_10005e6c61acc098(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_10005E6C61ACC098, GROUP_NAME, "count_rust_w_10005e6c61acc098")]
    #[bench::empty(args = (0usize), setup = setup_rust_10005e6c61acc098)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_10005e6c61acc098)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_10005e6c61acc098)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_10005e6c61acc098)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_10005e6c61acc098)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_10005e6c61acc098)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_10005e6c61acc098)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_10005e6c61acc098)]
    #[bench::space_run(args = (8usize), setup = setup_rust_10005e6c61acc098)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_10005e6c61acc098)]
    #[bench::alternating(args = (10usize), setup = setup_rust_10005e6c61acc098)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_10005e6c61acc098)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_10005e6c61acc098)]
    fn rust_10005e6c61acc098(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_10005e6c61acc098"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_10005e6c61acc098(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_10005E6C61ACC098,
        GROUP_NAME,
        "count_rust_w_10005e6c61acc098"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_10005e6c61acc098)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_10005e6c61acc098)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_10005e6c61acc098)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_10005e6c61acc098)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_10005e6c61acc098)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_10005e6c61acc098)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_10005e6c61acc098)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_10005e6c61acc098)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_10005e6c61acc098)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_10005e6c61acc098)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_10005e6c61acc098)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_10005e6c61acc098)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_10005e6c61acc098)]
    fn reference_10005e6c61acc098(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_10005e6c61acc098"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5eb027c49df84b66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5EB027C49DF84B66,
        GROUP_NAME,
        "count_python_n_global_img_n_5eb027c49df84b66"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5eb027c49df84b66)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5eb027c49df84b66)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5eb027c49df84b66)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5eb027c49df84b66)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5eb027c49df84b66)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5eb027c49df84b66)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5eb027c49df84b66)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5eb027c49df84b66)]
    #[bench::space_run(args = (8usize), setup = setup_native_5eb027c49df84b66)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5eb027c49df84b66)]
    #[bench::alternating(args = (10usize), setup = setup_native_5eb027c49df84b66)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5eb027c49df84b66)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5eb027c49df84b66)]
    fn native_5eb027c49df84b66(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5eb027c49df84b66"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5eb027c49df84b66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5EB027C49DF84B66,
        GROUP_NAME,
        "count_rust_n_global_img_n_5eb027c49df84b66"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5eb027c49df84b66)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5eb027c49df84b66)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5eb027c49df84b66)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5eb027c49df84b66)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5eb027c49df84b66)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5eb027c49df84b66)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5eb027c49df84b66)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5eb027c49df84b66)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5eb027c49df84b66)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5eb027c49df84b66)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5eb027c49df84b66)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5eb027c49df84b66)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5eb027c49df84b66)]
    fn rust_5eb027c49df84b66(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5eb027c49df84b66"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5eb027c49df84b66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5EB027C49DF84B66,
        GROUP_NAME,
        "count_rust_n_global_img_n_5eb027c49df84b66"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5eb027c49df84b66)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5eb027c49df84b66)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5eb027c49df84b66)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5eb027c49df84b66)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5eb027c49df84b66)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5eb027c49df84b66)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5eb027c49df84b66)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5eb027c49df84b66)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5eb027c49df84b66)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5eb027c49df84b66)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5eb027c49df84b66)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5eb027c49df84b66)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5eb027c49df84b66)]
    fn reference_5eb027c49df84b66(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5eb027c49df84b66"
        );
        std::hint::black_box(result)
    }
    fn setup_native_df5a266e4df11362(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DF5A266E4DF11362,
        GROUP_NAME,
        "count_python_d_d_d_df5a266e4df11362"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_df5a266e4df11362)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_df5a266e4df11362)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_df5a266e4df11362)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_df5a266e4df11362)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_df5a266e4df11362)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_df5a266e4df11362)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_df5a266e4df11362)]
    #[bench::zero_run(args = (7usize), setup = setup_native_df5a266e4df11362)]
    #[bench::space_run(args = (8usize), setup = setup_native_df5a266e4df11362)]
    #[bench::newline_run(args = (9usize), setup = setup_native_df5a266e4df11362)]
    #[bench::alternating(args = (10usize), setup = setup_native_df5a266e4df11362)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_df5a266e4df11362)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_df5a266e4df11362)]
    fn native_df5a266e4df11362(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_df5a266e4df11362"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_df5a266e4df11362(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DF5A266E4DF11362, GROUP_NAME, "count_rust_d_d_d_df5a266e4df11362")]
    #[bench::empty(args = (0usize), setup = setup_rust_df5a266e4df11362)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_df5a266e4df11362)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_df5a266e4df11362)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_df5a266e4df11362)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_df5a266e4df11362)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_df5a266e4df11362)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_df5a266e4df11362)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_df5a266e4df11362)]
    #[bench::space_run(args = (8usize), setup = setup_rust_df5a266e4df11362)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_df5a266e4df11362)]
    #[bench::alternating(args = (10usize), setup = setup_rust_df5a266e4df11362)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_df5a266e4df11362)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_df5a266e4df11362)]
    fn rust_df5a266e4df11362(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_df5a266e4df11362"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df5a266e4df11362(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF5A266E4DF11362,
        GROUP_NAME,
        "count_rust_d_d_d_df5a266e4df11362"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df5a266e4df11362)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df5a266e4df11362)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df5a266e4df11362)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df5a266e4df11362)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df5a266e4df11362)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df5a266e4df11362)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df5a266e4df11362)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df5a266e4df11362)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df5a266e4df11362)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df5a266e4df11362)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df5a266e4df11362)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df5a266e4df11362)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df5a266e4df11362)]
    fn reference_df5a266e4df11362(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df5a266e4df11362"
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
                criterion::BenchmarkId::new(NATIVE_B63E3C139C9F6496.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b63e3c139c9f6496(regime);
                    bencher.iter(|| native_b63e3c139c9f6496(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B63E3C139C9F6496.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b63e3c139c9f6496(regime);
                    bencher.iter(|| rust_b63e3c139c9f6496(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B63E3C139C9F6496.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b63e3c139c9f6496(regime);
                    bencher.iter(|| reference_b63e3c139c9f6496(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AE8B48359EABB4B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ae8b48359eabb4b6(regime);
                    bencher.iter(|| native_ae8b48359eabb4b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AE8B48359EABB4B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ae8b48359eabb4b6(regime);
                    bencher.iter(|| rust_ae8b48359eabb4b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AE8B48359EABB4B6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ae8b48359eabb4b6(regime);
                    bencher.iter(|| reference_ae8b48359eabb4b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_22A7DAECB40E2AFE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_22a7daecb40e2afe(regime);
                    bencher.iter(|| rust_22a7daecb40e2afe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_22A7DAECB40E2AFE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_22a7daecb40e2afe(regime);
                    bencher.iter(|| reference_22a7daecb40e2afe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C785DC367BEE0466.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c785dc367bee0466(regime);
                    bencher.iter(|| native_c785dc367bee0466(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C785DC367BEE0466.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c785dc367bee0466(regime);
                    bencher.iter(|| rust_c785dc367bee0466(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C785DC367BEE0466.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c785dc367bee0466(regime);
                    bencher.iter(|| reference_c785dc367bee0466(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1D2D362D218A8520.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1d2d362d218a8520(regime);
                    bencher.iter(|| native_1d2d362d218a8520(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1D2D362D218A8520.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1d2d362d218a8520(regime);
                    bencher.iter(|| rust_1d2d362d218a8520(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1D2D362D218A8520.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1d2d362d218a8520(regime);
                    bencher.iter(|| reference_1d2d362d218a8520(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_004897A94F4C34D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_004897a94f4c34d2(regime);
                    bencher.iter(|| native_004897a94f4c34d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_004897A94F4C34D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_004897a94f4c34d2(regime);
                    bencher.iter(|| rust_004897a94f4c34d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_004897A94F4C34D2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_004897a94f4c34d2(regime);
                    bencher.iter(|| reference_004897a94f4c34d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5B2BA2BB1AEC158E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5b2ba2bb1aec158e(regime);
                    bencher.iter(|| native_5b2ba2bb1aec158e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5B2BA2BB1AEC158E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5b2ba2bb1aec158e(regime);
                    bencher.iter(|| rust_5b2ba2bb1aec158e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5B2BA2BB1AEC158E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5b2ba2bb1aec158e(regime);
                    bencher.iter(|| reference_5b2ba2bb1aec158e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0B8FD6C508002701.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0b8fd6c508002701(regime);
                    bencher.iter(|| native_0b8fd6c508002701(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0B8FD6C508002701.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0b8fd6c508002701(regime);
                    bencher.iter(|| rust_0b8fd6c508002701(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0B8FD6C508002701.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0b8fd6c508002701(regime);
                    bencher.iter(|| reference_0b8fd6c508002701(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_31828AF75931949B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_31828af75931949b(regime);
                    bencher.iter(|| native_31828af75931949b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_31828AF75931949B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_31828af75931949b(regime);
                    bencher.iter(|| rust_31828af75931949b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_31828AF75931949B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_31828af75931949b(regime);
                    bencher.iter(|| reference_31828af75931949b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_421BFBFEC760FCA2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_421bfbfec760fca2(regime);
                    bencher.iter(|| native_421bfbfec760fca2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_421BFBFEC760FCA2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_421bfbfec760fca2(regime);
                    bencher.iter(|| rust_421bfbfec760fca2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_421BFBFEC760FCA2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_421bfbfec760fca2(regime);
                    bencher.iter(|| reference_421bfbfec760fca2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_217AF0DE0F1409D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_217af0de0f1409d9(regime);
                    bencher.iter(|| native_217af0de0f1409d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_217AF0DE0F1409D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_217af0de0f1409d9(regime);
                    bencher.iter(|| rust_217af0de0f1409d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_217AF0DE0F1409D9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_217af0de0f1409d9(regime);
                    bencher.iter(|| reference_217af0de0f1409d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_62466C3F498785D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_62466c3f498785d5(regime);
                    bencher.iter(|| native_62466c3f498785d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_62466C3F498785D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_62466c3f498785d5(regime);
                    bencher.iter(|| rust_62466c3f498785d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_62466C3F498785D5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_62466c3f498785d5(regime);
                    bencher.iter(|| reference_62466c3f498785d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_038E100215C94404.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_038e100215c94404(regime);
                    bencher.iter(|| rust_038e100215c94404(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_038E100215C94404.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_038e100215c94404(regime);
                    bencher.iter(|| reference_038e100215c94404(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A4581877C0E71CBE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a4581877c0e71cbe(regime);
                    bencher.iter(|| rust_a4581877c0e71cbe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A4581877C0E71CBE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a4581877c0e71cbe(regime);
                    bencher.iter(|| reference_a4581877c0e71cbe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9273FE78B51D15C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9273fe78b51d15c7(regime);
                    bencher.iter(|| native_9273fe78b51d15c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9273FE78B51D15C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9273fe78b51d15c7(regime);
                    bencher.iter(|| rust_9273fe78b51d15c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9273FE78B51D15C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9273fe78b51d15c7(regime);
                    bencher.iter(|| reference_9273fe78b51d15c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8744984CC4EA8BF9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8744984cc4ea8bf9(regime);
                    bencher.iter(|| rust_8744984cc4ea8bf9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8744984CC4EA8BF9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8744984cc4ea8bf9(regime);
                    bencher.iter(|| reference_8744984cc4ea8bf9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5C86779CFCCF1897.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5c86779cfccf1897(regime);
                    bencher.iter(|| native_5c86779cfccf1897(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5C86779CFCCF1897.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5c86779cfccf1897(regime);
                    bencher.iter(|| rust_5c86779cfccf1897(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5C86779CFCCF1897.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5c86779cfccf1897(regime);
                    bencher.iter(|| reference_5c86779cfccf1897(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8FA44A413C4FD901.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8fa44a413c4fd901(regime);
                    bencher.iter(|| native_8fa44a413c4fd901(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8FA44A413C4FD901.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8fa44a413c4fd901(regime);
                    bencher.iter(|| rust_8fa44a413c4fd901(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8FA44A413C4FD901.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8fa44a413c4fd901(regime);
                    bencher.iter(|| reference_8fa44a413c4fd901(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_34B17480CF1E0F0F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_34b17480cf1e0f0f(regime);
                    bencher.iter(|| native_34b17480cf1e0f0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_34B17480CF1E0F0F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_34b17480cf1e0f0f(regime);
                    bencher.iter(|| rust_34b17480cf1e0f0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_34B17480CF1E0F0F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_34b17480cf1e0f0f(regime);
                    bencher.iter(|| reference_34b17480cf1e0f0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_242E8E235B99A372.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_242e8e235b99a372(regime);
                    bencher.iter(|| native_242e8e235b99a372(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_242E8E235B99A372.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_242e8e235b99a372(regime);
                    bencher.iter(|| rust_242e8e235b99a372(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_242E8E235B99A372.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_242e8e235b99a372(regime);
                    bencher.iter(|| reference_242e8e235b99a372(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1072E291E757DF4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1072e291e757df4c(regime);
                    bencher.iter(|| native_1072e291e757df4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1072E291E757DF4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1072e291e757df4c(regime);
                    bencher.iter(|| rust_1072e291e757df4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1072E291E757DF4C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1072e291e757df4c(regime);
                    bencher.iter(|| reference_1072e291e757df4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A747208911DF5854.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a747208911df5854(regime);
                    bencher.iter(|| rust_a747208911df5854(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A747208911DF5854.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a747208911df5854(regime);
                    bencher.iter(|| reference_a747208911df5854(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B9174EEB2697208E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b9174eeb2697208e(regime);
                    bencher.iter(|| native_b9174eeb2697208e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B9174EEB2697208E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b9174eeb2697208e(regime);
                    bencher.iter(|| rust_b9174eeb2697208e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B9174EEB2697208E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b9174eeb2697208e(regime);
                    bencher.iter(|| reference_b9174eeb2697208e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_469C23C9D52C9D81.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_469c23c9d52c9d81(regime);
                    bencher.iter(|| native_469c23c9d52c9d81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_469C23C9D52C9D81.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_469c23c9d52c9d81(regime);
                    bencher.iter(|| rust_469c23c9d52c9d81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_469C23C9D52C9D81.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_469c23c9d52c9d81(regime);
                    bencher.iter(|| reference_469c23c9d52c9d81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_195DBE21598C7E6C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_195dbe21598c7e6c(regime);
                    bencher.iter(|| native_195dbe21598c7e6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_195DBE21598C7E6C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_195dbe21598c7e6c(regime);
                    bencher.iter(|| rust_195dbe21598c7e6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_195DBE21598C7E6C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_195dbe21598c7e6c(regime);
                    bencher.iter(|| reference_195dbe21598c7e6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9443C288AADCF8F1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9443c288aadcf8f1(regime);
                    bencher.iter(|| native_9443c288aadcf8f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9443C288AADCF8F1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9443c288aadcf8f1(regime);
                    bencher.iter(|| rust_9443c288aadcf8f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9443C288AADCF8F1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9443c288aadcf8f1(regime);
                    bencher.iter(|| reference_9443c288aadcf8f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C757212F9D2D2344.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c757212f9d2d2344(regime);
                    bencher.iter(|| native_c757212f9d2d2344(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C757212F9D2D2344.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c757212f9d2d2344(regime);
                    bencher.iter(|| rust_c757212f9d2d2344(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C757212F9D2D2344.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c757212f9d2d2344(regime);
                    bencher.iter(|| reference_c757212f9d2d2344(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_10005E6C61ACC098.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_10005e6c61acc098(regime);
                    bencher.iter(|| native_10005e6c61acc098(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_10005E6C61ACC098.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_10005e6c61acc098(regime);
                    bencher.iter(|| rust_10005e6c61acc098(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_10005E6C61ACC098.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_10005e6c61acc098(regime);
                    bencher.iter(|| reference_10005e6c61acc098(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5EB027C49DF84B66.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5eb027c49df84b66(regime);
                    bencher.iter(|| native_5eb027c49df84b66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5EB027C49DF84B66.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5eb027c49df84b66(regime);
                    bencher.iter(|| rust_5eb027c49df84b66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5EB027C49DF84B66.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5eb027c49df84b66(regime);
                    bencher.iter(|| reference_5eb027c49df84b66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DF5A266E4DF11362.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_df5a266e4df11362(regime);
                    bencher.iter(|| native_df5a266e4df11362(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DF5A266E4DF11362.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_df5a266e4df11362(regime);
                    bencher.iter(|| rust_df5a266e4df11362(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF5A266E4DF11362.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df5a266e4df11362(regime);
                    bencher.iter(|| reference_df5a266e4df11362(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_B63E3C139C9F6496 , RUST_B63E3C139C9F6496 , REFERENCE_B63E3C139C9F6496 , NATIVE_AE8B48359EABB4B6 , RUST_AE8B48359EABB4B6 , REFERENCE_AE8B48359EABB4B6 , RUST_22A7DAECB40E2AFE , REFERENCE_22A7DAECB40E2AFE , NATIVE_C785DC367BEE0466 , RUST_C785DC367BEE0466 , REFERENCE_C785DC367BEE0466 , NATIVE_1D2D362D218A8520 , RUST_1D2D362D218A8520 , REFERENCE_1D2D362D218A8520 , NATIVE_004897A94F4C34D2 , RUST_004897A94F4C34D2 , REFERENCE_004897A94F4C34D2 , NATIVE_5B2BA2BB1AEC158E , RUST_5B2BA2BB1AEC158E , REFERENCE_5B2BA2BB1AEC158E , NATIVE_0B8FD6C508002701 , RUST_0B8FD6C508002701 , REFERENCE_0B8FD6C508002701 , NATIVE_31828AF75931949B , RUST_31828AF75931949B , REFERENCE_31828AF75931949B , NATIVE_421BFBFEC760FCA2 , RUST_421BFBFEC760FCA2 , REFERENCE_421BFBFEC760FCA2 , NATIVE_217AF0DE0F1409D9 , RUST_217AF0DE0F1409D9 , REFERENCE_217AF0DE0F1409D9 , NATIVE_62466C3F498785D5 , RUST_62466C3F498785D5 , REFERENCE_62466C3F498785D5 , RUST_038E100215C94404 , REFERENCE_038E100215C94404 , RUST_A4581877C0E71CBE , REFERENCE_A4581877C0E71CBE , NATIVE_9273FE78B51D15C7 , RUST_9273FE78B51D15C7 , REFERENCE_9273FE78B51D15C7 , RUST_8744984CC4EA8BF9 , REFERENCE_8744984CC4EA8BF9 , NATIVE_5C86779CFCCF1897 , RUST_5C86779CFCCF1897 , REFERENCE_5C86779CFCCF1897 , NATIVE_8FA44A413C4FD901 , RUST_8FA44A413C4FD901 , REFERENCE_8FA44A413C4FD901 , NATIVE_34B17480CF1E0F0F , RUST_34B17480CF1E0F0F , REFERENCE_34B17480CF1E0F0F , NATIVE_242E8E235B99A372 , RUST_242E8E235B99A372 , REFERENCE_242E8E235B99A372 , NATIVE_1072E291E757DF4C , RUST_1072E291E757DF4C , REFERENCE_1072E291E757DF4C , RUST_A747208911DF5854 , REFERENCE_A747208911DF5854 , NATIVE_B9174EEB2697208E , RUST_B9174EEB2697208E , REFERENCE_B9174EEB2697208E , NATIVE_469C23C9D52C9D81 , RUST_469C23C9D52C9D81 , REFERENCE_469C23C9D52C9D81 , NATIVE_195DBE21598C7E6C , RUST_195DBE21598C7E6C , REFERENCE_195DBE21598C7E6C , NATIVE_9443C288AADCF8F1 , RUST_9443C288AADCF8F1 , REFERENCE_9443C288AADCF8F1 , NATIVE_C757212F9D2D2344 , RUST_C757212F9D2D2344 , REFERENCE_C757212F9D2D2344 , NATIVE_10005E6C61ACC098 , RUST_10005E6C61ACC098 , REFERENCE_10005E6C61ACC098 , NATIVE_5EB027C49DF84B66 , RUST_5EB027C49DF84B66 , REFERENCE_5EB027C49DF84B66 , NATIVE_DF5A266E4DF11362 , RUST_DF5A266E4DF11362 , REFERENCE_DF5A266E4DF11362] , } , } ,);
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
