//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_nested_repeat_unicode_anchored_003";
regexity::regex!(
    Native0,
    "\\bE\\(((?:[^\\\\)]+|\\\\.)+)\\)",
    dialect = Python
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\bE\\(((?:[^\\\\)]+|\\\\.)+)\\)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "\\bRV\\(((?:[^\\\\)]+|\\\\.)+)\\)",
    dialect = Python
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\bRV\\(((?:[^\\\\)]+|\\\\.)+)\\)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "\\bO\\(((?:[^\\\\)]+|\\\\.)+)\\)",
    dialect = Python
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\bO\\(((?:[^\\\\)]+|\\\\.)+)\\)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "\\bV\\(((?:[^\\\\)]+|\\\\.)+)\\)",
    dialect = Python
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\bV\\(((?:[^\\\\)]+|\\\\.)+)\\)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "\\bsensor_write_register\\s*\\(\\s*(?:[^,]+,\\s*)?((?:0[xX])?[0-9a-fA-F]+)\\s*,\\s*((?:0[xX])?[0-9a-fA-F]+)\\s*\\)",
    dialect = Python
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "\\bsensor_write_register\\s*\\(\\s*(?:[^,]+,\\s*)?((?:0[xX])?[0-9a-fA-F]+)\\s*,\\s*((?:0[xX])?[0-9a-fA-F]+)\\s*\\)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "\\b((?:[A-Z][A-Za-z]+\\s+){1,4}[A-Z][A-Za-z]+)\\s*\\(([A-Z]{2,6})\\)|\\b([A-Z]{2,6})\\s*\\(((?:[A-Z][A-Za-z]+\\s+){1,4}[A-Z][A-Za-z]+)\\)",
    dialect = Python
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "\\b((?:[A-Z][A-Za-z]+\\s+){1,4}[A-Z][A-Za-z]+)\\s*\\(([A-Z]{2,6})\\)|\\b([A-Z]{2,6})\\s*\\(((?:[A-Z][A-Za-z]+\\s+){1,4}[A-Z][A-Za-z]+)\\)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "\\b(?:a|an|the)\\s+(?:(?:single|new|one-column|whole|entire|filtered|complete)\\s+){0,2}(?:table|column)\\b",
    dialect = Python
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "\\b(?:a|an|the)\\s+(?:(?:single|new|one-column|whole|entire|filtered|complete)\\s+){0,2}(?:table|column)\\b",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\w+(\\.\\w+)*$", dialect = Python);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\w+(\\.\\w+)*$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "(?:^| )+(-([^ =]+)(?:=([^ ]+))?|[^ ]+)",
    dialect = Python
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "(?:^| )+(-([^ =]+)(?:=([^ ]+))?|[^ ]+)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "[-]{2}((.*?_)(.*?(\\s|$)))+", dialect = Python);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "[-]{2}((.*?_)(.*?(\\s|$)))+", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "\\s*(?P<name>.+?)\\s*=\\s*(?P<module>[\\w.]+)\\s*(:\\s*(?P<attr>[\\w.]+))?\\s*(?P<extras>\\[.*\\])?\\s*$",
    dialect = Python
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "\\s*(?P<name>.+?)\\s*=\\s*(?P<module>[\\w.]+)\\s*(:\\s*(?P<attr>[\\w.]+))?\\s*(?P<extras>\\[.*\\])?\\s*$",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, ".*/credentials/all/?(\\?.*)?$", dialect = Python);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, ".*/credentials/all/?(\\?.*)?$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "(?:\\*(\\d+))?(\\*)?$", dialect = Python);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "(?:\\*(\\d+))?(\\*)?$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "-CPT-([a-z0-9]+)-\\d+M-(adamw|muon)-lr([0-9._eE+\\-]+?)(?:-exp-muonlr([0-9._eE+\\-]+))?-eval\\.json$",
    dialect = Python
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "-CPT-([a-z0-9]+)-\\d+M-(adamw|muon)-lr([0-9._eE+\\-]+?)(?:-exp-muonlr([0-9._eE+\\-]+))?-eval\\.json$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "Sparse\\[(?P<subtype>[^,]*)(, )?(?P<fill_value>.*?)?\\]$",
    dialect = Python
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "Sparse\\[(?P<subtype>[^,]*)(, )?(?P<fill_value>.*?)?\\]$",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "\n             ^(\\s*)               # any leading space\n             ([,;/%]|!!?|\\?\\??)?  # escape character or characters\n             \\s*(%{0,2}[\\w\\.\\*]*)     # function/method, possibly with leading %\n                                  # to correctly treat things like '?%magic'\n             (.*?$|$)             # rest of line\n             ",
    dialect = Python
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "\n             ^(\\s*)               # any leading space\n             ([,;/%]|!!?|\\?\\??)?  # escape character or characters\n             \\s*(%{0,2}[\\w\\.\\*]*)     # function/method, possibly with leading %\n                                  # to correctly treat things like '?%magic'\n             (.*?$|$)             # rest of line\n             ",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "\n        ^(                         # Match from the beginning of a line, either:\n\n                                   # 1. First-line prompt:\n        ((\\[nav\\]|\\[ins\\])?\\ )?    # Vi editing mode prompt, if it's there\n        In\\                        # The 'In' of the prompt, with a space\n        \\[\\d+\\]:                   # Command index, as displayed in the prompt\n        \\                          # With a mandatory trailing space\n\n        |                          # ... or ...\n\n                                   # 2. The three dots of the multiline prompt\n        \\s*                        # All leading whitespace characters\n        \\.{3,}:                    # The three (or more) dots\n        \\ ?                        # With an optional trailing space\n\n        )\n        ",
    dialect = Python
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "\n        ^(                         # Match from the beginning of a line, either:\n\n                                   # 1. First-line prompt:\n        ((\\[nav\\]|\\[ins\\])?\\ )?    # Vi editing mode prompt, if it's there\n        In\\                        # The 'In' of the prompt, with a space\n        \\[\\d+\\]:                   # Command index, as displayed in the prompt\n        \\                          # With a mandatory trailing space\n\n        |                          # ... or ...\n\n                                   # 2. The three dots of the multiline prompt\n        \\s*                        # All leading whitespace characters\n        \\.{3,}:                    # The three (or more) dots\n        \\ ?                        # With an optional trailing space\n\n        )\n        ",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "\n        ^\n        (?:(?P<scheme>\\w+)://)?  # scheme is optional\n        (?P<host>[^:/]+|\\[.+\\])  # hostname can be DNS name, IPv4, or IPv6 address.\n        (?::(?P<port>\\d+))?  #  port is optional\n        /?  #  we allow a trailing backslash, but no path\n        $\n        ",
    dialect = Python
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "\n        ^\n        (?:(?P<scheme>\\w+)://)?  # scheme is optional\n        (?P<host>[^:/]+|\\[.+\\])  # hostname can be DNS name, IPv4, or IPv6 address.\n        (?::(?P<port>\\d+))?  #  port is optional\n        /?  #  we allow a trailing backslash, but no path\n        $\n        ",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "\n            ^                   # start with...\n            (\n                \\.              # ...a single dot,\n                (\n                    \\. | [^/\\.]+  # optionally followed by\n                )?                # either a second dot or some characters\n                |\n                ~   # $HOME\n            )?      # optional match of \".\", \"..\" or \".blabla\"\n            /       # at least one \"/\" for a file path,\n            .       # and something after the \"/\"\n            ",
    dialect = Python
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "\n            ^                   # start with...\n            (\n                \\.              # ...a single dot,\n                (\n                    \\. | [^/\\.]+  # optionally followed by\n                )?                # either a second dot or some characters\n                |\n                ~   # $HOME\n            )?      # optional match of \".\", \"..\" or \".blabla\"\n            /       # at least one \"/\" for a file path,\n            .       # and something after the \"/\"\n            ",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "create table .*?\\((.*)\\)(?:\\s*,?\\s*(?:WITHOUT\\s+ROWID|STRICT))*$",
    dialect = Python
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "create table .*?\\((.*)\\)(?:\\s*,?\\s*(?:WITHOUT\\s+ROWID|STRICT))*$",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "#\\s*SCOS-(?P<type>[A-Z]+):\\s*(?:\\[(?P<code>[A-Z0-9]+)\\]\\s*)?(?P<recipe>[a-z][a-z0-9_]+):\\s*(?P<msg>.+)$",
    dialect = Python
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "#\\s*SCOS-(?P<type>[A-Z]+):\\s*(?:\\[(?P<code>[A-Z0-9]+)\\]\\s*)?(?P<recipe>[a-z][a-z0-9_]+):\\s*(?P<msg>.+)$",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "\n((?P<startsess>(?:~?\\d+/)))?\n(?P<start>\\d+)?\n((?P<sep>[\\-:])\n ((?P<endsess>(?:~?\\d+/)))?\n (?P<end>\\d*))?\n$",
    dialect = Python
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "\n((?P<startsess>(?:~?\\d+/)))?\n(?P<start>\\d+)?\n((?P<sep>[\\-:])\n ((?P<endsess>(?:~?\\d+/)))?\n (?P<end>\\d*))?\n$",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "pip(\\d+(\\.\\d+)?)?$", dialect = Python);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "pip(\\d+(\\.\\d+)?)?$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "easy_install(-\\d+\\.\\d+)?$", dialect = Python);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "easy_install(-\\d+\\.\\d+)?$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "/v1/sessions(\\?.*)?$", dialect = Python);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "/v1/sessions(\\?.*)?$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "\n(?P<start>\\d+)?\n((?P<sep>[\\-:])\n (?P<end>\\d+)?)?\n$",
    dialect = Python
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "\n(?P<start>\\d+)?\n((?P<sep>[\\-:])\n (?P<end>\\d+)?)?\n$",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "IE(_all|_\\d+)?$", dialect = Python);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "IE(_all|_\\d+)?$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "pip(?:\\d+(?:\\.\\d+)?)?(?:\\.exe)?$",
    dialect = Python
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "pip(?:\\d+(?:\\.\\d+)?)?(?:\\.exe)?$",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "python(?:\\d+(?:\\.\\d+)?)?(?:\\.exe)?$",
    dialect = Python
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "python(?:\\d+(?:\\.\\d+)?)?(?:\\.exe)?$",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "(?:^|\\n)\\s*(?:static\\s+|inline\\s+|extern\\s+|__attribute__\\s*\\([^)]*\\)\\s+)*(?:(?:const\\s+|unsigned\\s+|signed\\s+|volatile\\s+)*\\w[\\w\\s*&]*?)\\s+(\\w+)\\s*\\([^)]*\\)\\s*(?:\\{|$)",
    dialect = Python
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "(?:^|\\n)\\s*(?:static\\s+|inline\\s+|extern\\s+|__attribute__\\s*\\([^)]*\\)\\s+)*(?:(?:const\\s+|unsigned\\s+|signed\\s+|volatile\\s+)*\\w[\\w\\s*&]*?)\\s+(\\w+)\\s*\\([^)]*\\)\\s*(?:\\{|$)",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
static ENTRIES: [support::Entry; 30usize] = [
    support::Entry {
        local: 0usize,
        index: 7773usize,
        id: "372d2dbc7a2e39d5",
        pattern: "\\bE\\(((?:[^\\\\)]+|\\\\.)+)\\)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/cli/doc.py#L467",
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
        index: 7797usize,
        id: "46dfad00b098d0d8",
        pattern: "\\bRV\\(((?:[^\\\\)]+|\\\\.)+)\\)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/cli/doc.py#L468",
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
        index: 7791usize,
        id: "8fa68340b9eb5ee3",
        pattern: "\\bO\\(((?:[^\\\\)]+|\\\\.)+)\\)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/cli/doc.py#L465",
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
        index: 7814usize,
        id: "b2a6c463ccc4f2e8",
        pattern: "\\bV\\(((?:[^\\\\)]+|\\\\.)+)\\)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/cli/doc.py#L466",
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
        index: 14961usize,
        id: "84e5dc079e4c9d70",
        pattern: "\\bsensor_write_register\\s*\\(\\s*(?:[^,]+,\\s*)?((?:0[xX])?[0-9a-fA-F]+)\\s*,\\s*((?:0[xX])?[0-9a-fA-F]+)\\s*\\)",
        engine: "Python re",
        url: "https://github.com/OpenIPC/ipctool/blob/697f1adc10981b780c557f91cc04112e88cd8a7f/tools/trace_diff.py#L23",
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
        index: 15522usize,
        id: "2076026f4b63d8a5",
        pattern: "\\b((?:[A-Z][A-Za-z]+\\s+){1,4}[A-Z][A-Za-z]+)\\s*\\(([A-Z]{2,6})\\)|\\b([A-Z]{2,6})\\s*\\(((?:[A-Z][A-Za-z]+\\s+){1,4}[A-Z][A-Za-z]+)\\)",
        engine: "Python re",
        url: "https://github.com/AlexBramall/claude-code-skills/blob/e8affef3cb029267859e24c4538a78adc6f45caa/business-operations/skills/knowledge-ops/scripts/kb_ingester.py#L39",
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
        index: 15350usize,
        id: "5e00a55570299fc9",
        pattern: "\\b(?:a|an|the)\\s+(?:(?:single|new|one-column|whole|entire|filtered|complete)\\s+){0,2}(?:table|column)\\b",
        engine: "Python re",
        url: "https://github.com/CSalcedoDataBI/dax-for-agents/blob/1df40774fb1814232af16338d54612ade4b09c59/skills/dax-reference/scripts/sync_query_docs.py#L540",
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
        index: 8385usize,
        id: "c18f2846f4710072",
        pattern: "\\w+(\\.\\w+)*$",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/pkg_resources/__init__.py#L2666",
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
        index: 15076usize,
        id: "711ed2c5f385de26",
        pattern: "(?:^| )+(-([^ =]+)(?:=([^ ]+))?|[^ ]+)",
        engine: "Python re",
        url: "https://github.com/wee-slack/wee-slack/blob/aa904c24a85a50278e271fa6d4ac29838186c800/slack/commands.py#L72",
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
        index: 5438usize,
        id: "b1a44fbab198dfb3",
        pattern: "[-]{2}((.*?_)(.*?(\\s|$)))+",
        engine: "Python re",
        url: "https://github.com/mitmproxy/mitmproxy/blob/2ac5b089d953585c66026a53f678270e094e48e5/mitmproxy/utils/arg_check.py#L161",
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
        index: 8191usize,
        id: "d7422636ddda2c27",
        pattern: "\\s*(?P<name>.+?)\\s*=\\s*(?P<module>[\\w.]+)\\s*(:\\s*(?P<attr>[\\w.]+))?\\s*(?P<extras>\\[.*\\])?\\s*$",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/pkg_resources/__init__.py#L2775",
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
        index: 15276usize,
        id: "d5a57d7b9614aaa5",
        pattern: ".*/credentials/all/?(\\?.*)?$",
        engine: "Python re",
        url: "https://github.com/EliteaAI/elitea-testing-public/blob/79229aea3899056aae461ded07e4e91dc4418007/automation/tests/ui/toolkits/test_toolkit_parameterized.py#L254",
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
        index: 959usize,
        id: "a83268bfdd642a32",
        pattern: "(?:\\*(\\d+))?(\\*)?$",
        engine: "Python re",
        url: "https://github.com/pallets/werkzeug/blob/0005c79e09bae5f4cc2bd8ccd468d7dafe24a455/src/werkzeug/http.py#L540",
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
        index: 15119usize,
        id: "f1ff875a1142b640",
        pattern: "-CPT-([a-z0-9]+)-\\d+M-(adamw|muon)-lr([0-9._eE+\\-]+?)(?:-exp-muonlr([0-9._eE+\\-]+))?-eval\\.json$",
        engine: "Python re",
        url: "https://github.com/catherineli4/optimizer-study-copy/blob/a7ea2d46b2e2d97486c2dbee3761890d21a9d7af/new_utils/preprocess_cpt_evals.py#L33",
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
        index: 5169usize,
        id: "30df4604971f2bf8",
        pattern: "Sparse\\[(?P<subtype>[^,]*)(, )?(?P<fill_value>.*?)?\\]$",
        engine: "Python re",
        url: "https://github.com/pandas-dev/pandas/blob/6eba694f5d8555717aea3acca35869537ba4856b/pandas/core/dtypes/dtypes.py#L2028",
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
        index: 17usize,
        id: "a85343b7d555fa10",
        pattern: "\n             ^(\\s*)               # any leading space\n             ([,;/%]|!!?|\\?\\??)?  # escape character or characters\n             \\s*(%{0,2}[\\w\\.\\*]*)     # function/method, possibly with leading %\n                                  # to correctly treat things like '?%magic'\n             (.*?$|$)             # rest of line\n             ",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/core/splitinput.py#L32",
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
        index: 35usize,
        id: "a932cd4f6a00c02c",
        pattern: "\n        ^(                         # Match from the beginning of a line, either:\n\n                                   # 1. First-line prompt:\n        ((\\[nav\\]|\\[ins\\])?\\ )?    # Vi editing mode prompt, if it's there\n        In\\                        # The 'In' of the prompt, with a space\n        \\[\\d+\\]:                   # Command index, as displayed in the prompt\n        \\                          # With a mandatory trailing space\n\n        |                          # ... or ...\n\n                                   # 2. The three dots of the multiline prompt\n        \\s*                        # All leading whitespace characters\n        \\.{3,}:                    # The three (or more) dots\n        \\ ?                        # With an optional trailing space\n\n        )\n        ",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/core/inputtransformer2.py#L199",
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
        index: 34usize,
        id: "7f459874ec343f85",
        pattern: "\n        ^\n        (?:(?P<scheme>\\w+)://)?  # scheme is optional\n        (?P<host>[^:/]+|\\[.+\\])  # hostname can be DNS name, IPv4, or IPv6 address.\n        (?::(?P<port>\\d+))?  #  port is optional\n        /?  #  we allow a trailing backslash, but no path\n        $\n        ",
        engine: "Python re",
        url: "https://github.com/mitmproxy/mitmproxy/blob/2ac5b089d953585c66026a53f678270e094e48e5/mitmproxy/net/server_spec.py#L16",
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
        index: 27usize,
        id: "6efc13f216c590a5",
        pattern: "\n            ^                   # start with...\n            (\n                \\.              # ...a single dot,\n                (\n                    \\. | [^/\\.]+  # optionally followed by\n                )?                # either a second dot or some characters\n                |\n                ~   # $HOME\n            )?      # optional match of \".\", \"..\" or \".blabla\"\n            /       # at least one \"/\" for a file path,\n            .       # and something after the \"/\"\n            ",
        engine: "Python re",
        url: "https://github.com/scrapy/scrapy/blob/eb778e639bef8a497264201f41bc61d014296820/scrapy/utils/url.py#L60",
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
        index: 13171usize,
        id: "e30f42a4df8c4e69",
        pattern: "create table .*?\\((.*)\\)(?:\\s*,?\\s*(?:WITHOUT\\s+ROWID|STRICT))*$",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/dialects/sqlite/base.py#L2478",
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
        index: 15338usize,
        id: "0bb0bd5201b8492b",
        pattern: "#\\s*SCOS-(?P<type>[A-Z]+):\\s*(?:\\[(?P<code>[A-Z0-9]+)\\]\\s*)?(?P<recipe>[a-z][a-z0-9_]+):\\s*(?P<msg>.+)$",
        engine: "Python re",
        url: "https://github.com/Snowflake-Labs/coco-skills/blob/de7ae178ee229a82719a829176a59288b5127cfa/skills/spark-migration/snowpark-connect/scripts/assessment/recipe_resolved_panel.py#L328",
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
        index: 69usize,
        id: "bfcd18f7ce1dd57e",
        pattern: "\n((?P<startsess>(?:~?\\d+/)))?\n(?P<start>\\d+)?\n((?P<sep>[\\-:])\n ((?P<endsess>(?:~?\\d+/)))?\n (?P<end>\\d*))?\n$",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/core/history.py#L1324",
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
        index: 13642usize,
        id: "94aa374bb4c5776c",
        pattern: "pip(\\d+(\\.\\d+)?)?$",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_internal/operations/install/wheel.py#L319",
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
        index: 13224usize,
        id: "8744ead23ce5fad0",
        pattern: "easy_install(-\\d+\\.\\d+)?$",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_internal/operations/install/wheel.py#L332",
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
        index: 15386usize,
        id: "9cf7a5a36dc6739e",
        pattern: "/v1/sessions(\\?.*)?$",
        engine: "Python re",
        url: "https://github.com/omnigent-ai/omnigent/blob/5d08cb58afe708445aaf295456b46be5a2587b97/tests/e2e_ui/chat/test_agent_picker_version.py#L33",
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
        index: 73usize,
        id: "b62abc4a9bcc801d",
        pattern: "\n(?P<start>\\d+)?\n((?P<sep>[\\-:])\n (?P<end>\\d+)?)?\n$",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/core/magics/code.py#L57",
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
        index: 4899usize,
        id: "2c9350ed6b8a1efb",
        pattern: "IE(_all|_\\d+)?$",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/devscripts/run_tests.py#L13",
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
        index: 13641usize,
        id: "013b0471a34550cf",
        pattern: "pip(?:\\d+(?:\\.\\d+)?)?(?:\\.exe)?$",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/utils/env/base_env.py#L151",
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
        index: 13673usize,
        id: "b0ac873c4aa215ac",
        pattern: "python(?:\\d+(?:\\.\\d+)?)?(?:\\.exe)?$",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/utils/env/base_env.py#L138",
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
        index: 15527usize,
        id: "a37a7e6f36b57b9c",
        pattern: "(?:^|\\n)\\s*(?:static\\s+|inline\\s+|extern\\s+|__attribute__\\s*\\([^)]*\\)\\s+)*(?:(?:const\\s+|unsigned\\s+|signed\\s+|volatile\\s+)*\\w[\\w\\s*&]*?)\\s+(\\w+)\\s*\\([^)]*\\)\\s*(?:\\{|$)",
        engine: "Python re",
        url: "https://github.com/TheWatcher01/skills/blob/160fa951b7992a842956144b96daf753712e64aa/.claude/skills/zeroize-audit/tools/generate_poc.py#L164",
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
    fn setup_native_372d2dbc7a2e39d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_372D2DBC7A2E39D5,
        GROUP_NAME,
        "count_python_be_372d2dbc7a2e39d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_372d2dbc7a2e39d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_372d2dbc7a2e39d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_372d2dbc7a2e39d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_372d2dbc7a2e39d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_372d2dbc7a2e39d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_372d2dbc7a2e39d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_372d2dbc7a2e39d5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_372d2dbc7a2e39d5)]
    #[bench::space_run(args = (8usize), setup = setup_native_372d2dbc7a2e39d5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_372d2dbc7a2e39d5)]
    #[bench::alternating(args = (10usize), setup = setup_native_372d2dbc7a2e39d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_372d2dbc7a2e39d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_372d2dbc7a2e39d5)]
    fn native_372d2dbc7a2e39d5(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_372d2dbc7a2e39d5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_372d2dbc7a2e39d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_372D2DBC7A2E39D5, GROUP_NAME, "count_rust_be_372d2dbc7a2e39d5")]
    #[bench::empty(args = (0usize), setup = setup_rust_372d2dbc7a2e39d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_372d2dbc7a2e39d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_372d2dbc7a2e39d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_372d2dbc7a2e39d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_372d2dbc7a2e39d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_372d2dbc7a2e39d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_372d2dbc7a2e39d5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_372d2dbc7a2e39d5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_372d2dbc7a2e39d5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_372d2dbc7a2e39d5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_372d2dbc7a2e39d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_372d2dbc7a2e39d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_372d2dbc7a2e39d5)]
    fn rust_372d2dbc7a2e39d5(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_372d2dbc7a2e39d5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_372d2dbc7a2e39d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_372D2DBC7A2E39D5,
        GROUP_NAME,
        "count_rust_be_372d2dbc7a2e39d5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_372d2dbc7a2e39d5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_372d2dbc7a2e39d5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_372d2dbc7a2e39d5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_372d2dbc7a2e39d5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_372d2dbc7a2e39d5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_372d2dbc7a2e39d5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_372d2dbc7a2e39d5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_372d2dbc7a2e39d5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_372d2dbc7a2e39d5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_372d2dbc7a2e39d5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_372d2dbc7a2e39d5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_372d2dbc7a2e39d5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_372d2dbc7a2e39d5)]
    fn reference_372d2dbc7a2e39d5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_372d2dbc7a2e39d5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_46dfad00b098d0d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_46DFAD00B098D0D8,
        GROUP_NAME,
        "count_python_brv_46dfad00b098d0d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_46dfad00b098d0d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_46dfad00b098d0d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_46dfad00b098d0d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_46dfad00b098d0d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_46dfad00b098d0d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_46dfad00b098d0d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_46dfad00b098d0d8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_46dfad00b098d0d8)]
    #[bench::space_run(args = (8usize), setup = setup_native_46dfad00b098d0d8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_46dfad00b098d0d8)]
    #[bench::alternating(args = (10usize), setup = setup_native_46dfad00b098d0d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_46dfad00b098d0d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_46dfad00b098d0d8)]
    fn native_46dfad00b098d0d8(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_46dfad00b098d0d8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_46dfad00b098d0d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_46DFAD00B098D0D8, GROUP_NAME, "count_rust_brv_46dfad00b098d0d8")]
    #[bench::empty(args = (0usize), setup = setup_rust_46dfad00b098d0d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_46dfad00b098d0d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_46dfad00b098d0d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_46dfad00b098d0d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_46dfad00b098d0d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_46dfad00b098d0d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_46dfad00b098d0d8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_46dfad00b098d0d8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_46dfad00b098d0d8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_46dfad00b098d0d8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_46dfad00b098d0d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_46dfad00b098d0d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_46dfad00b098d0d8)]
    fn rust_46dfad00b098d0d8(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_46dfad00b098d0d8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_46dfad00b098d0d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_46DFAD00B098D0D8,
        GROUP_NAME,
        "count_rust_brv_46dfad00b098d0d8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_46dfad00b098d0d8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_46dfad00b098d0d8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_46dfad00b098d0d8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_46dfad00b098d0d8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_46dfad00b098d0d8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_46dfad00b098d0d8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_46dfad00b098d0d8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_46dfad00b098d0d8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_46dfad00b098d0d8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_46dfad00b098d0d8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_46dfad00b098d0d8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_46dfad00b098d0d8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_46dfad00b098d0d8)]
    fn reference_46dfad00b098d0d8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_46dfad00b098d0d8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8fa68340b9eb5ee3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8FA68340B9EB5EE3,
        GROUP_NAME,
        "count_python_bo_8fa68340b9eb5ee3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8fa68340b9eb5ee3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8fa68340b9eb5ee3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8fa68340b9eb5ee3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8fa68340b9eb5ee3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8fa68340b9eb5ee3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8fa68340b9eb5ee3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8fa68340b9eb5ee3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8fa68340b9eb5ee3)]
    #[bench::space_run(args = (8usize), setup = setup_native_8fa68340b9eb5ee3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8fa68340b9eb5ee3)]
    #[bench::alternating(args = (10usize), setup = setup_native_8fa68340b9eb5ee3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8fa68340b9eb5ee3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8fa68340b9eb5ee3)]
    fn native_8fa68340b9eb5ee3(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8fa68340b9eb5ee3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8fa68340b9eb5ee3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8FA68340B9EB5EE3, GROUP_NAME, "count_rust_bo_8fa68340b9eb5ee3")]
    #[bench::empty(args = (0usize), setup = setup_rust_8fa68340b9eb5ee3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8fa68340b9eb5ee3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8fa68340b9eb5ee3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8fa68340b9eb5ee3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8fa68340b9eb5ee3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8fa68340b9eb5ee3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8fa68340b9eb5ee3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8fa68340b9eb5ee3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8fa68340b9eb5ee3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8fa68340b9eb5ee3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8fa68340b9eb5ee3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8fa68340b9eb5ee3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8fa68340b9eb5ee3)]
    fn rust_8fa68340b9eb5ee3(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8fa68340b9eb5ee3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8fa68340b9eb5ee3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8FA68340B9EB5EE3,
        GROUP_NAME,
        "count_rust_bo_8fa68340b9eb5ee3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8fa68340b9eb5ee3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8fa68340b9eb5ee3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8fa68340b9eb5ee3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8fa68340b9eb5ee3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8fa68340b9eb5ee3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8fa68340b9eb5ee3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8fa68340b9eb5ee3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8fa68340b9eb5ee3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8fa68340b9eb5ee3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8fa68340b9eb5ee3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8fa68340b9eb5ee3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8fa68340b9eb5ee3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8fa68340b9eb5ee3)]
    fn reference_8fa68340b9eb5ee3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8fa68340b9eb5ee3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b2a6c463ccc4f2e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B2A6C463CCC4F2E8,
        GROUP_NAME,
        "count_python_bv_b2a6c463ccc4f2e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b2a6c463ccc4f2e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b2a6c463ccc4f2e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b2a6c463ccc4f2e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b2a6c463ccc4f2e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b2a6c463ccc4f2e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b2a6c463ccc4f2e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b2a6c463ccc4f2e8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b2a6c463ccc4f2e8)]
    #[bench::space_run(args = (8usize), setup = setup_native_b2a6c463ccc4f2e8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b2a6c463ccc4f2e8)]
    #[bench::alternating(args = (10usize), setup = setup_native_b2a6c463ccc4f2e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b2a6c463ccc4f2e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b2a6c463ccc4f2e8)]
    fn native_b2a6c463ccc4f2e8(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b2a6c463ccc4f2e8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b2a6c463ccc4f2e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B2A6C463CCC4F2E8, GROUP_NAME, "count_rust_bv_b2a6c463ccc4f2e8")]
    #[bench::empty(args = (0usize), setup = setup_rust_b2a6c463ccc4f2e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b2a6c463ccc4f2e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b2a6c463ccc4f2e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b2a6c463ccc4f2e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b2a6c463ccc4f2e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b2a6c463ccc4f2e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b2a6c463ccc4f2e8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b2a6c463ccc4f2e8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b2a6c463ccc4f2e8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b2a6c463ccc4f2e8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b2a6c463ccc4f2e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b2a6c463ccc4f2e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b2a6c463ccc4f2e8)]
    fn rust_b2a6c463ccc4f2e8(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b2a6c463ccc4f2e8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b2a6c463ccc4f2e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B2A6C463CCC4F2E8,
        GROUP_NAME,
        "count_rust_bv_b2a6c463ccc4f2e8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b2a6c463ccc4f2e8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b2a6c463ccc4f2e8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b2a6c463ccc4f2e8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b2a6c463ccc4f2e8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b2a6c463ccc4f2e8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b2a6c463ccc4f2e8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b2a6c463ccc4f2e8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b2a6c463ccc4f2e8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b2a6c463ccc4f2e8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b2a6c463ccc4f2e8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b2a6c463ccc4f2e8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b2a6c463ccc4f2e8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b2a6c463ccc4f2e8)]
    fn reference_b2a6c463ccc4f2e8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b2a6c463ccc4f2e8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_84e5dc079e4c9d70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_84E5DC079E4C9D70,
        GROUP_NAME,
        "count_python_bsensor_write_register_s_84e5dc079e4c9d70"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_84e5dc079e4c9d70)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_84e5dc079e4c9d70)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_84e5dc079e4c9d70)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_84e5dc079e4c9d70)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_84e5dc079e4c9d70)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_84e5dc079e4c9d70)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_84e5dc079e4c9d70)]
    #[bench::zero_run(args = (7usize), setup = setup_native_84e5dc079e4c9d70)]
    #[bench::space_run(args = (8usize), setup = setup_native_84e5dc079e4c9d70)]
    #[bench::newline_run(args = (9usize), setup = setup_native_84e5dc079e4c9d70)]
    #[bench::alternating(args = (10usize), setup = setup_native_84e5dc079e4c9d70)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_84e5dc079e4c9d70)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_84e5dc079e4c9d70)]
    fn native_84e5dc079e4c9d70(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_84e5dc079e4c9d70"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_84e5dc079e4c9d70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_84E5DC079E4C9D70,
        GROUP_NAME,
        "count_rust_bsensor_write_register_s_84e5dc079e4c9d70"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_84e5dc079e4c9d70)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_84e5dc079e4c9d70)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_84e5dc079e4c9d70)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_84e5dc079e4c9d70)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_84e5dc079e4c9d70)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_84e5dc079e4c9d70)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_84e5dc079e4c9d70)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_84e5dc079e4c9d70)]
    #[bench::space_run(args = (8usize), setup = setup_rust_84e5dc079e4c9d70)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_84e5dc079e4c9d70)]
    #[bench::alternating(args = (10usize), setup = setup_rust_84e5dc079e4c9d70)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_84e5dc079e4c9d70)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_84e5dc079e4c9d70)]
    fn rust_84e5dc079e4c9d70(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_84e5dc079e4c9d70"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_84e5dc079e4c9d70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_84E5DC079E4C9D70,
        GROUP_NAME,
        "count_rust_bsensor_write_register_s_84e5dc079e4c9d70"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_84e5dc079e4c9d70)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_84e5dc079e4c9d70)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_84e5dc079e4c9d70)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_84e5dc079e4c9d70)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_84e5dc079e4c9d70)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_84e5dc079e4c9d70)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_84e5dc079e4c9d70)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_84e5dc079e4c9d70)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_84e5dc079e4c9d70)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_84e5dc079e4c9d70)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_84e5dc079e4c9d70)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_84e5dc079e4c9d70)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_84e5dc079e4c9d70)]
    fn reference_84e5dc079e4c9d70(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_84e5dc079e4c9d70"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2076026f4b63d8a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2076026F4B63D8A5,
        GROUP_NAME,
        "count_python_b_a_z_a_2076026f4b63d8a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2076026f4b63d8a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2076026f4b63d8a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2076026f4b63d8a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2076026f4b63d8a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2076026f4b63d8a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2076026f4b63d8a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2076026f4b63d8a5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2076026f4b63d8a5)]
    #[bench::space_run(args = (8usize), setup = setup_native_2076026f4b63d8a5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2076026f4b63d8a5)]
    #[bench::alternating(args = (10usize), setup = setup_native_2076026f4b63d8a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2076026f4b63d8a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2076026f4b63d8a5)]
    fn native_2076026f4b63d8a5(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2076026f4b63d8a5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2076026f4b63d8a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2076026F4B63D8A5,
        GROUP_NAME,
        "count_rust_b_a_z_a_2076026f4b63d8a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2076026f4b63d8a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2076026f4b63d8a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2076026f4b63d8a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2076026f4b63d8a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2076026f4b63d8a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2076026f4b63d8a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2076026f4b63d8a5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2076026f4b63d8a5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2076026f4b63d8a5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2076026f4b63d8a5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2076026f4b63d8a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2076026f4b63d8a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2076026f4b63d8a5)]
    fn rust_2076026f4b63d8a5(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2076026f4b63d8a5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2076026f4b63d8a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2076026F4B63D8A5,
        GROUP_NAME,
        "count_rust_b_a_z_a_2076026f4b63d8a5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2076026f4b63d8a5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2076026f4b63d8a5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2076026f4b63d8a5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2076026f4b63d8a5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2076026f4b63d8a5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2076026f4b63d8a5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2076026f4b63d8a5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2076026f4b63d8a5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2076026f4b63d8a5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2076026f4b63d8a5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2076026f4b63d8a5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2076026f4b63d8a5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2076026f4b63d8a5)]
    fn reference_2076026f4b63d8a5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2076026f4b63d8a5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5e00a55570299fc9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5E00A55570299FC9,
        GROUP_NAME,
        "count_python_b_a_an_the_5e00a55570299fc9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5e00a55570299fc9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5e00a55570299fc9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5e00a55570299fc9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5e00a55570299fc9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5e00a55570299fc9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5e00a55570299fc9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5e00a55570299fc9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5e00a55570299fc9)]
    #[bench::space_run(args = (8usize), setup = setup_native_5e00a55570299fc9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5e00a55570299fc9)]
    #[bench::alternating(args = (10usize), setup = setup_native_5e00a55570299fc9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5e00a55570299fc9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5e00a55570299fc9)]
    fn native_5e00a55570299fc9(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5e00a55570299fc9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5e00a55570299fc9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5E00A55570299FC9,
        GROUP_NAME,
        "count_rust_b_a_an_the_5e00a55570299fc9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5e00a55570299fc9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5e00a55570299fc9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5e00a55570299fc9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5e00a55570299fc9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5e00a55570299fc9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5e00a55570299fc9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5e00a55570299fc9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5e00a55570299fc9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5e00a55570299fc9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5e00a55570299fc9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5e00a55570299fc9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5e00a55570299fc9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5e00a55570299fc9)]
    fn rust_5e00a55570299fc9(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5e00a55570299fc9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5e00a55570299fc9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5E00A55570299FC9,
        GROUP_NAME,
        "count_rust_b_a_an_the_5e00a55570299fc9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5e00a55570299fc9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5e00a55570299fc9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5e00a55570299fc9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5e00a55570299fc9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5e00a55570299fc9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5e00a55570299fc9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5e00a55570299fc9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5e00a55570299fc9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5e00a55570299fc9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5e00a55570299fc9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5e00a55570299fc9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5e00a55570299fc9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5e00a55570299fc9)]
    fn reference_5e00a55570299fc9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5e00a55570299fc9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c18f2846f4710072(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C18F2846F4710072,
        GROUP_NAME,
        "count_python_w_w_c18f2846f4710072"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c18f2846f4710072)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c18f2846f4710072)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c18f2846f4710072)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c18f2846f4710072)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c18f2846f4710072)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c18f2846f4710072)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c18f2846f4710072)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c18f2846f4710072)]
    #[bench::space_run(args = (8usize), setup = setup_native_c18f2846f4710072)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c18f2846f4710072)]
    #[bench::alternating(args = (10usize), setup = setup_native_c18f2846f4710072)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c18f2846f4710072)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c18f2846f4710072)]
    fn native_c18f2846f4710072(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c18f2846f4710072"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c18f2846f4710072(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C18F2846F4710072, GROUP_NAME, "count_rust_w_w_c18f2846f4710072")]
    #[bench::empty(args = (0usize), setup = setup_rust_c18f2846f4710072)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c18f2846f4710072)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c18f2846f4710072)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c18f2846f4710072)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c18f2846f4710072)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c18f2846f4710072)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c18f2846f4710072)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c18f2846f4710072)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c18f2846f4710072)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c18f2846f4710072)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c18f2846f4710072)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c18f2846f4710072)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c18f2846f4710072)]
    fn rust_c18f2846f4710072(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c18f2846f4710072"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c18f2846f4710072(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C18F2846F4710072,
        GROUP_NAME,
        "count_rust_w_w_c18f2846f4710072"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c18f2846f4710072)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c18f2846f4710072)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c18f2846f4710072)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c18f2846f4710072)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c18f2846f4710072)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c18f2846f4710072)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c18f2846f4710072)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c18f2846f4710072)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c18f2846f4710072)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c18f2846f4710072)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c18f2846f4710072)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c18f2846f4710072)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c18f2846f4710072)]
    fn reference_c18f2846f4710072(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c18f2846f4710072"
        );
        std::hint::black_box(result)
    }
    fn setup_native_711ed2c5f385de26(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_711ED2C5F385DE26,
        GROUP_NAME,
        "count_python_pattern_711ed2c5f385de26"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_711ed2c5f385de26)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_711ed2c5f385de26)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_711ed2c5f385de26)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_711ed2c5f385de26)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_711ed2c5f385de26)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_711ed2c5f385de26)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_711ed2c5f385de26)]
    #[bench::zero_run(args = (7usize), setup = setup_native_711ed2c5f385de26)]
    #[bench::space_run(args = (8usize), setup = setup_native_711ed2c5f385de26)]
    #[bench::newline_run(args = (9usize), setup = setup_native_711ed2c5f385de26)]
    #[bench::alternating(args = (10usize), setup = setup_native_711ed2c5f385de26)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_711ed2c5f385de26)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_711ed2c5f385de26)]
    fn native_711ed2c5f385de26(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_711ed2c5f385de26"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_711ed2c5f385de26(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_711ED2C5F385DE26,
        GROUP_NAME,
        "count_rust_pattern_711ed2c5f385de26"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_711ed2c5f385de26)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_711ed2c5f385de26)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_711ed2c5f385de26)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_711ed2c5f385de26)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_711ed2c5f385de26)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_711ed2c5f385de26)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_711ed2c5f385de26)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_711ed2c5f385de26)]
    #[bench::space_run(args = (8usize), setup = setup_rust_711ed2c5f385de26)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_711ed2c5f385de26)]
    #[bench::alternating(args = (10usize), setup = setup_rust_711ed2c5f385de26)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_711ed2c5f385de26)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_711ed2c5f385de26)]
    fn rust_711ed2c5f385de26(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_711ed2c5f385de26"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_711ed2c5f385de26(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_711ED2C5F385DE26,
        GROUP_NAME,
        "count_rust_pattern_711ed2c5f385de26"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_711ed2c5f385de26)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_711ed2c5f385de26)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_711ed2c5f385de26)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_711ed2c5f385de26)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_711ed2c5f385de26)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_711ed2c5f385de26)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_711ed2c5f385de26)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_711ed2c5f385de26)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_711ed2c5f385de26)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_711ed2c5f385de26)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_711ed2c5f385de26)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_711ed2c5f385de26)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_711ed2c5f385de26)]
    fn reference_711ed2c5f385de26(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_711ed2c5f385de26"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b1a44fbab198dfb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B1A44FBAB198DFB3,
        GROUP_NAME,
        "count_python_2_s_b1a44fbab198dfb3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b1a44fbab198dfb3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b1a44fbab198dfb3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b1a44fbab198dfb3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b1a44fbab198dfb3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b1a44fbab198dfb3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b1a44fbab198dfb3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b1a44fbab198dfb3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b1a44fbab198dfb3)]
    #[bench::space_run(args = (8usize), setup = setup_native_b1a44fbab198dfb3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b1a44fbab198dfb3)]
    #[bench::alternating(args = (10usize), setup = setup_native_b1a44fbab198dfb3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b1a44fbab198dfb3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b1a44fbab198dfb3)]
    fn native_b1a44fbab198dfb3(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b1a44fbab198dfb3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b1a44fbab198dfb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B1A44FBAB198DFB3, GROUP_NAME, "count_rust_2_s_b1a44fbab198dfb3")]
    #[bench::empty(args = (0usize), setup = setup_rust_b1a44fbab198dfb3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b1a44fbab198dfb3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b1a44fbab198dfb3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b1a44fbab198dfb3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b1a44fbab198dfb3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b1a44fbab198dfb3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b1a44fbab198dfb3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b1a44fbab198dfb3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b1a44fbab198dfb3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b1a44fbab198dfb3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b1a44fbab198dfb3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b1a44fbab198dfb3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b1a44fbab198dfb3)]
    fn rust_b1a44fbab198dfb3(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b1a44fbab198dfb3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b1a44fbab198dfb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B1A44FBAB198DFB3,
        GROUP_NAME,
        "count_rust_2_s_b1a44fbab198dfb3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b1a44fbab198dfb3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b1a44fbab198dfb3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b1a44fbab198dfb3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b1a44fbab198dfb3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b1a44fbab198dfb3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b1a44fbab198dfb3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b1a44fbab198dfb3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b1a44fbab198dfb3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b1a44fbab198dfb3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b1a44fbab198dfb3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b1a44fbab198dfb3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b1a44fbab198dfb3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b1a44fbab198dfb3)]
    fn reference_b1a44fbab198dfb3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b1a44fbab198dfb3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d7422636ddda2c27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D7422636DDDA2C27,
        GROUP_NAME,
        "count_python_s_p_name_s_d7422636ddda2c27"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d7422636ddda2c27)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d7422636ddda2c27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d7422636ddda2c27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d7422636ddda2c27)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d7422636ddda2c27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d7422636ddda2c27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d7422636ddda2c27)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d7422636ddda2c27)]
    #[bench::space_run(args = (8usize), setup = setup_native_d7422636ddda2c27)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d7422636ddda2c27)]
    #[bench::alternating(args = (10usize), setup = setup_native_d7422636ddda2c27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d7422636ddda2c27)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d7422636ddda2c27)]
    fn native_d7422636ddda2c27(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d7422636ddda2c27"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d7422636ddda2c27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D7422636DDDA2C27,
        GROUP_NAME,
        "count_rust_s_p_name_s_d7422636ddda2c27"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d7422636ddda2c27)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d7422636ddda2c27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d7422636ddda2c27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d7422636ddda2c27)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d7422636ddda2c27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d7422636ddda2c27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d7422636ddda2c27)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d7422636ddda2c27)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d7422636ddda2c27)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d7422636ddda2c27)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d7422636ddda2c27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d7422636ddda2c27)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d7422636ddda2c27)]
    fn rust_d7422636ddda2c27(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d7422636ddda2c27"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d7422636ddda2c27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D7422636DDDA2C27,
        GROUP_NAME,
        "count_rust_s_p_name_s_d7422636ddda2c27"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d7422636ddda2c27)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d7422636ddda2c27)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d7422636ddda2c27)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d7422636ddda2c27)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d7422636ddda2c27)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d7422636ddda2c27)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d7422636ddda2c27)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d7422636ddda2c27)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d7422636ddda2c27)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d7422636ddda2c27)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d7422636ddda2c27)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d7422636ddda2c27)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d7422636ddda2c27)]
    fn reference_d7422636ddda2c27(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d7422636ddda2c27"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d5a57d7b9614aaa5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D5A57D7B9614AAA5,
        GROUP_NAME,
        "count_python_credentials_all_d5a57d7b9614aaa5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d5a57d7b9614aaa5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d5a57d7b9614aaa5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d5a57d7b9614aaa5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d5a57d7b9614aaa5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d5a57d7b9614aaa5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d5a57d7b9614aaa5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d5a57d7b9614aaa5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d5a57d7b9614aaa5)]
    #[bench::space_run(args = (8usize), setup = setup_native_d5a57d7b9614aaa5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d5a57d7b9614aaa5)]
    #[bench::alternating(args = (10usize), setup = setup_native_d5a57d7b9614aaa5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d5a57d7b9614aaa5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d5a57d7b9614aaa5)]
    fn native_d5a57d7b9614aaa5(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d5a57d7b9614aaa5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d5a57d7b9614aaa5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D5A57D7B9614AAA5,
        GROUP_NAME,
        "count_rust_credentials_all_d5a57d7b9614aaa5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d5a57d7b9614aaa5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d5a57d7b9614aaa5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d5a57d7b9614aaa5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d5a57d7b9614aaa5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d5a57d7b9614aaa5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d5a57d7b9614aaa5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d5a57d7b9614aaa5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d5a57d7b9614aaa5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d5a57d7b9614aaa5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d5a57d7b9614aaa5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d5a57d7b9614aaa5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d5a57d7b9614aaa5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d5a57d7b9614aaa5)]
    fn rust_d5a57d7b9614aaa5(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d5a57d7b9614aaa5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d5a57d7b9614aaa5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D5A57D7B9614AAA5,
        GROUP_NAME,
        "count_rust_credentials_all_d5a57d7b9614aaa5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d5a57d7b9614aaa5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d5a57d7b9614aaa5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d5a57d7b9614aaa5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d5a57d7b9614aaa5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d5a57d7b9614aaa5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d5a57d7b9614aaa5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d5a57d7b9614aaa5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d5a57d7b9614aaa5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d5a57d7b9614aaa5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d5a57d7b9614aaa5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d5a57d7b9614aaa5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d5a57d7b9614aaa5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d5a57d7b9614aaa5)]
    fn reference_d5a57d7b9614aaa5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d5a57d7b9614aaa5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a83268bfdd642a32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_A83268BFDD642A32, GROUP_NAME, "count_python_d_a83268bfdd642a32")]
    #[bench::empty(args = (0usize), setup = setup_native_a83268bfdd642a32)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a83268bfdd642a32)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a83268bfdd642a32)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a83268bfdd642a32)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a83268bfdd642a32)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a83268bfdd642a32)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a83268bfdd642a32)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a83268bfdd642a32)]
    #[bench::space_run(args = (8usize), setup = setup_native_a83268bfdd642a32)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a83268bfdd642a32)]
    #[bench::alternating(args = (10usize), setup = setup_native_a83268bfdd642a32)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a83268bfdd642a32)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a83268bfdd642a32)]
    fn native_a83268bfdd642a32(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a83268bfdd642a32"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a83268bfdd642a32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A83268BFDD642A32, GROUP_NAME, "count_rust_d_a83268bfdd642a32")]
    #[bench::empty(args = (0usize), setup = setup_rust_a83268bfdd642a32)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a83268bfdd642a32)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a83268bfdd642a32)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a83268bfdd642a32)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a83268bfdd642a32)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a83268bfdd642a32)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a83268bfdd642a32)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a83268bfdd642a32)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a83268bfdd642a32)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a83268bfdd642a32)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a83268bfdd642a32)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a83268bfdd642a32)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a83268bfdd642a32)]
    fn rust_a83268bfdd642a32(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a83268bfdd642a32"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a83268bfdd642a32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A83268BFDD642A32,
        GROUP_NAME,
        "count_rust_d_a83268bfdd642a32"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a83268bfdd642a32)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a83268bfdd642a32)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a83268bfdd642a32)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a83268bfdd642a32)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a83268bfdd642a32)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a83268bfdd642a32)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a83268bfdd642a32)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a83268bfdd642a32)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a83268bfdd642a32)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a83268bfdd642a32)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a83268bfdd642a32)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a83268bfdd642a32)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a83268bfdd642a32)]
    fn reference_a83268bfdd642a32(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a83268bfdd642a32"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f1ff875a1142b640(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F1FF875A1142B640,
        GROUP_NAME,
        "count_python_cpt_a_z0_9_f1ff875a1142b640"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f1ff875a1142b640)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f1ff875a1142b640)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f1ff875a1142b640)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f1ff875a1142b640)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f1ff875a1142b640)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f1ff875a1142b640)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f1ff875a1142b640)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f1ff875a1142b640)]
    #[bench::space_run(args = (8usize), setup = setup_native_f1ff875a1142b640)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f1ff875a1142b640)]
    #[bench::alternating(args = (10usize), setup = setup_native_f1ff875a1142b640)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f1ff875a1142b640)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f1ff875a1142b640)]
    fn native_f1ff875a1142b640(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f1ff875a1142b640"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f1ff875a1142b640(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F1FF875A1142B640,
        GROUP_NAME,
        "count_rust_cpt_a_z0_9_f1ff875a1142b640"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f1ff875a1142b640)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f1ff875a1142b640)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f1ff875a1142b640)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f1ff875a1142b640)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f1ff875a1142b640)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f1ff875a1142b640)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f1ff875a1142b640)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f1ff875a1142b640)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f1ff875a1142b640)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f1ff875a1142b640)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f1ff875a1142b640)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f1ff875a1142b640)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f1ff875a1142b640)]
    fn rust_f1ff875a1142b640(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f1ff875a1142b640"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f1ff875a1142b640(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F1FF875A1142B640,
        GROUP_NAME,
        "count_rust_cpt_a_z0_9_f1ff875a1142b640"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f1ff875a1142b640)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f1ff875a1142b640)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f1ff875a1142b640)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f1ff875a1142b640)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f1ff875a1142b640)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f1ff875a1142b640)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f1ff875a1142b640)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f1ff875a1142b640)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f1ff875a1142b640)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f1ff875a1142b640)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f1ff875a1142b640)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f1ff875a1142b640)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f1ff875a1142b640)]
    fn reference_f1ff875a1142b640(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f1ff875a1142b640"
        );
        std::hint::black_box(result)
    }
    fn setup_native_30df4604971f2bf8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_30DF4604971F2BF8,
        GROUP_NAME,
        "count_python_sparse_p_subtype_p_30df4604971f2bf8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_30df4604971f2bf8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_30df4604971f2bf8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_30df4604971f2bf8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_30df4604971f2bf8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_30df4604971f2bf8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_30df4604971f2bf8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_30df4604971f2bf8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_30df4604971f2bf8)]
    #[bench::space_run(args = (8usize), setup = setup_native_30df4604971f2bf8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_30df4604971f2bf8)]
    #[bench::alternating(args = (10usize), setup = setup_native_30df4604971f2bf8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_30df4604971f2bf8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_30df4604971f2bf8)]
    fn native_30df4604971f2bf8(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_30df4604971f2bf8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_30df4604971f2bf8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_30DF4604971F2BF8,
        GROUP_NAME,
        "count_rust_sparse_p_subtype_p_30df4604971f2bf8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_30df4604971f2bf8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_30df4604971f2bf8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_30df4604971f2bf8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_30df4604971f2bf8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_30df4604971f2bf8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_30df4604971f2bf8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_30df4604971f2bf8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_30df4604971f2bf8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_30df4604971f2bf8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_30df4604971f2bf8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_30df4604971f2bf8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_30df4604971f2bf8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_30df4604971f2bf8)]
    fn rust_30df4604971f2bf8(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_30df4604971f2bf8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_30df4604971f2bf8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_30DF4604971F2BF8,
        GROUP_NAME,
        "count_rust_sparse_p_subtype_p_30df4604971f2bf8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_30df4604971f2bf8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_30df4604971f2bf8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_30df4604971f2bf8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_30df4604971f2bf8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_30df4604971f2bf8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_30df4604971f2bf8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_30df4604971f2bf8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_30df4604971f2bf8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_30df4604971f2bf8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_30df4604971f2bf8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_30df4604971f2bf8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_30df4604971f2bf8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_30df4604971f2bf8)]
    fn reference_30df4604971f2bf8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_30df4604971f2bf8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a85343b7d555fa10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A85343B7D555FA10,
        GROUP_NAME,
        "count_python_s_any_leading_space_a85343b7d555fa10"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a85343b7d555fa10)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a85343b7d555fa10)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a85343b7d555fa10)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a85343b7d555fa10)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a85343b7d555fa10)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a85343b7d555fa10)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a85343b7d555fa10)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a85343b7d555fa10)]
    #[bench::space_run(args = (8usize), setup = setup_native_a85343b7d555fa10)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a85343b7d555fa10)]
    #[bench::alternating(args = (10usize), setup = setup_native_a85343b7d555fa10)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a85343b7d555fa10)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a85343b7d555fa10)]
    fn native_a85343b7d555fa10(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a85343b7d555fa10"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a85343b7d555fa10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A85343B7D555FA10,
        GROUP_NAME,
        "count_rust_s_any_leading_space_a85343b7d555fa10"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a85343b7d555fa10)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a85343b7d555fa10)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a85343b7d555fa10)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a85343b7d555fa10)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a85343b7d555fa10)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a85343b7d555fa10)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a85343b7d555fa10)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a85343b7d555fa10)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a85343b7d555fa10)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a85343b7d555fa10)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a85343b7d555fa10)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a85343b7d555fa10)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a85343b7d555fa10)]
    fn rust_a85343b7d555fa10(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a85343b7d555fa10"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a85343b7d555fa10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A85343B7D555FA10,
        GROUP_NAME,
        "count_rust_s_any_leading_space_a85343b7d555fa10"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a85343b7d555fa10)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a85343b7d555fa10)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a85343b7d555fa10)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a85343b7d555fa10)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a85343b7d555fa10)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a85343b7d555fa10)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a85343b7d555fa10)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a85343b7d555fa10)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a85343b7d555fa10)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a85343b7d555fa10)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a85343b7d555fa10)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a85343b7d555fa10)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a85343b7d555fa10)]
    fn reference_a85343b7d555fa10(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a85343b7d555fa10"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a932cd4f6a00c02c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A932CD4F6A00C02C,
        GROUP_NAME,
        "count_python_match_from_the_beginning_a932cd4f6a00c02c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a932cd4f6a00c02c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a932cd4f6a00c02c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a932cd4f6a00c02c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a932cd4f6a00c02c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a932cd4f6a00c02c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a932cd4f6a00c02c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a932cd4f6a00c02c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a932cd4f6a00c02c)]
    #[bench::space_run(args = (8usize), setup = setup_native_a932cd4f6a00c02c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a932cd4f6a00c02c)]
    #[bench::alternating(args = (10usize), setup = setup_native_a932cd4f6a00c02c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a932cd4f6a00c02c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a932cd4f6a00c02c)]
    fn native_a932cd4f6a00c02c(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a932cd4f6a00c02c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a932cd4f6a00c02c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A932CD4F6A00C02C,
        GROUP_NAME,
        "count_rust_match_from_the_beginning_a932cd4f6a00c02c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a932cd4f6a00c02c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a932cd4f6a00c02c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a932cd4f6a00c02c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a932cd4f6a00c02c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a932cd4f6a00c02c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a932cd4f6a00c02c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a932cd4f6a00c02c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a932cd4f6a00c02c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a932cd4f6a00c02c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a932cd4f6a00c02c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a932cd4f6a00c02c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a932cd4f6a00c02c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a932cd4f6a00c02c)]
    fn rust_a932cd4f6a00c02c(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a932cd4f6a00c02c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a932cd4f6a00c02c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A932CD4F6A00C02C,
        GROUP_NAME,
        "count_rust_match_from_the_beginning_a932cd4f6a00c02c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a932cd4f6a00c02c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a932cd4f6a00c02c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a932cd4f6a00c02c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a932cd4f6a00c02c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a932cd4f6a00c02c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a932cd4f6a00c02c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a932cd4f6a00c02c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a932cd4f6a00c02c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a932cd4f6a00c02c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a932cd4f6a00c02c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a932cd4f6a00c02c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a932cd4f6a00c02c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a932cd4f6a00c02c)]
    fn reference_a932cd4f6a00c02c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a932cd4f6a00c02c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7f459874ec343f85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7F459874EC343F85,
        GROUP_NAME,
        "count_python_p_scheme_w_scheme_7f459874ec343f85"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7f459874ec343f85)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7f459874ec343f85)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7f459874ec343f85)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7f459874ec343f85)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7f459874ec343f85)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7f459874ec343f85)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7f459874ec343f85)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7f459874ec343f85)]
    #[bench::space_run(args = (8usize), setup = setup_native_7f459874ec343f85)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7f459874ec343f85)]
    #[bench::alternating(args = (10usize), setup = setup_native_7f459874ec343f85)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7f459874ec343f85)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7f459874ec343f85)]
    fn native_7f459874ec343f85(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7f459874ec343f85"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7f459874ec343f85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7F459874EC343F85,
        GROUP_NAME,
        "count_rust_p_scheme_w_scheme_7f459874ec343f85"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7f459874ec343f85)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7f459874ec343f85)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7f459874ec343f85)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7f459874ec343f85)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7f459874ec343f85)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7f459874ec343f85)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7f459874ec343f85)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7f459874ec343f85)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7f459874ec343f85)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7f459874ec343f85)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7f459874ec343f85)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7f459874ec343f85)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7f459874ec343f85)]
    fn rust_7f459874ec343f85(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7f459874ec343f85"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7f459874ec343f85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7F459874EC343F85,
        GROUP_NAME,
        "count_rust_p_scheme_w_scheme_7f459874ec343f85"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7f459874ec343f85)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7f459874ec343f85)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7f459874ec343f85)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7f459874ec343f85)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7f459874ec343f85)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7f459874ec343f85)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7f459874ec343f85)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7f459874ec343f85)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7f459874ec343f85)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7f459874ec343f85)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7f459874ec343f85)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7f459874ec343f85)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7f459874ec343f85)]
    fn reference_7f459874ec343f85(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7f459874ec343f85"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6efc13f216c590a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6EFC13F216C590A5,
        GROUP_NAME,
        "count_python_start_with_a_single_6efc13f216c590a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6efc13f216c590a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6efc13f216c590a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6efc13f216c590a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6efc13f216c590a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6efc13f216c590a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6efc13f216c590a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6efc13f216c590a5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6efc13f216c590a5)]
    #[bench::space_run(args = (8usize), setup = setup_native_6efc13f216c590a5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6efc13f216c590a5)]
    #[bench::alternating(args = (10usize), setup = setup_native_6efc13f216c590a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6efc13f216c590a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6efc13f216c590a5)]
    fn native_6efc13f216c590a5(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6efc13f216c590a5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6efc13f216c590a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6EFC13F216C590A5,
        GROUP_NAME,
        "count_rust_start_with_a_single_6efc13f216c590a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6efc13f216c590a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6efc13f216c590a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6efc13f216c590a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6efc13f216c590a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6efc13f216c590a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6efc13f216c590a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6efc13f216c590a5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6efc13f216c590a5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6efc13f216c590a5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6efc13f216c590a5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6efc13f216c590a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6efc13f216c590a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6efc13f216c590a5)]
    fn rust_6efc13f216c590a5(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6efc13f216c590a5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6efc13f216c590a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6EFC13F216C590A5,
        GROUP_NAME,
        "count_rust_start_with_a_single_6efc13f216c590a5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6efc13f216c590a5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6efc13f216c590a5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6efc13f216c590a5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6efc13f216c590a5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6efc13f216c590a5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6efc13f216c590a5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6efc13f216c590a5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6efc13f216c590a5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6efc13f216c590a5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6efc13f216c590a5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6efc13f216c590a5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6efc13f216c590a5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6efc13f216c590a5)]
    fn reference_6efc13f216c590a5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6efc13f216c590a5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e30f42a4df8c4e69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E30F42A4DF8C4E69,
        GROUP_NAME,
        "count_python_create_table_s_s_e30f42a4df8c4e69"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e30f42a4df8c4e69)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e30f42a4df8c4e69)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e30f42a4df8c4e69)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e30f42a4df8c4e69)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e30f42a4df8c4e69)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e30f42a4df8c4e69)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e30f42a4df8c4e69)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e30f42a4df8c4e69)]
    #[bench::space_run(args = (8usize), setup = setup_native_e30f42a4df8c4e69)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e30f42a4df8c4e69)]
    #[bench::alternating(args = (10usize), setup = setup_native_e30f42a4df8c4e69)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e30f42a4df8c4e69)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e30f42a4df8c4e69)]
    fn native_e30f42a4df8c4e69(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e30f42a4df8c4e69"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e30f42a4df8c4e69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E30F42A4DF8C4E69,
        GROUP_NAME,
        "count_rust_create_table_s_s_e30f42a4df8c4e69"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e30f42a4df8c4e69)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e30f42a4df8c4e69)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e30f42a4df8c4e69)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e30f42a4df8c4e69)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e30f42a4df8c4e69)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e30f42a4df8c4e69)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e30f42a4df8c4e69)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e30f42a4df8c4e69)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e30f42a4df8c4e69)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e30f42a4df8c4e69)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e30f42a4df8c4e69)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e30f42a4df8c4e69)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e30f42a4df8c4e69)]
    fn rust_e30f42a4df8c4e69(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e30f42a4df8c4e69"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e30f42a4df8c4e69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E30F42A4DF8C4E69,
        GROUP_NAME,
        "count_rust_create_table_s_s_e30f42a4df8c4e69"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e30f42a4df8c4e69)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e30f42a4df8c4e69)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e30f42a4df8c4e69)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e30f42a4df8c4e69)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e30f42a4df8c4e69)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e30f42a4df8c4e69)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e30f42a4df8c4e69)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e30f42a4df8c4e69)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e30f42a4df8c4e69)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e30f42a4df8c4e69)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e30f42a4df8c4e69)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e30f42a4df8c4e69)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e30f42a4df8c4e69)]
    fn reference_e30f42a4df8c4e69(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e30f42a4df8c4e69"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0bb0bd5201b8492b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0BB0BD5201B8492B,
        GROUP_NAME,
        "count_python_s_scos_p_type_0bb0bd5201b8492b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0bb0bd5201b8492b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0bb0bd5201b8492b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0bb0bd5201b8492b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0bb0bd5201b8492b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0bb0bd5201b8492b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0bb0bd5201b8492b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0bb0bd5201b8492b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0bb0bd5201b8492b)]
    #[bench::space_run(args = (8usize), setup = setup_native_0bb0bd5201b8492b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0bb0bd5201b8492b)]
    #[bench::alternating(args = (10usize), setup = setup_native_0bb0bd5201b8492b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0bb0bd5201b8492b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0bb0bd5201b8492b)]
    fn native_0bb0bd5201b8492b(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0bb0bd5201b8492b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0bb0bd5201b8492b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0BB0BD5201B8492B,
        GROUP_NAME,
        "count_rust_s_scos_p_type_0bb0bd5201b8492b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0bb0bd5201b8492b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0bb0bd5201b8492b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0bb0bd5201b8492b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0bb0bd5201b8492b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0bb0bd5201b8492b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0bb0bd5201b8492b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0bb0bd5201b8492b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0bb0bd5201b8492b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0bb0bd5201b8492b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0bb0bd5201b8492b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0bb0bd5201b8492b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0bb0bd5201b8492b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0bb0bd5201b8492b)]
    fn rust_0bb0bd5201b8492b(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0bb0bd5201b8492b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0bb0bd5201b8492b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0BB0BD5201B8492B,
        GROUP_NAME,
        "count_rust_s_scos_p_type_0bb0bd5201b8492b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0bb0bd5201b8492b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0bb0bd5201b8492b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0bb0bd5201b8492b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0bb0bd5201b8492b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0bb0bd5201b8492b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0bb0bd5201b8492b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0bb0bd5201b8492b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0bb0bd5201b8492b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0bb0bd5201b8492b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0bb0bd5201b8492b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0bb0bd5201b8492b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0bb0bd5201b8492b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0bb0bd5201b8492b)]
    fn reference_0bb0bd5201b8492b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0bb0bd5201b8492b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bfcd18f7ce1dd57e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BFCD18F7CE1DD57E,
        GROUP_NAME,
        "count_python_p_startsess_d_p_bfcd18f7ce1dd57e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bfcd18f7ce1dd57e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bfcd18f7ce1dd57e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bfcd18f7ce1dd57e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bfcd18f7ce1dd57e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bfcd18f7ce1dd57e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bfcd18f7ce1dd57e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bfcd18f7ce1dd57e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bfcd18f7ce1dd57e)]
    #[bench::space_run(args = (8usize), setup = setup_native_bfcd18f7ce1dd57e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bfcd18f7ce1dd57e)]
    #[bench::alternating(args = (10usize), setup = setup_native_bfcd18f7ce1dd57e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bfcd18f7ce1dd57e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bfcd18f7ce1dd57e)]
    fn native_bfcd18f7ce1dd57e(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bfcd18f7ce1dd57e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bfcd18f7ce1dd57e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BFCD18F7CE1DD57E,
        GROUP_NAME,
        "count_rust_p_startsess_d_p_bfcd18f7ce1dd57e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bfcd18f7ce1dd57e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bfcd18f7ce1dd57e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bfcd18f7ce1dd57e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bfcd18f7ce1dd57e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bfcd18f7ce1dd57e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bfcd18f7ce1dd57e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bfcd18f7ce1dd57e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bfcd18f7ce1dd57e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bfcd18f7ce1dd57e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bfcd18f7ce1dd57e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bfcd18f7ce1dd57e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bfcd18f7ce1dd57e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bfcd18f7ce1dd57e)]
    fn rust_bfcd18f7ce1dd57e(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bfcd18f7ce1dd57e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bfcd18f7ce1dd57e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BFCD18F7CE1DD57E,
        GROUP_NAME,
        "count_rust_p_startsess_d_p_bfcd18f7ce1dd57e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bfcd18f7ce1dd57e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bfcd18f7ce1dd57e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bfcd18f7ce1dd57e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bfcd18f7ce1dd57e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bfcd18f7ce1dd57e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bfcd18f7ce1dd57e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bfcd18f7ce1dd57e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bfcd18f7ce1dd57e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bfcd18f7ce1dd57e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bfcd18f7ce1dd57e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bfcd18f7ce1dd57e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bfcd18f7ce1dd57e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bfcd18f7ce1dd57e)]
    fn reference_bfcd18f7ce1dd57e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bfcd18f7ce1dd57e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_94aa374bb4c5776c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_94AA374BB4C5776C,
        GROUP_NAME,
        "count_python_pip_d_d_94aa374bb4c5776c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_94aa374bb4c5776c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_94aa374bb4c5776c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_94aa374bb4c5776c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_94aa374bb4c5776c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_94aa374bb4c5776c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_94aa374bb4c5776c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_94aa374bb4c5776c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_94aa374bb4c5776c)]
    #[bench::space_run(args = (8usize), setup = setup_native_94aa374bb4c5776c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_94aa374bb4c5776c)]
    #[bench::alternating(args = (10usize), setup = setup_native_94aa374bb4c5776c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_94aa374bb4c5776c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_94aa374bb4c5776c)]
    fn native_94aa374bb4c5776c(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_94aa374bb4c5776c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_94aa374bb4c5776c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_94AA374BB4C5776C,
        GROUP_NAME,
        "count_rust_pip_d_d_94aa374bb4c5776c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_94aa374bb4c5776c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_94aa374bb4c5776c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_94aa374bb4c5776c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_94aa374bb4c5776c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_94aa374bb4c5776c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_94aa374bb4c5776c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_94aa374bb4c5776c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_94aa374bb4c5776c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_94aa374bb4c5776c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_94aa374bb4c5776c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_94aa374bb4c5776c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_94aa374bb4c5776c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_94aa374bb4c5776c)]
    fn rust_94aa374bb4c5776c(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_94aa374bb4c5776c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_94aa374bb4c5776c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_94AA374BB4C5776C,
        GROUP_NAME,
        "count_rust_pip_d_d_94aa374bb4c5776c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_94aa374bb4c5776c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_94aa374bb4c5776c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_94aa374bb4c5776c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_94aa374bb4c5776c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_94aa374bb4c5776c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_94aa374bb4c5776c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_94aa374bb4c5776c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_94aa374bb4c5776c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_94aa374bb4c5776c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_94aa374bb4c5776c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_94aa374bb4c5776c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_94aa374bb4c5776c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_94aa374bb4c5776c)]
    fn reference_94aa374bb4c5776c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_94aa374bb4c5776c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8744ead23ce5fad0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8744EAD23CE5FAD0,
        GROUP_NAME,
        "count_python_easy_install_d_d_8744ead23ce5fad0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8744ead23ce5fad0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8744ead23ce5fad0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8744ead23ce5fad0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8744ead23ce5fad0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8744ead23ce5fad0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8744ead23ce5fad0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8744ead23ce5fad0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8744ead23ce5fad0)]
    #[bench::space_run(args = (8usize), setup = setup_native_8744ead23ce5fad0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8744ead23ce5fad0)]
    #[bench::alternating(args = (10usize), setup = setup_native_8744ead23ce5fad0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8744ead23ce5fad0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8744ead23ce5fad0)]
    fn native_8744ead23ce5fad0(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8744ead23ce5fad0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8744ead23ce5fad0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8744EAD23CE5FAD0,
        GROUP_NAME,
        "count_rust_easy_install_d_d_8744ead23ce5fad0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8744ead23ce5fad0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8744ead23ce5fad0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8744ead23ce5fad0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8744ead23ce5fad0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8744ead23ce5fad0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8744ead23ce5fad0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8744ead23ce5fad0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8744ead23ce5fad0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8744ead23ce5fad0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8744ead23ce5fad0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8744ead23ce5fad0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8744ead23ce5fad0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8744ead23ce5fad0)]
    fn rust_8744ead23ce5fad0(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8744ead23ce5fad0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8744ead23ce5fad0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8744EAD23CE5FAD0,
        GROUP_NAME,
        "count_rust_easy_install_d_d_8744ead23ce5fad0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8744ead23ce5fad0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8744ead23ce5fad0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8744ead23ce5fad0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8744ead23ce5fad0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8744ead23ce5fad0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8744ead23ce5fad0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8744ead23ce5fad0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8744ead23ce5fad0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8744ead23ce5fad0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8744ead23ce5fad0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8744ead23ce5fad0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8744ead23ce5fad0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8744ead23ce5fad0)]
    fn reference_8744ead23ce5fad0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8744ead23ce5fad0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9cf7a5a36dc6739e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9CF7A5A36DC6739E,
        GROUP_NAME,
        "count_python_v1_sessions_9cf7a5a36dc6739e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9cf7a5a36dc6739e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9cf7a5a36dc6739e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9cf7a5a36dc6739e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9cf7a5a36dc6739e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9cf7a5a36dc6739e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9cf7a5a36dc6739e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9cf7a5a36dc6739e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9cf7a5a36dc6739e)]
    #[bench::space_run(args = (8usize), setup = setup_native_9cf7a5a36dc6739e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9cf7a5a36dc6739e)]
    #[bench::alternating(args = (10usize), setup = setup_native_9cf7a5a36dc6739e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9cf7a5a36dc6739e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9cf7a5a36dc6739e)]
    fn native_9cf7a5a36dc6739e(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9cf7a5a36dc6739e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9cf7a5a36dc6739e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9CF7A5A36DC6739E,
        GROUP_NAME,
        "count_rust_v1_sessions_9cf7a5a36dc6739e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9cf7a5a36dc6739e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9cf7a5a36dc6739e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9cf7a5a36dc6739e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9cf7a5a36dc6739e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9cf7a5a36dc6739e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9cf7a5a36dc6739e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9cf7a5a36dc6739e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9cf7a5a36dc6739e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9cf7a5a36dc6739e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9cf7a5a36dc6739e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9cf7a5a36dc6739e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9cf7a5a36dc6739e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9cf7a5a36dc6739e)]
    fn rust_9cf7a5a36dc6739e(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9cf7a5a36dc6739e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9cf7a5a36dc6739e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9CF7A5A36DC6739E,
        GROUP_NAME,
        "count_rust_v1_sessions_9cf7a5a36dc6739e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9cf7a5a36dc6739e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9cf7a5a36dc6739e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9cf7a5a36dc6739e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9cf7a5a36dc6739e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9cf7a5a36dc6739e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9cf7a5a36dc6739e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9cf7a5a36dc6739e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9cf7a5a36dc6739e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9cf7a5a36dc6739e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9cf7a5a36dc6739e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9cf7a5a36dc6739e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9cf7a5a36dc6739e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9cf7a5a36dc6739e)]
    fn reference_9cf7a5a36dc6739e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9cf7a5a36dc6739e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b62abc4a9bcc801d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B62ABC4A9BCC801D,
        GROUP_NAME,
        "count_python_p_start_d_p_b62abc4a9bcc801d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b62abc4a9bcc801d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b62abc4a9bcc801d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b62abc4a9bcc801d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b62abc4a9bcc801d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b62abc4a9bcc801d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b62abc4a9bcc801d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b62abc4a9bcc801d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b62abc4a9bcc801d)]
    #[bench::space_run(args = (8usize), setup = setup_native_b62abc4a9bcc801d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b62abc4a9bcc801d)]
    #[bench::alternating(args = (10usize), setup = setup_native_b62abc4a9bcc801d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b62abc4a9bcc801d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b62abc4a9bcc801d)]
    fn native_b62abc4a9bcc801d(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b62abc4a9bcc801d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b62abc4a9bcc801d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B62ABC4A9BCC801D,
        GROUP_NAME,
        "count_rust_p_start_d_p_b62abc4a9bcc801d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b62abc4a9bcc801d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b62abc4a9bcc801d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b62abc4a9bcc801d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b62abc4a9bcc801d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b62abc4a9bcc801d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b62abc4a9bcc801d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b62abc4a9bcc801d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b62abc4a9bcc801d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b62abc4a9bcc801d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b62abc4a9bcc801d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b62abc4a9bcc801d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b62abc4a9bcc801d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b62abc4a9bcc801d)]
    fn rust_b62abc4a9bcc801d(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b62abc4a9bcc801d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b62abc4a9bcc801d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B62ABC4A9BCC801D,
        GROUP_NAME,
        "count_rust_p_start_d_p_b62abc4a9bcc801d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b62abc4a9bcc801d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b62abc4a9bcc801d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b62abc4a9bcc801d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b62abc4a9bcc801d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b62abc4a9bcc801d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b62abc4a9bcc801d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b62abc4a9bcc801d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b62abc4a9bcc801d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b62abc4a9bcc801d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b62abc4a9bcc801d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b62abc4a9bcc801d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b62abc4a9bcc801d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b62abc4a9bcc801d)]
    fn reference_b62abc4a9bcc801d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b62abc4a9bcc801d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2c9350ed6b8a1efb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2C9350ED6B8A1EFB,
        GROUP_NAME,
        "count_python_ie_all_d_2c9350ed6b8a1efb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2c9350ed6b8a1efb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2c9350ed6b8a1efb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2c9350ed6b8a1efb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2c9350ed6b8a1efb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2c9350ed6b8a1efb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2c9350ed6b8a1efb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2c9350ed6b8a1efb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2c9350ed6b8a1efb)]
    #[bench::space_run(args = (8usize), setup = setup_native_2c9350ed6b8a1efb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2c9350ed6b8a1efb)]
    #[bench::alternating(args = (10usize), setup = setup_native_2c9350ed6b8a1efb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2c9350ed6b8a1efb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2c9350ed6b8a1efb)]
    fn native_2c9350ed6b8a1efb(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2c9350ed6b8a1efb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2c9350ed6b8a1efb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2C9350ED6B8A1EFB,
        GROUP_NAME,
        "count_rust_ie_all_d_2c9350ed6b8a1efb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2c9350ed6b8a1efb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2c9350ed6b8a1efb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2c9350ed6b8a1efb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2c9350ed6b8a1efb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2c9350ed6b8a1efb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2c9350ed6b8a1efb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2c9350ed6b8a1efb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2c9350ed6b8a1efb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2c9350ed6b8a1efb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2c9350ed6b8a1efb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2c9350ed6b8a1efb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2c9350ed6b8a1efb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2c9350ed6b8a1efb)]
    fn rust_2c9350ed6b8a1efb(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2c9350ed6b8a1efb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2c9350ed6b8a1efb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2C9350ED6B8A1EFB,
        GROUP_NAME,
        "count_rust_ie_all_d_2c9350ed6b8a1efb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2c9350ed6b8a1efb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2c9350ed6b8a1efb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2c9350ed6b8a1efb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2c9350ed6b8a1efb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2c9350ed6b8a1efb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2c9350ed6b8a1efb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2c9350ed6b8a1efb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2c9350ed6b8a1efb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2c9350ed6b8a1efb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2c9350ed6b8a1efb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2c9350ed6b8a1efb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2c9350ed6b8a1efb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2c9350ed6b8a1efb)]
    fn reference_2c9350ed6b8a1efb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2c9350ed6b8a1efb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_013b0471a34550cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_013B0471A34550CF,
        GROUP_NAME,
        "count_python_pip_d_d_exe_013b0471a34550cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_013b0471a34550cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_013b0471a34550cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_013b0471a34550cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_013b0471a34550cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_013b0471a34550cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_013b0471a34550cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_013b0471a34550cf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_013b0471a34550cf)]
    #[bench::space_run(args = (8usize), setup = setup_native_013b0471a34550cf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_013b0471a34550cf)]
    #[bench::alternating(args = (10usize), setup = setup_native_013b0471a34550cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_013b0471a34550cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_013b0471a34550cf)]
    fn native_013b0471a34550cf(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_013b0471a34550cf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_013b0471a34550cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_013B0471A34550CF,
        GROUP_NAME,
        "count_rust_pip_d_d_exe_013b0471a34550cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_013b0471a34550cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_013b0471a34550cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_013b0471a34550cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_013b0471a34550cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_013b0471a34550cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_013b0471a34550cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_013b0471a34550cf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_013b0471a34550cf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_013b0471a34550cf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_013b0471a34550cf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_013b0471a34550cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_013b0471a34550cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_013b0471a34550cf)]
    fn rust_013b0471a34550cf(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_013b0471a34550cf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_013b0471a34550cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_013B0471A34550CF,
        GROUP_NAME,
        "count_rust_pip_d_d_exe_013b0471a34550cf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_013b0471a34550cf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_013b0471a34550cf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_013b0471a34550cf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_013b0471a34550cf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_013b0471a34550cf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_013b0471a34550cf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_013b0471a34550cf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_013b0471a34550cf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_013b0471a34550cf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_013b0471a34550cf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_013b0471a34550cf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_013b0471a34550cf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_013b0471a34550cf)]
    fn reference_013b0471a34550cf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_013b0471a34550cf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b0ac873c4aa215ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B0AC873C4AA215AC,
        GROUP_NAME,
        "count_python_python_d_d_exe_b0ac873c4aa215ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b0ac873c4aa215ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b0ac873c4aa215ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b0ac873c4aa215ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b0ac873c4aa215ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b0ac873c4aa215ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b0ac873c4aa215ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b0ac873c4aa215ac)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b0ac873c4aa215ac)]
    #[bench::space_run(args = (8usize), setup = setup_native_b0ac873c4aa215ac)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b0ac873c4aa215ac)]
    #[bench::alternating(args = (10usize), setup = setup_native_b0ac873c4aa215ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b0ac873c4aa215ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b0ac873c4aa215ac)]
    fn native_b0ac873c4aa215ac(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b0ac873c4aa215ac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b0ac873c4aa215ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B0AC873C4AA215AC,
        GROUP_NAME,
        "count_rust_python_d_d_exe_b0ac873c4aa215ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b0ac873c4aa215ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b0ac873c4aa215ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b0ac873c4aa215ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b0ac873c4aa215ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b0ac873c4aa215ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b0ac873c4aa215ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b0ac873c4aa215ac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b0ac873c4aa215ac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b0ac873c4aa215ac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b0ac873c4aa215ac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b0ac873c4aa215ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b0ac873c4aa215ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b0ac873c4aa215ac)]
    fn rust_b0ac873c4aa215ac(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b0ac873c4aa215ac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b0ac873c4aa215ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B0AC873C4AA215AC,
        GROUP_NAME,
        "count_rust_python_d_d_exe_b0ac873c4aa215ac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b0ac873c4aa215ac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b0ac873c4aa215ac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b0ac873c4aa215ac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b0ac873c4aa215ac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b0ac873c4aa215ac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b0ac873c4aa215ac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b0ac873c4aa215ac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b0ac873c4aa215ac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b0ac873c4aa215ac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b0ac873c4aa215ac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b0ac873c4aa215ac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b0ac873c4aa215ac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b0ac873c4aa215ac)]
    fn reference_b0ac873c4aa215ac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b0ac873c4aa215ac"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a37a7e6f36b57b9c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A37A7E6F36B57B9C,
        GROUP_NAME,
        "count_python_n_s_static_s_a37a7e6f36b57b9c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a37a7e6f36b57b9c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a37a7e6f36b57b9c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a37a7e6f36b57b9c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a37a7e6f36b57b9c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a37a7e6f36b57b9c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a37a7e6f36b57b9c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a37a7e6f36b57b9c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a37a7e6f36b57b9c)]
    #[bench::space_run(args = (8usize), setup = setup_native_a37a7e6f36b57b9c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a37a7e6f36b57b9c)]
    #[bench::alternating(args = (10usize), setup = setup_native_a37a7e6f36b57b9c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a37a7e6f36b57b9c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a37a7e6f36b57b9c)]
    fn native_a37a7e6f36b57b9c(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a37a7e6f36b57b9c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a37a7e6f36b57b9c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A37A7E6F36B57B9C,
        GROUP_NAME,
        "count_rust_n_s_static_s_a37a7e6f36b57b9c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a37a7e6f36b57b9c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a37a7e6f36b57b9c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a37a7e6f36b57b9c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a37a7e6f36b57b9c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a37a7e6f36b57b9c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a37a7e6f36b57b9c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a37a7e6f36b57b9c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a37a7e6f36b57b9c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a37a7e6f36b57b9c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a37a7e6f36b57b9c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a37a7e6f36b57b9c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a37a7e6f36b57b9c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a37a7e6f36b57b9c)]
    fn rust_a37a7e6f36b57b9c(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a37a7e6f36b57b9c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a37a7e6f36b57b9c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A37A7E6F36B57B9C,
        GROUP_NAME,
        "count_rust_n_s_static_s_a37a7e6f36b57b9c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a37a7e6f36b57b9c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a37a7e6f36b57b9c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a37a7e6f36b57b9c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a37a7e6f36b57b9c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a37a7e6f36b57b9c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a37a7e6f36b57b9c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a37a7e6f36b57b9c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a37a7e6f36b57b9c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a37a7e6f36b57b9c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a37a7e6f36b57b9c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a37a7e6f36b57b9c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a37a7e6f36b57b9c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a37a7e6f36b57b9c)]
    fn reference_a37a7e6f36b57b9c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a37a7e6f36b57b9c"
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
                criterion::BenchmarkId::new(NATIVE_372D2DBC7A2E39D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_372d2dbc7a2e39d5(regime);
                    bencher.iter(|| native_372d2dbc7a2e39d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_372D2DBC7A2E39D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_372d2dbc7a2e39d5(regime);
                    bencher.iter(|| rust_372d2dbc7a2e39d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_372D2DBC7A2E39D5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_372d2dbc7a2e39d5(regime);
                    bencher.iter(|| reference_372d2dbc7a2e39d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_46DFAD00B098D0D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_46dfad00b098d0d8(regime);
                    bencher.iter(|| native_46dfad00b098d0d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_46DFAD00B098D0D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_46dfad00b098d0d8(regime);
                    bencher.iter(|| rust_46dfad00b098d0d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_46DFAD00B098D0D8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_46dfad00b098d0d8(regime);
                    bencher.iter(|| reference_46dfad00b098d0d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8FA68340B9EB5EE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8fa68340b9eb5ee3(regime);
                    bencher.iter(|| native_8fa68340b9eb5ee3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8FA68340B9EB5EE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8fa68340b9eb5ee3(regime);
                    bencher.iter(|| rust_8fa68340b9eb5ee3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8FA68340B9EB5EE3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8fa68340b9eb5ee3(regime);
                    bencher.iter(|| reference_8fa68340b9eb5ee3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B2A6C463CCC4F2E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b2a6c463ccc4f2e8(regime);
                    bencher.iter(|| native_b2a6c463ccc4f2e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B2A6C463CCC4F2E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b2a6c463ccc4f2e8(regime);
                    bencher.iter(|| rust_b2a6c463ccc4f2e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B2A6C463CCC4F2E8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b2a6c463ccc4f2e8(regime);
                    bencher.iter(|| reference_b2a6c463ccc4f2e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_84E5DC079E4C9D70.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_84e5dc079e4c9d70(regime);
                    bencher.iter(|| native_84e5dc079e4c9d70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_84E5DC079E4C9D70.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_84e5dc079e4c9d70(regime);
                    bencher.iter(|| rust_84e5dc079e4c9d70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_84E5DC079E4C9D70.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_84e5dc079e4c9d70(regime);
                    bencher.iter(|| reference_84e5dc079e4c9d70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2076026F4B63D8A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2076026f4b63d8a5(regime);
                    bencher.iter(|| native_2076026f4b63d8a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2076026F4B63D8A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2076026f4b63d8a5(regime);
                    bencher.iter(|| rust_2076026f4b63d8a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2076026F4B63D8A5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2076026f4b63d8a5(regime);
                    bencher.iter(|| reference_2076026f4b63d8a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5E00A55570299FC9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5e00a55570299fc9(regime);
                    bencher.iter(|| native_5e00a55570299fc9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5E00A55570299FC9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5e00a55570299fc9(regime);
                    bencher.iter(|| rust_5e00a55570299fc9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5E00A55570299FC9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5e00a55570299fc9(regime);
                    bencher.iter(|| reference_5e00a55570299fc9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C18F2846F4710072.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c18f2846f4710072(regime);
                    bencher.iter(|| native_c18f2846f4710072(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C18F2846F4710072.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c18f2846f4710072(regime);
                    bencher.iter(|| rust_c18f2846f4710072(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C18F2846F4710072.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c18f2846f4710072(regime);
                    bencher.iter(|| reference_c18f2846f4710072(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_711ED2C5F385DE26.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_711ed2c5f385de26(regime);
                    bencher.iter(|| native_711ed2c5f385de26(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_711ED2C5F385DE26.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_711ed2c5f385de26(regime);
                    bencher.iter(|| rust_711ed2c5f385de26(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_711ED2C5F385DE26.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_711ed2c5f385de26(regime);
                    bencher.iter(|| reference_711ed2c5f385de26(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B1A44FBAB198DFB3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b1a44fbab198dfb3(regime);
                    bencher.iter(|| native_b1a44fbab198dfb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B1A44FBAB198DFB3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b1a44fbab198dfb3(regime);
                    bencher.iter(|| rust_b1a44fbab198dfb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B1A44FBAB198DFB3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b1a44fbab198dfb3(regime);
                    bencher.iter(|| reference_b1a44fbab198dfb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D7422636DDDA2C27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d7422636ddda2c27(regime);
                    bencher.iter(|| native_d7422636ddda2c27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D7422636DDDA2C27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d7422636ddda2c27(regime);
                    bencher.iter(|| rust_d7422636ddda2c27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D7422636DDDA2C27.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d7422636ddda2c27(regime);
                    bencher.iter(|| reference_d7422636ddda2c27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D5A57D7B9614AAA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d5a57d7b9614aaa5(regime);
                    bencher.iter(|| native_d5a57d7b9614aaa5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D5A57D7B9614AAA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d5a57d7b9614aaa5(regime);
                    bencher.iter(|| rust_d5a57d7b9614aaa5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D5A57D7B9614AAA5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d5a57d7b9614aaa5(regime);
                    bencher.iter(|| reference_d5a57d7b9614aaa5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A83268BFDD642A32.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a83268bfdd642a32(regime);
                    bencher.iter(|| native_a83268bfdd642a32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A83268BFDD642A32.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a83268bfdd642a32(regime);
                    bencher.iter(|| rust_a83268bfdd642a32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A83268BFDD642A32.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a83268bfdd642a32(regime);
                    bencher.iter(|| reference_a83268bfdd642a32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F1FF875A1142B640.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f1ff875a1142b640(regime);
                    bencher.iter(|| native_f1ff875a1142b640(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F1FF875A1142B640.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f1ff875a1142b640(regime);
                    bencher.iter(|| rust_f1ff875a1142b640(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F1FF875A1142B640.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f1ff875a1142b640(regime);
                    bencher.iter(|| reference_f1ff875a1142b640(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_30DF4604971F2BF8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_30df4604971f2bf8(regime);
                    bencher.iter(|| native_30df4604971f2bf8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_30DF4604971F2BF8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_30df4604971f2bf8(regime);
                    bencher.iter(|| rust_30df4604971f2bf8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_30DF4604971F2BF8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_30df4604971f2bf8(regime);
                    bencher.iter(|| reference_30df4604971f2bf8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A85343B7D555FA10.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a85343b7d555fa10(regime);
                    bencher.iter(|| native_a85343b7d555fa10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A85343B7D555FA10.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a85343b7d555fa10(regime);
                    bencher.iter(|| rust_a85343b7d555fa10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A85343B7D555FA10.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a85343b7d555fa10(regime);
                    bencher.iter(|| reference_a85343b7d555fa10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A932CD4F6A00C02C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a932cd4f6a00c02c(regime);
                    bencher.iter(|| native_a932cd4f6a00c02c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A932CD4F6A00C02C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a932cd4f6a00c02c(regime);
                    bencher.iter(|| rust_a932cd4f6a00c02c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A932CD4F6A00C02C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a932cd4f6a00c02c(regime);
                    bencher.iter(|| reference_a932cd4f6a00c02c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7F459874EC343F85.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7f459874ec343f85(regime);
                    bencher.iter(|| native_7f459874ec343f85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7F459874EC343F85.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7f459874ec343f85(regime);
                    bencher.iter(|| rust_7f459874ec343f85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7F459874EC343F85.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7f459874ec343f85(regime);
                    bencher.iter(|| reference_7f459874ec343f85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6EFC13F216C590A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6efc13f216c590a5(regime);
                    bencher.iter(|| native_6efc13f216c590a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6EFC13F216C590A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6efc13f216c590a5(regime);
                    bencher.iter(|| rust_6efc13f216c590a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6EFC13F216C590A5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6efc13f216c590a5(regime);
                    bencher.iter(|| reference_6efc13f216c590a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E30F42A4DF8C4E69.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e30f42a4df8c4e69(regime);
                    bencher.iter(|| native_e30f42a4df8c4e69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E30F42A4DF8C4E69.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e30f42a4df8c4e69(regime);
                    bencher.iter(|| rust_e30f42a4df8c4e69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E30F42A4DF8C4E69.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e30f42a4df8c4e69(regime);
                    bencher.iter(|| reference_e30f42a4df8c4e69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0BB0BD5201B8492B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0bb0bd5201b8492b(regime);
                    bencher.iter(|| native_0bb0bd5201b8492b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0BB0BD5201B8492B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0bb0bd5201b8492b(regime);
                    bencher.iter(|| rust_0bb0bd5201b8492b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0BB0BD5201B8492B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0bb0bd5201b8492b(regime);
                    bencher.iter(|| reference_0bb0bd5201b8492b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BFCD18F7CE1DD57E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bfcd18f7ce1dd57e(regime);
                    bencher.iter(|| native_bfcd18f7ce1dd57e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BFCD18F7CE1DD57E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bfcd18f7ce1dd57e(regime);
                    bencher.iter(|| rust_bfcd18f7ce1dd57e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BFCD18F7CE1DD57E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bfcd18f7ce1dd57e(regime);
                    bencher.iter(|| reference_bfcd18f7ce1dd57e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_94AA374BB4C5776C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_94aa374bb4c5776c(regime);
                    bencher.iter(|| native_94aa374bb4c5776c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_94AA374BB4C5776C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_94aa374bb4c5776c(regime);
                    bencher.iter(|| rust_94aa374bb4c5776c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_94AA374BB4C5776C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_94aa374bb4c5776c(regime);
                    bencher.iter(|| reference_94aa374bb4c5776c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8744EAD23CE5FAD0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8744ead23ce5fad0(regime);
                    bencher.iter(|| native_8744ead23ce5fad0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8744EAD23CE5FAD0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8744ead23ce5fad0(regime);
                    bencher.iter(|| rust_8744ead23ce5fad0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8744EAD23CE5FAD0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8744ead23ce5fad0(regime);
                    bencher.iter(|| reference_8744ead23ce5fad0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9CF7A5A36DC6739E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9cf7a5a36dc6739e(regime);
                    bencher.iter(|| native_9cf7a5a36dc6739e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9CF7A5A36DC6739E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9cf7a5a36dc6739e(regime);
                    bencher.iter(|| rust_9cf7a5a36dc6739e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9CF7A5A36DC6739E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9cf7a5a36dc6739e(regime);
                    bencher.iter(|| reference_9cf7a5a36dc6739e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B62ABC4A9BCC801D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b62abc4a9bcc801d(regime);
                    bencher.iter(|| native_b62abc4a9bcc801d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B62ABC4A9BCC801D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b62abc4a9bcc801d(regime);
                    bencher.iter(|| rust_b62abc4a9bcc801d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B62ABC4A9BCC801D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b62abc4a9bcc801d(regime);
                    bencher.iter(|| reference_b62abc4a9bcc801d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2C9350ED6B8A1EFB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2c9350ed6b8a1efb(regime);
                    bencher.iter(|| native_2c9350ed6b8a1efb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2C9350ED6B8A1EFB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2c9350ed6b8a1efb(regime);
                    bencher.iter(|| rust_2c9350ed6b8a1efb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2C9350ED6B8A1EFB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2c9350ed6b8a1efb(regime);
                    bencher.iter(|| reference_2c9350ed6b8a1efb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_013B0471A34550CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_013b0471a34550cf(regime);
                    bencher.iter(|| native_013b0471a34550cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_013B0471A34550CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_013b0471a34550cf(regime);
                    bencher.iter(|| rust_013b0471a34550cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_013B0471A34550CF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_013b0471a34550cf(regime);
                    bencher.iter(|| reference_013b0471a34550cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B0AC873C4AA215AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b0ac873c4aa215ac(regime);
                    bencher.iter(|| native_b0ac873c4aa215ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B0AC873C4AA215AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b0ac873c4aa215ac(regime);
                    bencher.iter(|| rust_b0ac873c4aa215ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B0AC873C4AA215AC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b0ac873c4aa215ac(regime);
                    bencher.iter(|| reference_b0ac873c4aa215ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A37A7E6F36B57B9C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a37a7e6f36b57b9c(regime);
                    bencher.iter(|| native_a37a7e6f36b57b9c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A37A7E6F36B57B9C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a37a7e6f36b57b9c(regime);
                    bencher.iter(|| rust_a37a7e6f36b57b9c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A37A7E6F36B57B9C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a37a7e6f36b57b9c(regime);
                    bencher.iter(|| reference_a37a7e6f36b57b9c(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_372D2DBC7A2E39D5 , RUST_372D2DBC7A2E39D5 , REFERENCE_372D2DBC7A2E39D5 , NATIVE_46DFAD00B098D0D8 , RUST_46DFAD00B098D0D8 , REFERENCE_46DFAD00B098D0D8 , NATIVE_8FA68340B9EB5EE3 , RUST_8FA68340B9EB5EE3 , REFERENCE_8FA68340B9EB5EE3 , NATIVE_B2A6C463CCC4F2E8 , RUST_B2A6C463CCC4F2E8 , REFERENCE_B2A6C463CCC4F2E8 , NATIVE_84E5DC079E4C9D70 , RUST_84E5DC079E4C9D70 , REFERENCE_84E5DC079E4C9D70 , NATIVE_2076026F4B63D8A5 , RUST_2076026F4B63D8A5 , REFERENCE_2076026F4B63D8A5 , NATIVE_5E00A55570299FC9 , RUST_5E00A55570299FC9 , REFERENCE_5E00A55570299FC9 , NATIVE_C18F2846F4710072 , RUST_C18F2846F4710072 , REFERENCE_C18F2846F4710072 , NATIVE_711ED2C5F385DE26 , RUST_711ED2C5F385DE26 , REFERENCE_711ED2C5F385DE26 , NATIVE_B1A44FBAB198DFB3 , RUST_B1A44FBAB198DFB3 , REFERENCE_B1A44FBAB198DFB3 , NATIVE_D7422636DDDA2C27 , RUST_D7422636DDDA2C27 , REFERENCE_D7422636DDDA2C27 , NATIVE_D5A57D7B9614AAA5 , RUST_D5A57D7B9614AAA5 , REFERENCE_D5A57D7B9614AAA5 , NATIVE_A83268BFDD642A32 , RUST_A83268BFDD642A32 , REFERENCE_A83268BFDD642A32 , NATIVE_F1FF875A1142B640 , RUST_F1FF875A1142B640 , REFERENCE_F1FF875A1142B640 , NATIVE_30DF4604971F2BF8 , RUST_30DF4604971F2BF8 , REFERENCE_30DF4604971F2BF8 , NATIVE_A85343B7D555FA10 , RUST_A85343B7D555FA10 , REFERENCE_A85343B7D555FA10 , NATIVE_A932CD4F6A00C02C , RUST_A932CD4F6A00C02C , REFERENCE_A932CD4F6A00C02C , NATIVE_7F459874EC343F85 , RUST_7F459874EC343F85 , REFERENCE_7F459874EC343F85 , NATIVE_6EFC13F216C590A5 , RUST_6EFC13F216C590A5 , REFERENCE_6EFC13F216C590A5 , NATIVE_E30F42A4DF8C4E69 , RUST_E30F42A4DF8C4E69 , REFERENCE_E30F42A4DF8C4E69 , NATIVE_0BB0BD5201B8492B , RUST_0BB0BD5201B8492B , REFERENCE_0BB0BD5201B8492B , NATIVE_BFCD18F7CE1DD57E , RUST_BFCD18F7CE1DD57E , REFERENCE_BFCD18F7CE1DD57E , NATIVE_94AA374BB4C5776C , RUST_94AA374BB4C5776C , REFERENCE_94AA374BB4C5776C , NATIVE_8744EAD23CE5FAD0 , RUST_8744EAD23CE5FAD0 , REFERENCE_8744EAD23CE5FAD0 , NATIVE_9CF7A5A36DC6739E , RUST_9CF7A5A36DC6739E , REFERENCE_9CF7A5A36DC6739E , NATIVE_B62ABC4A9BCC801D , RUST_B62ABC4A9BCC801D , REFERENCE_B62ABC4A9BCC801D , NATIVE_2C9350ED6B8A1EFB , RUST_2C9350ED6B8A1EFB , REFERENCE_2C9350ED6B8A1EFB , NATIVE_013B0471A34550CF , RUST_013B0471A34550CF , REFERENCE_013B0471A34550CF , NATIVE_B0AC873C4AA215AC , RUST_B0AC873C4AA215AC , REFERENCE_B0AC873C4AA215AC , NATIVE_A37A7E6F36B57B9C , RUST_A37A7E6F36B57B9C , REFERENCE_A37A7E6F36B57B9C] , } , } ,);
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
