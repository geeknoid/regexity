//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_alternation_ascii_000";
regexity::regex!(Native0, "([A-Z][a-z]+|SQL)", dialect = Python);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "([A-Z][a-z]+|SQL)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "([0-9]*:[0-9]+|[a-zA-Z]?:[a-zA-Z])",
    dialect = Python
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "([0-9]*:[0-9]+|[a-zA-Z]?:[a-zA-Z])", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(\\{\\{|\\{#)", dialect = Python);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(\\{\\{|\\{#)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(The authenticity of host |differs from the key for the IP address)",
    dialect = Python
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "(The authenticity of host |differs from the key for the IP address)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(\\r\\n|\\r|\\n)", dialect = Python);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(\\r\\n|\\r|\\n)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(===|==|~=|!=|<=|>=|<|>)", dialect = Python);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(===|==|~=|!=|<=|>=|<|>)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "(?P<hash_name>sha1|sha224|sha384|sha256|sha512|md5)=(?P<expected>[a-f0-9]+)",
    dialect = Python
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "(?P<hash_name>sha1|sha224|sha384|sha256|sha512|md5)=(?P<expected>[a-f0-9]+)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "[/\\\\](?:mahl\\.Server\\.Tests|mahl\\.Shared\\.Test|mahl\\.Tests\\.Shared)[/\\\\]",
    dialect = Python
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "[/\\\\](?:mahl\\.Server\\.Tests|mahl\\.Shared\\.Test|mahl\\.Tests\\.Shared)[/\\\\]",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "-chinchilla-([0-9.]+)-(adamw|muon)-",
    dialect = Python
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "-chinchilla-([0-9.]+)-(adamw|muon)-", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "--((f(77|90)exec|opt|arch)=|(debug|noopt|noarch|help-fcompiler))",
    dialect = Python
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "--((f(77|90)exec|opt|arch)=|(debug|noopt|noarch|help-fcompiler))",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "--((f(90)?compiler(-exec|)|compiler)=|help-compiler)",
    dialect = Python
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "--((f(90)?compiler(-exec|)|compiler)=|help-compiler)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "%(\\{([A-Za-z0-9\\-_]+)\\}([ioe])|[atPrsbOD]|Tf?)",
    dialect = Python
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "%(\\{([A-Za-z0-9\\-_]+)\\}([ioe])|[atPrsbOD]|Tf?)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "&(#[0-9]+|#[xX][0-9a-fA-F]+|[a-zA-Z][a-zA-Z0-9]*)[;=]?",
    dialect = Python
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "&(#[0-9]+|#[xX][0-9a-fA-F]+|[a-zA-Z][a-zA-Z0-9]*)[;=]?",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "--f(77|90)flags=", dialect = Python);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "--f(77|90)flags=", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, ":(all|none):", dialect = Python);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, ":(all|none):", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "ascii renderer to draw a (?P<subject>cat|dog|robot)",
    dialect = Python
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "ascii renderer to draw a (?P<subject>cat|dog|robot)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "reborn create notification (?P<kind>approval|authentication|completed|failed) automation (?P<label>[a-z0-9_-]+)",
    dialect = Python
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "reborn create notification (?P<kind>approval|authentication|completed|failed) automation (?P<label>[a-z0-9_-]+)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "-----BEGIN (RSA|OPENSSH|EC|DSA|PRIVATE) (PRIVATE )?KEY-----",
    dialect = Python
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "-----BEGIN (RSA|OPENSSH|EC|DSA|PRIVATE) (PRIVATE )?KEY-----",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "</?(system|assistant|tool)>", dialect = Python);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "</?(system|assistant|tool)>", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "</?c(?:=[a-z])?>|</?u>|</?b>|</?h>",
    dialect = Python
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "</?c(?:=[a-z])?>|</?u>|</?b>|</?h>", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "\n    (?:\n      [<>]?\n      [:;=8]                     # eyes\n      [\\-o\\*\\']?                 # optional nose\n      [\\)\\]\\(\\[dDpP/\\:\\}\\{@\\|\\\\] # mouth\n      |\n      [\\)\\]\\(\\[dDpP/\\:\\}\\{@\\|\\\\] # mouth\n      [\\-o\\*\\']?                 # optional nose\n      [:;=8]                     # eyes\n      [<>]?\n      |\n      <3                         # heart\n    )",
    dialect = Python
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "\n    (?:\n      [<>]?\n      [:;=8]                     # eyes\n      [\\-o\\*\\']?                 # optional nose\n      [\\)\\]\\(\\[dDpP/\\:\\}\\{@\\|\\\\] # mouth\n      |\n      [\\)\\]\\(\\[dDpP/\\:\\}\\{@\\|\\\\] # mouth\n      [\\-o\\*\\']?                 # optional nose\n      [:;=8]                     # eyes\n      [<>]?\n      |\n      <3                         # heart\n    )",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "</(?:think(?:ing)?|thought|reasoning|internal[_-]?thought)>",
    dialect = Python
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "</(?:think(?:ing)?|thought|reasoning|internal[_-]?thought)>",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "&#(?:[0-9]|[xX][0-9a-fA-F])", dialect = Python);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "&#(?:[0-9]|[xX][0-9a-fA-F])", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "&(?:[0-9A-Za-z]+|#(?:[0-9]+|x[0-9A-Fa-f]+));",
    dialect = Python
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "&(?:[0-9A-Za-z]+|#(?:[0-9]+|x[0-9A-Fa-f]+));",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "unit(?:2|test2?/)", dialect = Python);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "unit(?:2|test2?/)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "unsupported (?:extensions: impersonate|impersonate target)",
    dialect = Python
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "unsupported (?:extensions: impersonate|impersonate target)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "(?:\\r\\n|\\r|\\n){2,}", dialect = Python);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "(?:\\r\\n|\\r|\\n){2,}", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "([A-Z][A-Z][a-z])|([a-z][A-Z])", dialect = Python);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "([A-Z][A-Z][a-z])|([a-z][A-Z])", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "(\\[[a-z.]+\\])|(\\[\\/\\])", dialect = Python);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "(\\[[a-z.]+\\])|(\\[\\/\\])", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "(jan)|(feb)|(mar)|(apr)|(may)|(jun)|(jul)|(aug)|(sep)|(oct)|(nov)|(dec)",
    dialect = Python
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "(jan)|(feb)|(mar)|(apr)|(may)|(jun)|(jul)|(aug)|(sep)|(oct)|(nov)|(dec)",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "(Landroid/support/)|(Lcom/actionbarsherlock/)",
    dialect = Python
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "(Landroid/support/)|(Lcom/actionbarsherlock/)",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "[A-Za-z]:[\\\\/]|file://", dialect = Python);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "[A-Za-z]:[\\\\/]|file://", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2369usize,
        id: "5ce5369435088e07",
        pattern: "([A-Z][a-z]+|SQL)",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/util/langhelpers.py#L199",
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
        index: 2325usize,
        id: "f1e55f13b57f8508",
        pattern: "([0-9]*:[0-9]+|[a-zA-Z]?:[a-zA-Z])",
        engine: "Python re",
        url: "https://github.com/sympy/sympy/blob/5746517ff8774ae6a1de9c4addd23be77161c7f8/sympy/core/symbol.py#L676",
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
        index: 14905usize,
        id: "72890df5d4e5cad4",
        pattern: "(\\{\\{|\\{#)",
        engine: "Python re",
        url: "https://github.com/secretflow/secretflow/blob/11425fa5282cf0898393cf881df09d210ef384e2/docs/clean.py#L24",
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
        index: 2186usize,
        id: "a7bf22d0a4ba18b1",
        pattern: "(The authenticity of host |differs from the key for the IP address)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/cli/_ssh_askpass.py#L29",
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
        index: 2820usize,
        id: "9e2219ccc7fef99a",
        pattern: "(\\r\\n|\\r|\\n)",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/email/feedparser.py#L32",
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
        index: 820usize,
        id: "ea37078f33569d3c",
        pattern: "(===|==|~=|!=|<=|>=|<|>)",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/packaging/_tokenizer.py#L61",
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
        index: 15541usize,
        id: "f6ddd80868debab0",
        pattern: "(?P<hash_name>sha1|sha224|sha384|sha256|sha512|md5)=(?P<expected>[a-f0-9]+)",
        engine: "Python re",
        url: "https://github.com/qaisamro/Project2TempMon/blob/b73948b7c6353477bc530dcb938709fa0716e125/.local/share/virtualenv/wheel/3.10/image/1/CopyPipInstall/setuptools-59.6.0-py3-none-any/setuptools/package_index.py#L249",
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
        index: 15493usize,
        id: "33610cc6f3e0b9c8",
        pattern: "[/\\\\](?:mahl\\.Server\\.Tests|mahl\\.Shared\\.Test|mahl\\.Tests\\.Shared)[/\\\\]",
        engine: "Python re",
        url: "https://github.com/causa-prima/mahl/blob/a60fe83defa9c0aca85ee8a990cc1e97c5bd896f/.claude/hooks/checks/primitives.py#L54",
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
        index: 15118usize,
        id: "bcb34bb582a1dc28",
        pattern: "-chinchilla-([0-9.]+)-(adamw|muon)-",
        engine: "Python re",
        url: "https://github.com/catherineli4/optimizer-study-copy/blob/a7ea2d46b2e2d97486c2dbee3761890d21a9d7af/new_utils/preprocess_cpt_evals.py#L32",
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
        index: 3320usize,
        id: "a09a3b785838d0c4",
        pattern: "--((f(77|90)exec|opt|arch)=|(debug|noopt|noarch|help-fcompiler))",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/f2py2e.py#L652",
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
        index: 3321usize,
        id: "9887d4509fd94cb3",
        pattern: "--((f(90)?compiler(-exec|)|compiler)=|help-compiler)",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/f2py2e.py#L646",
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
        index: 372usize,
        id: "cefa8ce78b2834cf",
        pattern: "%(\\{([A-Za-z0-9\\-_]+)\\}([ioe])|[atPrsbOD]|Tf?)",
        engine: "Python re",
        url: "https://github.com/aio-libs/aiohttp/blob/eb38b3cad06db0111bcfc637fae5bc6dfaa88ae9/aiohttp/web_log.py#L62",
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
        index: 426usize,
        id: "115a07e5f61bf959",
        pattern: "&(#[0-9]+|#[xX][0-9a-fA-F]+|[a-zA-Z][a-zA-Z0-9]*)[;=]?",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/html/parser.py#L28",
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
        index: 3340usize,
        id: "6e0e7553027070d5",
        pattern: "--f(77|90)flags=",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/f2py2e.py#L651",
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
        index: 3721usize,
        id: "c1b740b7aa40f47b",
        pattern: ":(all|none):",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/config/config.py#L110",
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
        index: 15226usize,
        id: "afb8f1a5806112c9",
        pattern: "ascii renderer to draw a (?P<subject>cat|dog|robot)",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L253",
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
        index: 15228usize,
        id: "6834f7327f9dbccf",
        pattern: "reborn create notification (?P<kind>approval|authentication|completed|failed) automation (?P<label>[a-z0-9_-]+)",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L300",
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
        index: 15002usize,
        id: "8db3d0dc683167c6",
        pattern: "-----BEGIN (RSA|OPENSSH|EC|DSA|PRIVATE) (PRIVATE )?KEY-----",
        engine: "Python re",
        url: "https://github.com/HarnessLab/claw-code-agent/blob/167571da895b2a1a9e36ecfae2876984cef65e0d/src/agent_session.py#L28",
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
        index: 15586usize,
        id: "57343525b4a3449f",
        pattern: "</?(system|assistant|tool)>",
        engine: "Python re",
        url: "https://github.com/anjijava16/account_check_agentic_orchestrator/blob/82d048c80f59fd885fe496d41f28aa74b8332b60/app/security/guardrails.py#L30",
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
        index: 15469usize,
        id: "1442becce6279c09",
        pattern: "</?c(?:=[a-z])?>|</?u>|</?b>|</?h>",
        engine: "Python re",
        url: "https://github.com/iallemege/f22adf-zh-locale/blob/e0ed06fc5bff54e8f4767540c827b82441934c76/render_briefing_cards.py#L19",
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
        index: 42usize,
        id: "40565f761f51b7e1",
        pattern: "\n    (?:\n      [<>]?\n      [:;=8]                     # eyes\n      [\\-o\\*\\']?                 # optional nose\n      [\\)\\]\\(\\[dDpP/\\:\\}\\{@\\|\\\\] # mouth\n      |\n      [\\)\\]\\(\\[dDpP/\\:\\}\\{@\\|\\\\] # mouth\n      [\\-o\\*\\']?                 # optional nose\n      [:;=8]                     # eyes\n      [<>]?\n      |\n      <3                         # heart\n    )",
        engine: "Python regex",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/bertweet/tokenization_bertweet.py#L524",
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
        index: 15292usize,
        id: "7bde067c424dc7d7",
        pattern: "</(?:think(?:ing)?|thought|reasoning|internal[_-]?thought)>",
        engine: "Python re",
        url: "https://github.com/loblawbob873-svg/posterchanai/blob/94b1381a0e3a22ff761baeaa42eb0e384f0da242/app/services/text_utils.py#L29",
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
        index: 421usize,
        id: "b510b7b2f82a33ec",
        pattern: "&#(?:[0-9]|[xX][0-9a-fA-F])",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/html/parser.py#L27",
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
        index: 432usize,
        id: "756305a6149e96e6",
        pattern: "&(?:[0-9A-Za-z]+|#(?:[0-9]+|x[0-9A-Fa-f]+));",
        engine: "Python re",
        url: "https://github.com/networkx/networkx/blob/cfc6b79fc53f583aa15a79b2187ae30bd4f480ed/networkx/readwrite/gml.py#L82",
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
        index: 13840usize,
        id: "5f8e28310df027c5",
        pattern: "unit(?:2|test2?/)",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/util/langhelpers.py#L2017",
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
        index: 13841usize,
        id: "f1365b628811250b",
        pattern: "unsupported (?:extensions: impersonate|impersonate target)",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/YoutubeDL.py#L4330",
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
        index: 1009usize,
        id: "a0d4b154787e4ebf",
        pattern: "(?:\\r\\n|\\r|\\n){2,}",
        engine: "Python re",
        url: "https://github.com/pallets/werkzeug/blob/0005c79e09bae5f4cc2bd8ccd468d7dafe24a455/src/werkzeug/debug/repr.py#L20",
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
        index: 14920usize,
        id: "57c812979b812dd1",
        pattern: "([A-Z][A-Z][a-z])|([a-z][A-Z])",
        engine: "Python re",
        url: "https://github.com/firebreath/FireBreath/blob/d79534ef5a91d78debd7b102a640ff7857750e48/fbgen/gen_templates.py#L215",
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
        index: 2687usize,
        id: "7dc1417c7950746d",
        pattern: "(\\[[a-z.]+\\])|(\\[\\/\\])",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_internal/cli/parser.py#L75",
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
        index: 3113usize,
        id: "5f6e9fdd7415b25f",
        pattern: "(jan)|(feb)|(mar)|(apr)|(may)|(jun)|(jul)|(aug)|(sep)|(oct)|(nov)|(dec)",
        engine: "Python re",
        url: "https://github.com/aio-libs/aiohttp/blob/eb38b3cad06db0111bcfc637fae5bc6dfaa88ae9/aiohttp/cookiejar.py#L58",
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
        index: 15364usize,
        id: "3190747402df609e",
        pattern: "(Landroid/support/)|(Lcom/actionbarsherlock/)",
        engine: "Python re",
        url: "https://github.com/gomesrocha/MobiSec/blob/b133221b6450ecd421f1d65588a07441278a0cda/androbugs/androbugs.py#L2441",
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
        index: 15608usize,
        id: "585eda2cf8955a04",
        pattern: "[A-Za-z]:[\\\\/]|file://",
        engine: "Python re",
        url: "https://github.com/sheepmeat/test/blob/ccdb2b16ddbbec82d1a4d53cef6b23314ebf366b/scripts/validate_thermal_b6r_p1_public_sdt.py#L106",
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
    fn setup_native_5ce5369435088e07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5CE5369435088E07,
        GROUP_NAME,
        "count_python_a_z_a_z_5ce5369435088e07"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5ce5369435088e07)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5ce5369435088e07)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5ce5369435088e07)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5ce5369435088e07)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5ce5369435088e07)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5ce5369435088e07)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5ce5369435088e07)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5ce5369435088e07)]
    #[bench::space_run(args = (8usize), setup = setup_native_5ce5369435088e07)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5ce5369435088e07)]
    #[bench::alternating(args = (10usize), setup = setup_native_5ce5369435088e07)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5ce5369435088e07)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5ce5369435088e07)]
    fn native_5ce5369435088e07(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5ce5369435088e07"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5ce5369435088e07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5CE5369435088E07,
        GROUP_NAME,
        "count_rust_a_z_a_z_5ce5369435088e07"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5ce5369435088e07)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5ce5369435088e07)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5ce5369435088e07)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5ce5369435088e07)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5ce5369435088e07)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5ce5369435088e07)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5ce5369435088e07)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5ce5369435088e07)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5ce5369435088e07)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5ce5369435088e07)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5ce5369435088e07)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5ce5369435088e07)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5ce5369435088e07)]
    fn rust_5ce5369435088e07(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5ce5369435088e07"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ce5369435088e07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5CE5369435088E07,
        GROUP_NAME,
        "count_rust_a_z_a_z_5ce5369435088e07"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ce5369435088e07)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ce5369435088e07)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ce5369435088e07)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ce5369435088e07)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ce5369435088e07)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ce5369435088e07)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ce5369435088e07)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ce5369435088e07)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ce5369435088e07)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ce5369435088e07)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ce5369435088e07)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ce5369435088e07)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ce5369435088e07)]
    fn reference_5ce5369435088e07(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ce5369435088e07"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f1e55f13b57f8508(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F1E55F13B57F8508,
        GROUP_NAME,
        "count_python_0_9_0_9_f1e55f13b57f8508"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f1e55f13b57f8508)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f1e55f13b57f8508)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f1e55f13b57f8508)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f1e55f13b57f8508)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f1e55f13b57f8508)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f1e55f13b57f8508)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f1e55f13b57f8508)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f1e55f13b57f8508)]
    #[bench::space_run(args = (8usize), setup = setup_native_f1e55f13b57f8508)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f1e55f13b57f8508)]
    #[bench::alternating(args = (10usize), setup = setup_native_f1e55f13b57f8508)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f1e55f13b57f8508)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f1e55f13b57f8508)]
    fn native_f1e55f13b57f8508(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f1e55f13b57f8508"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f1e55f13b57f8508(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F1E55F13B57F8508,
        GROUP_NAME,
        "count_rust_0_9_0_9_f1e55f13b57f8508"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f1e55f13b57f8508)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f1e55f13b57f8508)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f1e55f13b57f8508)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f1e55f13b57f8508)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f1e55f13b57f8508)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f1e55f13b57f8508)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f1e55f13b57f8508)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f1e55f13b57f8508)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f1e55f13b57f8508)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f1e55f13b57f8508)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f1e55f13b57f8508)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f1e55f13b57f8508)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f1e55f13b57f8508)]
    fn rust_f1e55f13b57f8508(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f1e55f13b57f8508"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f1e55f13b57f8508(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F1E55F13B57F8508,
        GROUP_NAME,
        "count_rust_0_9_0_9_f1e55f13b57f8508"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f1e55f13b57f8508)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f1e55f13b57f8508)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f1e55f13b57f8508)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f1e55f13b57f8508)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f1e55f13b57f8508)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f1e55f13b57f8508)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f1e55f13b57f8508)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f1e55f13b57f8508)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f1e55f13b57f8508)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f1e55f13b57f8508)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f1e55f13b57f8508)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f1e55f13b57f8508)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f1e55f13b57f8508)]
    fn reference_f1e55f13b57f8508(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f1e55f13b57f8508"
        );
        std::hint::black_box(result)
    }
    fn setup_native_72890df5d4e5cad4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_72890DF5D4E5CAD4,
        GROUP_NAME,
        "count_python_pattern_72890df5d4e5cad4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_72890df5d4e5cad4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_72890df5d4e5cad4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_72890df5d4e5cad4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_72890df5d4e5cad4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_72890df5d4e5cad4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_72890df5d4e5cad4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_72890df5d4e5cad4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_72890df5d4e5cad4)]
    #[bench::space_run(args = (8usize), setup = setup_native_72890df5d4e5cad4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_72890df5d4e5cad4)]
    #[bench::alternating(args = (10usize), setup = setup_native_72890df5d4e5cad4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_72890df5d4e5cad4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_72890df5d4e5cad4)]
    fn native_72890df5d4e5cad4(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_72890df5d4e5cad4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_72890df5d4e5cad4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_72890DF5D4E5CAD4,
        GROUP_NAME,
        "count_rust_pattern_72890df5d4e5cad4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_72890df5d4e5cad4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_72890df5d4e5cad4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_72890df5d4e5cad4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_72890df5d4e5cad4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_72890df5d4e5cad4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_72890df5d4e5cad4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_72890df5d4e5cad4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_72890df5d4e5cad4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_72890df5d4e5cad4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_72890df5d4e5cad4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_72890df5d4e5cad4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_72890df5d4e5cad4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_72890df5d4e5cad4)]
    fn rust_72890df5d4e5cad4(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_72890df5d4e5cad4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_72890df5d4e5cad4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_72890DF5D4E5CAD4,
        GROUP_NAME,
        "count_rust_pattern_72890df5d4e5cad4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_72890df5d4e5cad4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_72890df5d4e5cad4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_72890df5d4e5cad4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_72890df5d4e5cad4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_72890df5d4e5cad4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_72890df5d4e5cad4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_72890df5d4e5cad4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_72890df5d4e5cad4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_72890df5d4e5cad4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_72890df5d4e5cad4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_72890df5d4e5cad4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_72890df5d4e5cad4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_72890df5d4e5cad4)]
    fn reference_72890df5d4e5cad4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_72890df5d4e5cad4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a7bf22d0a4ba18b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A7BF22D0A4BA18B1,
        GROUP_NAME,
        "count_rust_the_authenticity_of_host_a7bf22d0a4ba18b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a7bf22d0a4ba18b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a7bf22d0a4ba18b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a7bf22d0a4ba18b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a7bf22d0a4ba18b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a7bf22d0a4ba18b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a7bf22d0a4ba18b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a7bf22d0a4ba18b1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a7bf22d0a4ba18b1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a7bf22d0a4ba18b1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a7bf22d0a4ba18b1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a7bf22d0a4ba18b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a7bf22d0a4ba18b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a7bf22d0a4ba18b1)]
    fn rust_a7bf22d0a4ba18b1(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a7bf22d0a4ba18b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a7bf22d0a4ba18b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A7BF22D0A4BA18B1,
        GROUP_NAME,
        "count_rust_the_authenticity_of_host_a7bf22d0a4ba18b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a7bf22d0a4ba18b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a7bf22d0a4ba18b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a7bf22d0a4ba18b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a7bf22d0a4ba18b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a7bf22d0a4ba18b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a7bf22d0a4ba18b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a7bf22d0a4ba18b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a7bf22d0a4ba18b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a7bf22d0a4ba18b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a7bf22d0a4ba18b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a7bf22d0a4ba18b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a7bf22d0a4ba18b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a7bf22d0a4ba18b1)]
    fn reference_a7bf22d0a4ba18b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a7bf22d0a4ba18b1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9e2219ccc7fef99a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9E2219CCC7FEF99A,
        GROUP_NAME,
        "count_python_r_n_r_n_9e2219ccc7fef99a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9e2219ccc7fef99a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9e2219ccc7fef99a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9e2219ccc7fef99a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9e2219ccc7fef99a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9e2219ccc7fef99a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9e2219ccc7fef99a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9e2219ccc7fef99a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9e2219ccc7fef99a)]
    #[bench::space_run(args = (8usize), setup = setup_native_9e2219ccc7fef99a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9e2219ccc7fef99a)]
    #[bench::alternating(args = (10usize), setup = setup_native_9e2219ccc7fef99a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9e2219ccc7fef99a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9e2219ccc7fef99a)]
    fn native_9e2219ccc7fef99a(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9e2219ccc7fef99a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9e2219ccc7fef99a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9E2219CCC7FEF99A,
        GROUP_NAME,
        "count_rust_r_n_r_n_9e2219ccc7fef99a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9e2219ccc7fef99a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9e2219ccc7fef99a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9e2219ccc7fef99a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9e2219ccc7fef99a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9e2219ccc7fef99a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9e2219ccc7fef99a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9e2219ccc7fef99a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9e2219ccc7fef99a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9e2219ccc7fef99a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9e2219ccc7fef99a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9e2219ccc7fef99a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9e2219ccc7fef99a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9e2219ccc7fef99a)]
    fn rust_9e2219ccc7fef99a(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9e2219ccc7fef99a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9e2219ccc7fef99a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9E2219CCC7FEF99A,
        GROUP_NAME,
        "count_rust_r_n_r_n_9e2219ccc7fef99a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9e2219ccc7fef99a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9e2219ccc7fef99a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9e2219ccc7fef99a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9e2219ccc7fef99a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9e2219ccc7fef99a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9e2219ccc7fef99a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9e2219ccc7fef99a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9e2219ccc7fef99a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9e2219ccc7fef99a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9e2219ccc7fef99a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9e2219ccc7fef99a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9e2219ccc7fef99a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9e2219ccc7fef99a)]
    fn reference_9e2219ccc7fef99a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9e2219ccc7fef99a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ea37078f33569d3c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EA37078F33569D3C,
        GROUP_NAME,
        "count_python_pattern_ea37078f33569d3c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ea37078f33569d3c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ea37078f33569d3c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ea37078f33569d3c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ea37078f33569d3c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ea37078f33569d3c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ea37078f33569d3c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ea37078f33569d3c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ea37078f33569d3c)]
    #[bench::space_run(args = (8usize), setup = setup_native_ea37078f33569d3c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ea37078f33569d3c)]
    #[bench::alternating(args = (10usize), setup = setup_native_ea37078f33569d3c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ea37078f33569d3c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ea37078f33569d3c)]
    fn native_ea37078f33569d3c(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ea37078f33569d3c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ea37078f33569d3c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EA37078F33569D3C,
        GROUP_NAME,
        "count_rust_pattern_ea37078f33569d3c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ea37078f33569d3c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ea37078f33569d3c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ea37078f33569d3c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ea37078f33569d3c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ea37078f33569d3c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ea37078f33569d3c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ea37078f33569d3c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ea37078f33569d3c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ea37078f33569d3c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ea37078f33569d3c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ea37078f33569d3c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ea37078f33569d3c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ea37078f33569d3c)]
    fn rust_ea37078f33569d3c(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ea37078f33569d3c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ea37078f33569d3c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EA37078F33569D3C,
        GROUP_NAME,
        "count_rust_pattern_ea37078f33569d3c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ea37078f33569d3c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ea37078f33569d3c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ea37078f33569d3c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ea37078f33569d3c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ea37078f33569d3c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ea37078f33569d3c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ea37078f33569d3c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ea37078f33569d3c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ea37078f33569d3c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ea37078f33569d3c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ea37078f33569d3c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ea37078f33569d3c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ea37078f33569d3c)]
    fn reference_ea37078f33569d3c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ea37078f33569d3c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f6ddd80868debab0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F6DDD80868DEBAB0,
        GROUP_NAME,
        "count_python_p_hash_name_sha1_f6ddd80868debab0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f6ddd80868debab0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f6ddd80868debab0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f6ddd80868debab0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f6ddd80868debab0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f6ddd80868debab0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f6ddd80868debab0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f6ddd80868debab0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f6ddd80868debab0)]
    #[bench::space_run(args = (8usize), setup = setup_native_f6ddd80868debab0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f6ddd80868debab0)]
    #[bench::alternating(args = (10usize), setup = setup_native_f6ddd80868debab0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f6ddd80868debab0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f6ddd80868debab0)]
    fn native_f6ddd80868debab0(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f6ddd80868debab0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f6ddd80868debab0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F6DDD80868DEBAB0,
        GROUP_NAME,
        "count_rust_p_hash_name_sha1_f6ddd80868debab0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f6ddd80868debab0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f6ddd80868debab0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f6ddd80868debab0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f6ddd80868debab0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f6ddd80868debab0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f6ddd80868debab0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f6ddd80868debab0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f6ddd80868debab0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f6ddd80868debab0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f6ddd80868debab0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f6ddd80868debab0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f6ddd80868debab0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f6ddd80868debab0)]
    fn rust_f6ddd80868debab0(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f6ddd80868debab0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f6ddd80868debab0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F6DDD80868DEBAB0,
        GROUP_NAME,
        "count_rust_p_hash_name_sha1_f6ddd80868debab0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f6ddd80868debab0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f6ddd80868debab0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f6ddd80868debab0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f6ddd80868debab0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f6ddd80868debab0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f6ddd80868debab0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f6ddd80868debab0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f6ddd80868debab0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f6ddd80868debab0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f6ddd80868debab0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f6ddd80868debab0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f6ddd80868debab0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f6ddd80868debab0)]
    fn reference_f6ddd80868debab0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f6ddd80868debab0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_33610cc6f3e0b9c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_33610CC6F3E0B9C8,
        GROUP_NAME,
        "count_rust_mahl_server_tests_mahl_33610cc6f3e0b9c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_33610cc6f3e0b9c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_33610cc6f3e0b9c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_33610cc6f3e0b9c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_33610cc6f3e0b9c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_33610cc6f3e0b9c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_33610cc6f3e0b9c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_33610cc6f3e0b9c8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_33610cc6f3e0b9c8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_33610cc6f3e0b9c8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_33610cc6f3e0b9c8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_33610cc6f3e0b9c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_33610cc6f3e0b9c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_33610cc6f3e0b9c8)]
    fn rust_33610cc6f3e0b9c8(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_33610cc6f3e0b9c8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_33610cc6f3e0b9c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_33610CC6F3E0B9C8,
        GROUP_NAME,
        "count_rust_mahl_server_tests_mahl_33610cc6f3e0b9c8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_33610cc6f3e0b9c8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_33610cc6f3e0b9c8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_33610cc6f3e0b9c8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_33610cc6f3e0b9c8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_33610cc6f3e0b9c8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_33610cc6f3e0b9c8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_33610cc6f3e0b9c8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_33610cc6f3e0b9c8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_33610cc6f3e0b9c8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_33610cc6f3e0b9c8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_33610cc6f3e0b9c8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_33610cc6f3e0b9c8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_33610cc6f3e0b9c8)]
    fn reference_33610cc6f3e0b9c8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_33610cc6f3e0b9c8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bcb34bb582a1dc28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BCB34BB582A1DC28,
        GROUP_NAME,
        "count_rust_chinchilla_0_9_adamw_bcb34bb582a1dc28"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bcb34bb582a1dc28)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bcb34bb582a1dc28)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bcb34bb582a1dc28)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bcb34bb582a1dc28)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bcb34bb582a1dc28)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bcb34bb582a1dc28)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bcb34bb582a1dc28)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bcb34bb582a1dc28)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bcb34bb582a1dc28)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bcb34bb582a1dc28)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bcb34bb582a1dc28)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bcb34bb582a1dc28)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bcb34bb582a1dc28)]
    fn rust_bcb34bb582a1dc28(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bcb34bb582a1dc28"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bcb34bb582a1dc28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BCB34BB582A1DC28,
        GROUP_NAME,
        "count_rust_chinchilla_0_9_adamw_bcb34bb582a1dc28"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bcb34bb582a1dc28)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bcb34bb582a1dc28)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bcb34bb582a1dc28)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bcb34bb582a1dc28)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bcb34bb582a1dc28)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bcb34bb582a1dc28)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bcb34bb582a1dc28)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bcb34bb582a1dc28)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bcb34bb582a1dc28)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bcb34bb582a1dc28)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bcb34bb582a1dc28)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bcb34bb582a1dc28)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bcb34bb582a1dc28)]
    fn reference_bcb34bb582a1dc28(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bcb34bb582a1dc28"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a09a3b785838d0c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A09A3B785838D0C4,
        GROUP_NAME,
        "count_python_f_77_90_exec_a09a3b785838d0c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a09a3b785838d0c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a09a3b785838d0c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a09a3b785838d0c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a09a3b785838d0c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a09a3b785838d0c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a09a3b785838d0c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a09a3b785838d0c4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a09a3b785838d0c4)]
    #[bench::space_run(args = (8usize), setup = setup_native_a09a3b785838d0c4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a09a3b785838d0c4)]
    #[bench::alternating(args = (10usize), setup = setup_native_a09a3b785838d0c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a09a3b785838d0c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a09a3b785838d0c4)]
    fn native_a09a3b785838d0c4(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a09a3b785838d0c4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a09a3b785838d0c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A09A3B785838D0C4,
        GROUP_NAME,
        "count_rust_f_77_90_exec_a09a3b785838d0c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a09a3b785838d0c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a09a3b785838d0c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a09a3b785838d0c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a09a3b785838d0c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a09a3b785838d0c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a09a3b785838d0c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a09a3b785838d0c4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a09a3b785838d0c4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a09a3b785838d0c4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a09a3b785838d0c4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a09a3b785838d0c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a09a3b785838d0c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a09a3b785838d0c4)]
    fn rust_a09a3b785838d0c4(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a09a3b785838d0c4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a09a3b785838d0c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A09A3B785838D0C4,
        GROUP_NAME,
        "count_rust_f_77_90_exec_a09a3b785838d0c4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a09a3b785838d0c4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a09a3b785838d0c4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a09a3b785838d0c4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a09a3b785838d0c4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a09a3b785838d0c4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a09a3b785838d0c4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a09a3b785838d0c4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a09a3b785838d0c4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a09a3b785838d0c4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a09a3b785838d0c4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a09a3b785838d0c4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a09a3b785838d0c4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a09a3b785838d0c4)]
    fn reference_a09a3b785838d0c4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a09a3b785838d0c4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9887d4509fd94cb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9887D4509FD94CB3,
        GROUP_NAME,
        "count_python_f_90_compiler_exec_9887d4509fd94cb3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9887d4509fd94cb3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9887d4509fd94cb3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9887d4509fd94cb3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9887d4509fd94cb3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9887d4509fd94cb3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9887d4509fd94cb3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9887d4509fd94cb3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9887d4509fd94cb3)]
    #[bench::space_run(args = (8usize), setup = setup_native_9887d4509fd94cb3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9887d4509fd94cb3)]
    #[bench::alternating(args = (10usize), setup = setup_native_9887d4509fd94cb3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9887d4509fd94cb3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9887d4509fd94cb3)]
    fn native_9887d4509fd94cb3(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9887d4509fd94cb3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9887d4509fd94cb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9887D4509FD94CB3,
        GROUP_NAME,
        "count_rust_f_90_compiler_exec_9887d4509fd94cb3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9887d4509fd94cb3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9887d4509fd94cb3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9887d4509fd94cb3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9887d4509fd94cb3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9887d4509fd94cb3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9887d4509fd94cb3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9887d4509fd94cb3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9887d4509fd94cb3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9887d4509fd94cb3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9887d4509fd94cb3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9887d4509fd94cb3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9887d4509fd94cb3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9887d4509fd94cb3)]
    fn rust_9887d4509fd94cb3(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9887d4509fd94cb3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9887d4509fd94cb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9887D4509FD94CB3,
        GROUP_NAME,
        "count_rust_f_90_compiler_exec_9887d4509fd94cb3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9887d4509fd94cb3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9887d4509fd94cb3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9887d4509fd94cb3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9887d4509fd94cb3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9887d4509fd94cb3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9887d4509fd94cb3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9887d4509fd94cb3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9887d4509fd94cb3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9887d4509fd94cb3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9887d4509fd94cb3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9887d4509fd94cb3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9887d4509fd94cb3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9887d4509fd94cb3)]
    fn reference_9887d4509fd94cb3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9887d4509fd94cb3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cefa8ce78b2834cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CEFA8CE78B2834CF,
        GROUP_NAME,
        "count_python_a_za_z0_9_cefa8ce78b2834cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cefa8ce78b2834cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cefa8ce78b2834cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cefa8ce78b2834cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cefa8ce78b2834cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cefa8ce78b2834cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cefa8ce78b2834cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cefa8ce78b2834cf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cefa8ce78b2834cf)]
    #[bench::space_run(args = (8usize), setup = setup_native_cefa8ce78b2834cf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cefa8ce78b2834cf)]
    #[bench::alternating(args = (10usize), setup = setup_native_cefa8ce78b2834cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cefa8ce78b2834cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cefa8ce78b2834cf)]
    fn native_cefa8ce78b2834cf(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cefa8ce78b2834cf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cefa8ce78b2834cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CEFA8CE78B2834CF,
        GROUP_NAME,
        "count_rust_a_za_z0_9_cefa8ce78b2834cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cefa8ce78b2834cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cefa8ce78b2834cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cefa8ce78b2834cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cefa8ce78b2834cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cefa8ce78b2834cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cefa8ce78b2834cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cefa8ce78b2834cf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cefa8ce78b2834cf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cefa8ce78b2834cf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cefa8ce78b2834cf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cefa8ce78b2834cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cefa8ce78b2834cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cefa8ce78b2834cf)]
    fn rust_cefa8ce78b2834cf(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cefa8ce78b2834cf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cefa8ce78b2834cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CEFA8CE78B2834CF,
        GROUP_NAME,
        "count_rust_a_za_z0_9_cefa8ce78b2834cf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cefa8ce78b2834cf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cefa8ce78b2834cf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cefa8ce78b2834cf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cefa8ce78b2834cf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cefa8ce78b2834cf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cefa8ce78b2834cf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cefa8ce78b2834cf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cefa8ce78b2834cf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cefa8ce78b2834cf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cefa8ce78b2834cf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cefa8ce78b2834cf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cefa8ce78b2834cf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cefa8ce78b2834cf)]
    fn reference_cefa8ce78b2834cf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cefa8ce78b2834cf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_115a07e5f61bf959(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_115A07E5F61BF959,
        GROUP_NAME,
        "count_python_0_9_xx_0_115a07e5f61bf959"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_115a07e5f61bf959)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_115a07e5f61bf959)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_115a07e5f61bf959)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_115a07e5f61bf959)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_115a07e5f61bf959)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_115a07e5f61bf959)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_115a07e5f61bf959)]
    #[bench::zero_run(args = (7usize), setup = setup_native_115a07e5f61bf959)]
    #[bench::space_run(args = (8usize), setup = setup_native_115a07e5f61bf959)]
    #[bench::newline_run(args = (9usize), setup = setup_native_115a07e5f61bf959)]
    #[bench::alternating(args = (10usize), setup = setup_native_115a07e5f61bf959)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_115a07e5f61bf959)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_115a07e5f61bf959)]
    fn native_115a07e5f61bf959(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_115a07e5f61bf959"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_115a07e5f61bf959(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_115A07E5F61BF959,
        GROUP_NAME,
        "count_rust_0_9_xx_0_115a07e5f61bf959"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_115a07e5f61bf959)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_115a07e5f61bf959)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_115a07e5f61bf959)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_115a07e5f61bf959)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_115a07e5f61bf959)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_115a07e5f61bf959)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_115a07e5f61bf959)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_115a07e5f61bf959)]
    #[bench::space_run(args = (8usize), setup = setup_rust_115a07e5f61bf959)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_115a07e5f61bf959)]
    #[bench::alternating(args = (10usize), setup = setup_rust_115a07e5f61bf959)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_115a07e5f61bf959)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_115a07e5f61bf959)]
    fn rust_115a07e5f61bf959(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_115a07e5f61bf959"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_115a07e5f61bf959(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_115A07E5F61BF959,
        GROUP_NAME,
        "count_rust_0_9_xx_0_115a07e5f61bf959"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_115a07e5f61bf959)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_115a07e5f61bf959)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_115a07e5f61bf959)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_115a07e5f61bf959)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_115a07e5f61bf959)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_115a07e5f61bf959)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_115a07e5f61bf959)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_115a07e5f61bf959)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_115a07e5f61bf959)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_115a07e5f61bf959)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_115a07e5f61bf959)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_115a07e5f61bf959)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_115a07e5f61bf959)]
    fn reference_115a07e5f61bf959(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_115a07e5f61bf959"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6e0e7553027070d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6E0E7553027070D5,
        GROUP_NAME,
        "count_rust_f_77_90_flags_6e0e7553027070d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6e0e7553027070d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6e0e7553027070d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6e0e7553027070d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6e0e7553027070d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6e0e7553027070d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6e0e7553027070d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6e0e7553027070d5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6e0e7553027070d5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6e0e7553027070d5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6e0e7553027070d5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6e0e7553027070d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6e0e7553027070d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6e0e7553027070d5)]
    fn rust_6e0e7553027070d5(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6e0e7553027070d5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6e0e7553027070d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6E0E7553027070D5,
        GROUP_NAME,
        "count_rust_f_77_90_flags_6e0e7553027070d5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6e0e7553027070d5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6e0e7553027070d5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6e0e7553027070d5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6e0e7553027070d5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6e0e7553027070d5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6e0e7553027070d5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6e0e7553027070d5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6e0e7553027070d5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6e0e7553027070d5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6e0e7553027070d5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6e0e7553027070d5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6e0e7553027070d5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6e0e7553027070d5)]
    fn reference_6e0e7553027070d5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6e0e7553027070d5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c1b740b7aa40f47b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C1B740B7AA40F47B,
        GROUP_NAME,
        "count_rust_all_none_c1b740b7aa40f47b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c1b740b7aa40f47b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c1b740b7aa40f47b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c1b740b7aa40f47b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c1b740b7aa40f47b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c1b740b7aa40f47b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c1b740b7aa40f47b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c1b740b7aa40f47b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c1b740b7aa40f47b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c1b740b7aa40f47b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c1b740b7aa40f47b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c1b740b7aa40f47b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c1b740b7aa40f47b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c1b740b7aa40f47b)]
    fn rust_c1b740b7aa40f47b(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c1b740b7aa40f47b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c1b740b7aa40f47b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C1B740B7AA40F47B,
        GROUP_NAME,
        "count_rust_all_none_c1b740b7aa40f47b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c1b740b7aa40f47b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c1b740b7aa40f47b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c1b740b7aa40f47b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c1b740b7aa40f47b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c1b740b7aa40f47b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c1b740b7aa40f47b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c1b740b7aa40f47b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c1b740b7aa40f47b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c1b740b7aa40f47b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c1b740b7aa40f47b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c1b740b7aa40f47b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c1b740b7aa40f47b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c1b740b7aa40f47b)]
    fn reference_c1b740b7aa40f47b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c1b740b7aa40f47b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_afb8f1a5806112c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AFB8F1A5806112C9,
        GROUP_NAME,
        "count_rust_ascii_renderer_to_draw_afb8f1a5806112c9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_afb8f1a5806112c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_afb8f1a5806112c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_afb8f1a5806112c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_afb8f1a5806112c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_afb8f1a5806112c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_afb8f1a5806112c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_afb8f1a5806112c9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_afb8f1a5806112c9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_afb8f1a5806112c9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_afb8f1a5806112c9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_afb8f1a5806112c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_afb8f1a5806112c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_afb8f1a5806112c9)]
    fn rust_afb8f1a5806112c9(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_afb8f1a5806112c9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_afb8f1a5806112c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AFB8F1A5806112C9,
        GROUP_NAME,
        "count_rust_ascii_renderer_to_draw_afb8f1a5806112c9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_afb8f1a5806112c9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_afb8f1a5806112c9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_afb8f1a5806112c9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_afb8f1a5806112c9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_afb8f1a5806112c9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_afb8f1a5806112c9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_afb8f1a5806112c9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_afb8f1a5806112c9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_afb8f1a5806112c9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_afb8f1a5806112c9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_afb8f1a5806112c9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_afb8f1a5806112c9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_afb8f1a5806112c9)]
    fn reference_afb8f1a5806112c9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_afb8f1a5806112c9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6834f7327f9dbccf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6834F7327F9DBCCF,
        GROUP_NAME,
        "count_rust_reborn_create_notification_p_6834f7327f9dbccf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6834f7327f9dbccf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6834f7327f9dbccf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6834f7327f9dbccf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6834f7327f9dbccf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6834f7327f9dbccf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6834f7327f9dbccf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6834f7327f9dbccf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6834f7327f9dbccf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6834f7327f9dbccf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6834f7327f9dbccf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6834f7327f9dbccf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6834f7327f9dbccf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6834f7327f9dbccf)]
    fn rust_6834f7327f9dbccf(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6834f7327f9dbccf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6834f7327f9dbccf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6834F7327F9DBCCF,
        GROUP_NAME,
        "count_rust_reborn_create_notification_p_6834f7327f9dbccf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6834f7327f9dbccf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6834f7327f9dbccf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6834f7327f9dbccf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6834f7327f9dbccf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6834f7327f9dbccf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6834f7327f9dbccf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6834f7327f9dbccf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6834f7327f9dbccf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6834f7327f9dbccf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6834f7327f9dbccf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6834f7327f9dbccf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6834f7327f9dbccf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6834f7327f9dbccf)]
    fn reference_6834f7327f9dbccf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6834f7327f9dbccf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8db3d0dc683167c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8DB3D0DC683167C6,
        GROUP_NAME,
        "count_rust_begin_rsa_openssh_ec_8db3d0dc683167c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8db3d0dc683167c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8db3d0dc683167c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8db3d0dc683167c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8db3d0dc683167c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8db3d0dc683167c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8db3d0dc683167c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8db3d0dc683167c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8db3d0dc683167c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8db3d0dc683167c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8db3d0dc683167c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8db3d0dc683167c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8db3d0dc683167c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8db3d0dc683167c6)]
    fn rust_8db3d0dc683167c6(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8db3d0dc683167c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8db3d0dc683167c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8DB3D0DC683167C6,
        GROUP_NAME,
        "count_rust_begin_rsa_openssh_ec_8db3d0dc683167c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8db3d0dc683167c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8db3d0dc683167c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8db3d0dc683167c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8db3d0dc683167c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8db3d0dc683167c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8db3d0dc683167c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8db3d0dc683167c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8db3d0dc683167c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8db3d0dc683167c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8db3d0dc683167c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8db3d0dc683167c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8db3d0dc683167c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8db3d0dc683167c6)]
    fn reference_8db3d0dc683167c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8db3d0dc683167c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_57343525b4a3449f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_57343525B4A3449F,
        GROUP_NAME,
        "count_rust_system_assistant_tool_57343525b4a3449f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_57343525b4a3449f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_57343525b4a3449f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_57343525b4a3449f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_57343525b4a3449f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_57343525b4a3449f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_57343525b4a3449f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_57343525b4a3449f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_57343525b4a3449f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_57343525b4a3449f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_57343525b4a3449f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_57343525b4a3449f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_57343525b4a3449f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_57343525b4a3449f)]
    fn rust_57343525b4a3449f(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_57343525b4a3449f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_57343525b4a3449f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_57343525B4A3449F,
        GROUP_NAME,
        "count_rust_system_assistant_tool_57343525b4a3449f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_57343525b4a3449f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_57343525b4a3449f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_57343525b4a3449f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_57343525b4a3449f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_57343525b4a3449f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_57343525b4a3449f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_57343525b4a3449f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_57343525b4a3449f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_57343525b4a3449f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_57343525b4a3449f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_57343525b4a3449f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_57343525b4a3449f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_57343525b4a3449f)]
    fn reference_57343525b4a3449f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_57343525b4a3449f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1442becce6279c09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1442BECCE6279C09,
        GROUP_NAME,
        "count_rust_c_a_z_u_1442becce6279c09"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1442becce6279c09)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1442becce6279c09)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1442becce6279c09)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1442becce6279c09)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1442becce6279c09)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1442becce6279c09)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1442becce6279c09)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1442becce6279c09)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1442becce6279c09)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1442becce6279c09)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1442becce6279c09)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1442becce6279c09)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1442becce6279c09)]
    fn rust_1442becce6279c09(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1442becce6279c09"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1442becce6279c09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1442BECCE6279C09,
        GROUP_NAME,
        "count_rust_c_a_z_u_1442becce6279c09"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1442becce6279c09)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1442becce6279c09)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1442becce6279c09)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1442becce6279c09)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1442becce6279c09)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1442becce6279c09)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1442becce6279c09)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1442becce6279c09)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1442becce6279c09)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1442becce6279c09)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1442becce6279c09)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1442becce6279c09)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1442becce6279c09)]
    fn reference_1442becce6279c09(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1442becce6279c09"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_40565f761f51b7e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_40565F761F51B7E1,
        GROUP_NAME,
        "count_rust_8_eyes_o_optional_40565f761f51b7e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_40565f761f51b7e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_40565f761f51b7e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_40565f761f51b7e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_40565f761f51b7e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_40565f761f51b7e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_40565f761f51b7e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_40565f761f51b7e1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_40565f761f51b7e1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_40565f761f51b7e1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_40565f761f51b7e1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_40565f761f51b7e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_40565f761f51b7e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_40565f761f51b7e1)]
    fn rust_40565f761f51b7e1(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_40565f761f51b7e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_40565f761f51b7e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_40565F761F51B7E1,
        GROUP_NAME,
        "count_rust_8_eyes_o_optional_40565f761f51b7e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_40565f761f51b7e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_40565f761f51b7e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_40565f761f51b7e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_40565f761f51b7e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_40565f761f51b7e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_40565f761f51b7e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_40565f761f51b7e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_40565f761f51b7e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_40565f761f51b7e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_40565f761f51b7e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_40565f761f51b7e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_40565f761f51b7e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_40565f761f51b7e1)]
    fn reference_40565f761f51b7e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_40565f761f51b7e1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7bde067c424dc7d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7BDE067C424DC7D7,
        GROUP_NAME,
        "count_rust_think_ing_thought_reasoning_7bde067c424dc7d7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7bde067c424dc7d7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7bde067c424dc7d7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7bde067c424dc7d7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7bde067c424dc7d7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7bde067c424dc7d7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7bde067c424dc7d7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7bde067c424dc7d7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7bde067c424dc7d7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7bde067c424dc7d7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7bde067c424dc7d7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7bde067c424dc7d7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7bde067c424dc7d7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7bde067c424dc7d7)]
    fn rust_7bde067c424dc7d7(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7bde067c424dc7d7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7bde067c424dc7d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7BDE067C424DC7D7,
        GROUP_NAME,
        "count_rust_think_ing_thought_reasoning_7bde067c424dc7d7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7bde067c424dc7d7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7bde067c424dc7d7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7bde067c424dc7d7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7bde067c424dc7d7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7bde067c424dc7d7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7bde067c424dc7d7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7bde067c424dc7d7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7bde067c424dc7d7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7bde067c424dc7d7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7bde067c424dc7d7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7bde067c424dc7d7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7bde067c424dc7d7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7bde067c424dc7d7)]
    fn reference_7bde067c424dc7d7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7bde067c424dc7d7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b510b7b2f82a33ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B510B7B2F82A33EC,
        GROUP_NAME,
        "count_rust_0_9_xx_0_b510b7b2f82a33ec"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b510b7b2f82a33ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b510b7b2f82a33ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b510b7b2f82a33ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b510b7b2f82a33ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b510b7b2f82a33ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b510b7b2f82a33ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b510b7b2f82a33ec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b510b7b2f82a33ec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b510b7b2f82a33ec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b510b7b2f82a33ec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b510b7b2f82a33ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b510b7b2f82a33ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b510b7b2f82a33ec)]
    fn rust_b510b7b2f82a33ec(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b510b7b2f82a33ec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b510b7b2f82a33ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B510B7B2F82A33EC,
        GROUP_NAME,
        "count_rust_0_9_xx_0_b510b7b2f82a33ec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b510b7b2f82a33ec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b510b7b2f82a33ec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b510b7b2f82a33ec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b510b7b2f82a33ec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b510b7b2f82a33ec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b510b7b2f82a33ec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b510b7b2f82a33ec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b510b7b2f82a33ec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b510b7b2f82a33ec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b510b7b2f82a33ec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b510b7b2f82a33ec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b510b7b2f82a33ec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b510b7b2f82a33ec)]
    fn reference_b510b7b2f82a33ec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b510b7b2f82a33ec"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_756305a6149e96e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_756305A6149E96E6,
        GROUP_NAME,
        "count_rust_0_9a_za_z_756305a6149e96e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_756305a6149e96e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_756305a6149e96e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_756305a6149e96e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_756305a6149e96e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_756305a6149e96e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_756305a6149e96e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_756305a6149e96e6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_756305a6149e96e6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_756305a6149e96e6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_756305a6149e96e6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_756305a6149e96e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_756305a6149e96e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_756305a6149e96e6)]
    fn rust_756305a6149e96e6(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_756305a6149e96e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_756305a6149e96e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_756305A6149E96E6,
        GROUP_NAME,
        "count_rust_0_9a_za_z_756305a6149e96e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_756305a6149e96e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_756305a6149e96e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_756305a6149e96e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_756305a6149e96e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_756305a6149e96e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_756305a6149e96e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_756305a6149e96e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_756305a6149e96e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_756305a6149e96e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_756305a6149e96e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_756305a6149e96e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_756305a6149e96e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_756305a6149e96e6)]
    fn reference_756305a6149e96e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_756305a6149e96e6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5f8e28310df027c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5F8E28310DF027C5,
        GROUP_NAME,
        "count_rust_unit_2_test2_5f8e28310df027c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5f8e28310df027c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5f8e28310df027c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5f8e28310df027c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5f8e28310df027c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5f8e28310df027c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5f8e28310df027c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5f8e28310df027c5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5f8e28310df027c5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5f8e28310df027c5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5f8e28310df027c5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5f8e28310df027c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5f8e28310df027c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5f8e28310df027c5)]
    fn rust_5f8e28310df027c5(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5f8e28310df027c5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5f8e28310df027c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5F8E28310DF027C5,
        GROUP_NAME,
        "count_rust_unit_2_test2_5f8e28310df027c5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5f8e28310df027c5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5f8e28310df027c5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5f8e28310df027c5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5f8e28310df027c5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5f8e28310df027c5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5f8e28310df027c5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5f8e28310df027c5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5f8e28310df027c5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5f8e28310df027c5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5f8e28310df027c5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5f8e28310df027c5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5f8e28310df027c5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5f8e28310df027c5)]
    fn reference_5f8e28310df027c5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5f8e28310df027c5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f1365b628811250b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F1365B628811250B,
        GROUP_NAME,
        "count_rust_unsupported_extensions_imper_f1365b628811250b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f1365b628811250b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f1365b628811250b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f1365b628811250b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f1365b628811250b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f1365b628811250b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f1365b628811250b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f1365b628811250b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f1365b628811250b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f1365b628811250b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f1365b628811250b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f1365b628811250b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f1365b628811250b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f1365b628811250b)]
    fn rust_f1365b628811250b(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f1365b628811250b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f1365b628811250b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F1365B628811250B,
        GROUP_NAME,
        "count_rust_unsupported_extensions_imper_f1365b628811250b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f1365b628811250b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f1365b628811250b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f1365b628811250b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f1365b628811250b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f1365b628811250b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f1365b628811250b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f1365b628811250b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f1365b628811250b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f1365b628811250b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f1365b628811250b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f1365b628811250b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f1365b628811250b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f1365b628811250b)]
    fn reference_f1365b628811250b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f1365b628811250b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a0d4b154787e4ebf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A0D4B154787E4EBF,
        GROUP_NAME,
        "count_rust_r_n_r_n_a0d4b154787e4ebf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a0d4b154787e4ebf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a0d4b154787e4ebf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a0d4b154787e4ebf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a0d4b154787e4ebf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a0d4b154787e4ebf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a0d4b154787e4ebf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a0d4b154787e4ebf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a0d4b154787e4ebf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a0d4b154787e4ebf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a0d4b154787e4ebf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a0d4b154787e4ebf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a0d4b154787e4ebf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a0d4b154787e4ebf)]
    fn rust_a0d4b154787e4ebf(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a0d4b154787e4ebf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a0d4b154787e4ebf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A0D4B154787E4EBF,
        GROUP_NAME,
        "count_rust_r_n_r_n_a0d4b154787e4ebf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a0d4b154787e4ebf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a0d4b154787e4ebf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a0d4b154787e4ebf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a0d4b154787e4ebf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a0d4b154787e4ebf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a0d4b154787e4ebf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a0d4b154787e4ebf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a0d4b154787e4ebf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a0d4b154787e4ebf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a0d4b154787e4ebf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a0d4b154787e4ebf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a0d4b154787e4ebf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a0d4b154787e4ebf)]
    fn reference_a0d4b154787e4ebf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a0d4b154787e4ebf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_57c812979b812dd1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_57C812979B812DD1,
        GROUP_NAME,
        "count_python_a_z_a_z_57c812979b812dd1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_57c812979b812dd1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_57c812979b812dd1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_57c812979b812dd1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_57c812979b812dd1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_57c812979b812dd1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_57c812979b812dd1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_57c812979b812dd1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_57c812979b812dd1)]
    #[bench::space_run(args = (8usize), setup = setup_native_57c812979b812dd1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_57c812979b812dd1)]
    #[bench::alternating(args = (10usize), setup = setup_native_57c812979b812dd1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_57c812979b812dd1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_57c812979b812dd1)]
    fn native_57c812979b812dd1(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_57c812979b812dd1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_57c812979b812dd1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_57C812979B812DD1,
        GROUP_NAME,
        "count_rust_a_z_a_z_57c812979b812dd1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_57c812979b812dd1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_57c812979b812dd1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_57c812979b812dd1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_57c812979b812dd1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_57c812979b812dd1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_57c812979b812dd1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_57c812979b812dd1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_57c812979b812dd1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_57c812979b812dd1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_57c812979b812dd1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_57c812979b812dd1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_57c812979b812dd1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_57c812979b812dd1)]
    fn rust_57c812979b812dd1(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_57c812979b812dd1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_57c812979b812dd1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_57C812979B812DD1,
        GROUP_NAME,
        "count_rust_a_z_a_z_57c812979b812dd1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_57c812979b812dd1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_57c812979b812dd1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_57c812979b812dd1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_57c812979b812dd1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_57c812979b812dd1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_57c812979b812dd1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_57c812979b812dd1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_57c812979b812dd1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_57c812979b812dd1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_57c812979b812dd1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_57c812979b812dd1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_57c812979b812dd1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_57c812979b812dd1)]
    fn reference_57c812979b812dd1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_57c812979b812dd1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7dc1417c7950746d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7DC1417C7950746D,
        GROUP_NAME,
        "count_python_a_z_7dc1417c7950746d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7dc1417c7950746d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7dc1417c7950746d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7dc1417c7950746d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7dc1417c7950746d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7dc1417c7950746d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7dc1417c7950746d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7dc1417c7950746d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7dc1417c7950746d)]
    #[bench::space_run(args = (8usize), setup = setup_native_7dc1417c7950746d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7dc1417c7950746d)]
    #[bench::alternating(args = (10usize), setup = setup_native_7dc1417c7950746d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7dc1417c7950746d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7dc1417c7950746d)]
    fn native_7dc1417c7950746d(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7dc1417c7950746d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7dc1417c7950746d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7DC1417C7950746D, GROUP_NAME, "count_rust_a_z_7dc1417c7950746d")]
    #[bench::empty(args = (0usize), setup = setup_rust_7dc1417c7950746d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7dc1417c7950746d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7dc1417c7950746d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7dc1417c7950746d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7dc1417c7950746d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7dc1417c7950746d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7dc1417c7950746d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7dc1417c7950746d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7dc1417c7950746d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7dc1417c7950746d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7dc1417c7950746d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7dc1417c7950746d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7dc1417c7950746d)]
    fn rust_7dc1417c7950746d(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7dc1417c7950746d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7dc1417c7950746d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7DC1417C7950746D,
        GROUP_NAME,
        "count_rust_a_z_7dc1417c7950746d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7dc1417c7950746d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7dc1417c7950746d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7dc1417c7950746d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7dc1417c7950746d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7dc1417c7950746d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7dc1417c7950746d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7dc1417c7950746d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7dc1417c7950746d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7dc1417c7950746d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7dc1417c7950746d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7dc1417c7950746d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7dc1417c7950746d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7dc1417c7950746d)]
    fn reference_7dc1417c7950746d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7dc1417c7950746d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5f6e9fdd7415b25f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5F6E9FDD7415B25F,
        GROUP_NAME,
        "count_rust_jan_feb_mar_apr_5f6e9fdd7415b25f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5f6e9fdd7415b25f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5f6e9fdd7415b25f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5f6e9fdd7415b25f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5f6e9fdd7415b25f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5f6e9fdd7415b25f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5f6e9fdd7415b25f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5f6e9fdd7415b25f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5f6e9fdd7415b25f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5f6e9fdd7415b25f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5f6e9fdd7415b25f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5f6e9fdd7415b25f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5f6e9fdd7415b25f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5f6e9fdd7415b25f)]
    fn rust_5f6e9fdd7415b25f(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5f6e9fdd7415b25f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5f6e9fdd7415b25f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5F6E9FDD7415B25F,
        GROUP_NAME,
        "count_rust_jan_feb_mar_apr_5f6e9fdd7415b25f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5f6e9fdd7415b25f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5f6e9fdd7415b25f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5f6e9fdd7415b25f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5f6e9fdd7415b25f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5f6e9fdd7415b25f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5f6e9fdd7415b25f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5f6e9fdd7415b25f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5f6e9fdd7415b25f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5f6e9fdd7415b25f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5f6e9fdd7415b25f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5f6e9fdd7415b25f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5f6e9fdd7415b25f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5f6e9fdd7415b25f)]
    fn reference_5f6e9fdd7415b25f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5f6e9fdd7415b25f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3190747402df609e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3190747402DF609E,
        GROUP_NAME,
        "count_rust_landroid_support_lcom_action_3190747402df609e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3190747402df609e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3190747402df609e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3190747402df609e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3190747402df609e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3190747402df609e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3190747402df609e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3190747402df609e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3190747402df609e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3190747402df609e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3190747402df609e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3190747402df609e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3190747402df609e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3190747402df609e)]
    fn rust_3190747402df609e(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3190747402df609e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3190747402df609e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3190747402DF609E,
        GROUP_NAME,
        "count_rust_landroid_support_lcom_action_3190747402df609e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3190747402df609e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3190747402df609e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3190747402df609e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3190747402df609e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3190747402df609e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3190747402df609e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3190747402df609e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3190747402df609e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3190747402df609e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3190747402df609e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3190747402df609e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3190747402df609e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3190747402df609e)]
    fn reference_3190747402df609e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3190747402df609e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_585eda2cf8955a04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_585EDA2CF8955A04,
        GROUP_NAME,
        "count_rust_a_za_z_file_585eda2cf8955a04"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_585eda2cf8955a04)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_585eda2cf8955a04)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_585eda2cf8955a04)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_585eda2cf8955a04)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_585eda2cf8955a04)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_585eda2cf8955a04)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_585eda2cf8955a04)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_585eda2cf8955a04)]
    #[bench::space_run(args = (8usize), setup = setup_rust_585eda2cf8955a04)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_585eda2cf8955a04)]
    #[bench::alternating(args = (10usize), setup = setup_rust_585eda2cf8955a04)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_585eda2cf8955a04)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_585eda2cf8955a04)]
    fn rust_585eda2cf8955a04(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_585eda2cf8955a04"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_585eda2cf8955a04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_585EDA2CF8955A04,
        GROUP_NAME,
        "count_rust_a_za_z_file_585eda2cf8955a04"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_585eda2cf8955a04)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_585eda2cf8955a04)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_585eda2cf8955a04)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_585eda2cf8955a04)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_585eda2cf8955a04)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_585eda2cf8955a04)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_585eda2cf8955a04)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_585eda2cf8955a04)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_585eda2cf8955a04)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_585eda2cf8955a04)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_585eda2cf8955a04)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_585eda2cf8955a04)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_585eda2cf8955a04)]
    fn reference_585eda2cf8955a04(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_585eda2cf8955a04"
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
                criterion::BenchmarkId::new(NATIVE_5CE5369435088E07.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5ce5369435088e07(regime);
                    bencher.iter(|| native_5ce5369435088e07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5CE5369435088E07.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5ce5369435088e07(regime);
                    bencher.iter(|| rust_5ce5369435088e07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5CE5369435088E07.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ce5369435088e07(regime);
                    bencher.iter(|| reference_5ce5369435088e07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F1E55F13B57F8508.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f1e55f13b57f8508(regime);
                    bencher.iter(|| native_f1e55f13b57f8508(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F1E55F13B57F8508.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f1e55f13b57f8508(regime);
                    bencher.iter(|| rust_f1e55f13b57f8508(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F1E55F13B57F8508.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f1e55f13b57f8508(regime);
                    bencher.iter(|| reference_f1e55f13b57f8508(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_72890DF5D4E5CAD4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_72890df5d4e5cad4(regime);
                    bencher.iter(|| native_72890df5d4e5cad4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_72890DF5D4E5CAD4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_72890df5d4e5cad4(regime);
                    bencher.iter(|| rust_72890df5d4e5cad4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_72890DF5D4E5CAD4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_72890df5d4e5cad4(regime);
                    bencher.iter(|| reference_72890df5d4e5cad4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A7BF22D0A4BA18B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a7bf22d0a4ba18b1(regime);
                    bencher.iter(|| rust_a7bf22d0a4ba18b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A7BF22D0A4BA18B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a7bf22d0a4ba18b1(regime);
                    bencher.iter(|| reference_a7bf22d0a4ba18b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9E2219CCC7FEF99A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9e2219ccc7fef99a(regime);
                    bencher.iter(|| native_9e2219ccc7fef99a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9E2219CCC7FEF99A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9e2219ccc7fef99a(regime);
                    bencher.iter(|| rust_9e2219ccc7fef99a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9E2219CCC7FEF99A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9e2219ccc7fef99a(regime);
                    bencher.iter(|| reference_9e2219ccc7fef99a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EA37078F33569D3C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ea37078f33569d3c(regime);
                    bencher.iter(|| native_ea37078f33569d3c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EA37078F33569D3C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ea37078f33569d3c(regime);
                    bencher.iter(|| rust_ea37078f33569d3c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EA37078F33569D3C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ea37078f33569d3c(regime);
                    bencher.iter(|| reference_ea37078f33569d3c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F6DDD80868DEBAB0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f6ddd80868debab0(regime);
                    bencher.iter(|| native_f6ddd80868debab0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F6DDD80868DEBAB0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f6ddd80868debab0(regime);
                    bencher.iter(|| rust_f6ddd80868debab0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F6DDD80868DEBAB0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f6ddd80868debab0(regime);
                    bencher.iter(|| reference_f6ddd80868debab0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_33610CC6F3E0B9C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_33610cc6f3e0b9c8(regime);
                    bencher.iter(|| rust_33610cc6f3e0b9c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_33610CC6F3E0B9C8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_33610cc6f3e0b9c8(regime);
                    bencher.iter(|| reference_33610cc6f3e0b9c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BCB34BB582A1DC28.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bcb34bb582a1dc28(regime);
                    bencher.iter(|| rust_bcb34bb582a1dc28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BCB34BB582A1DC28.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bcb34bb582a1dc28(regime);
                    bencher.iter(|| reference_bcb34bb582a1dc28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A09A3B785838D0C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a09a3b785838d0c4(regime);
                    bencher.iter(|| native_a09a3b785838d0c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A09A3B785838D0C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a09a3b785838d0c4(regime);
                    bencher.iter(|| rust_a09a3b785838d0c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A09A3B785838D0C4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a09a3b785838d0c4(regime);
                    bencher.iter(|| reference_a09a3b785838d0c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9887D4509FD94CB3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9887d4509fd94cb3(regime);
                    bencher.iter(|| native_9887d4509fd94cb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9887D4509FD94CB3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9887d4509fd94cb3(regime);
                    bencher.iter(|| rust_9887d4509fd94cb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9887D4509FD94CB3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9887d4509fd94cb3(regime);
                    bencher.iter(|| reference_9887d4509fd94cb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CEFA8CE78B2834CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cefa8ce78b2834cf(regime);
                    bencher.iter(|| native_cefa8ce78b2834cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CEFA8CE78B2834CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cefa8ce78b2834cf(regime);
                    bencher.iter(|| rust_cefa8ce78b2834cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CEFA8CE78B2834CF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cefa8ce78b2834cf(regime);
                    bencher.iter(|| reference_cefa8ce78b2834cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_115A07E5F61BF959.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_115a07e5f61bf959(regime);
                    bencher.iter(|| native_115a07e5f61bf959(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_115A07E5F61BF959.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_115a07e5f61bf959(regime);
                    bencher.iter(|| rust_115a07e5f61bf959(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_115A07E5F61BF959.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_115a07e5f61bf959(regime);
                    bencher.iter(|| reference_115a07e5f61bf959(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6E0E7553027070D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6e0e7553027070d5(regime);
                    bencher.iter(|| rust_6e0e7553027070d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6E0E7553027070D5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6e0e7553027070d5(regime);
                    bencher.iter(|| reference_6e0e7553027070d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C1B740B7AA40F47B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c1b740b7aa40f47b(regime);
                    bencher.iter(|| rust_c1b740b7aa40f47b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C1B740B7AA40F47B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c1b740b7aa40f47b(regime);
                    bencher.iter(|| reference_c1b740b7aa40f47b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AFB8F1A5806112C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_afb8f1a5806112c9(regime);
                    bencher.iter(|| rust_afb8f1a5806112c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AFB8F1A5806112C9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_afb8f1a5806112c9(regime);
                    bencher.iter(|| reference_afb8f1a5806112c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6834F7327F9DBCCF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6834f7327f9dbccf(regime);
                    bencher.iter(|| rust_6834f7327f9dbccf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6834F7327F9DBCCF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6834f7327f9dbccf(regime);
                    bencher.iter(|| reference_6834f7327f9dbccf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8DB3D0DC683167C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8db3d0dc683167c6(regime);
                    bencher.iter(|| rust_8db3d0dc683167c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8DB3D0DC683167C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8db3d0dc683167c6(regime);
                    bencher.iter(|| reference_8db3d0dc683167c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_57343525B4A3449F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_57343525b4a3449f(regime);
                    bencher.iter(|| rust_57343525b4a3449f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_57343525B4A3449F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_57343525b4a3449f(regime);
                    bencher.iter(|| reference_57343525b4a3449f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1442BECCE6279C09.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1442becce6279c09(regime);
                    bencher.iter(|| rust_1442becce6279c09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1442BECCE6279C09.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1442becce6279c09(regime);
                    bencher.iter(|| reference_1442becce6279c09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_40565F761F51B7E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_40565f761f51b7e1(regime);
                    bencher.iter(|| rust_40565f761f51b7e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_40565F761F51B7E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_40565f761f51b7e1(regime);
                    bencher.iter(|| reference_40565f761f51b7e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7BDE067C424DC7D7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7bde067c424dc7d7(regime);
                    bencher.iter(|| rust_7bde067c424dc7d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7BDE067C424DC7D7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7bde067c424dc7d7(regime);
                    bencher.iter(|| reference_7bde067c424dc7d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B510B7B2F82A33EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b510b7b2f82a33ec(regime);
                    bencher.iter(|| rust_b510b7b2f82a33ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B510B7B2F82A33EC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b510b7b2f82a33ec(regime);
                    bencher.iter(|| reference_b510b7b2f82a33ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_756305A6149E96E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_756305a6149e96e6(regime);
                    bencher.iter(|| rust_756305a6149e96e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_756305A6149E96E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_756305a6149e96e6(regime);
                    bencher.iter(|| reference_756305a6149e96e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5F8E28310DF027C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5f8e28310df027c5(regime);
                    bencher.iter(|| rust_5f8e28310df027c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5F8E28310DF027C5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5f8e28310df027c5(regime);
                    bencher.iter(|| reference_5f8e28310df027c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F1365B628811250B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f1365b628811250b(regime);
                    bencher.iter(|| rust_f1365b628811250b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F1365B628811250B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f1365b628811250b(regime);
                    bencher.iter(|| reference_f1365b628811250b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A0D4B154787E4EBF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a0d4b154787e4ebf(regime);
                    bencher.iter(|| rust_a0d4b154787e4ebf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A0D4B154787E4EBF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a0d4b154787e4ebf(regime);
                    bencher.iter(|| reference_a0d4b154787e4ebf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_57C812979B812DD1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_57c812979b812dd1(regime);
                    bencher.iter(|| native_57c812979b812dd1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_57C812979B812DD1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_57c812979b812dd1(regime);
                    bencher.iter(|| rust_57c812979b812dd1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_57C812979B812DD1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_57c812979b812dd1(regime);
                    bencher.iter(|| reference_57c812979b812dd1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7DC1417C7950746D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7dc1417c7950746d(regime);
                    bencher.iter(|| native_7dc1417c7950746d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7DC1417C7950746D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7dc1417c7950746d(regime);
                    bencher.iter(|| rust_7dc1417c7950746d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7DC1417C7950746D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7dc1417c7950746d(regime);
                    bencher.iter(|| reference_7dc1417c7950746d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5F6E9FDD7415B25F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5f6e9fdd7415b25f(regime);
                    bencher.iter(|| rust_5f6e9fdd7415b25f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5F6E9FDD7415B25F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5f6e9fdd7415b25f(regime);
                    bencher.iter(|| reference_5f6e9fdd7415b25f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3190747402DF609E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3190747402df609e(regime);
                    bencher.iter(|| rust_3190747402df609e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3190747402DF609E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3190747402df609e(regime);
                    bencher.iter(|| reference_3190747402df609e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_585EDA2CF8955A04.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_585eda2cf8955a04(regime);
                    bencher.iter(|| rust_585eda2cf8955a04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_585EDA2CF8955A04.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_585eda2cf8955a04(regime);
                    bencher.iter(|| reference_585eda2cf8955a04(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_5CE5369435088E07 , RUST_5CE5369435088E07 , REFERENCE_5CE5369435088E07 , NATIVE_F1E55F13B57F8508 , RUST_F1E55F13B57F8508 , REFERENCE_F1E55F13B57F8508 , NATIVE_72890DF5D4E5CAD4 , RUST_72890DF5D4E5CAD4 , REFERENCE_72890DF5D4E5CAD4 , RUST_A7BF22D0A4BA18B1 , REFERENCE_A7BF22D0A4BA18B1 , NATIVE_9E2219CCC7FEF99A , RUST_9E2219CCC7FEF99A , REFERENCE_9E2219CCC7FEF99A , NATIVE_EA37078F33569D3C , RUST_EA37078F33569D3C , REFERENCE_EA37078F33569D3C , NATIVE_F6DDD80868DEBAB0 , RUST_F6DDD80868DEBAB0 , REFERENCE_F6DDD80868DEBAB0 , RUST_33610CC6F3E0B9C8 , REFERENCE_33610CC6F3E0B9C8 , RUST_BCB34BB582A1DC28 , REFERENCE_BCB34BB582A1DC28 , NATIVE_A09A3B785838D0C4 , RUST_A09A3B785838D0C4 , REFERENCE_A09A3B785838D0C4 , NATIVE_9887D4509FD94CB3 , RUST_9887D4509FD94CB3 , REFERENCE_9887D4509FD94CB3 , NATIVE_CEFA8CE78B2834CF , RUST_CEFA8CE78B2834CF , REFERENCE_CEFA8CE78B2834CF , NATIVE_115A07E5F61BF959 , RUST_115A07E5F61BF959 , REFERENCE_115A07E5F61BF959 , RUST_6E0E7553027070D5 , REFERENCE_6E0E7553027070D5 , RUST_C1B740B7AA40F47B , REFERENCE_C1B740B7AA40F47B , RUST_AFB8F1A5806112C9 , REFERENCE_AFB8F1A5806112C9 , RUST_6834F7327F9DBCCF , REFERENCE_6834F7327F9DBCCF , RUST_8DB3D0DC683167C6 , REFERENCE_8DB3D0DC683167C6 , RUST_57343525B4A3449F , REFERENCE_57343525B4A3449F , RUST_1442BECCE6279C09 , REFERENCE_1442BECCE6279C09 , RUST_40565F761F51B7E1 , REFERENCE_40565F761F51B7E1 , RUST_7BDE067C424DC7D7 , REFERENCE_7BDE067C424DC7D7 , RUST_B510B7B2F82A33EC , REFERENCE_B510B7B2F82A33EC , RUST_756305A6149E96E6 , REFERENCE_756305A6149E96E6 , RUST_5F8E28310DF027C5 , REFERENCE_5F8E28310DF027C5 , RUST_F1365B628811250B , REFERENCE_F1365B628811250B , RUST_A0D4B154787E4EBF , REFERENCE_A0D4B154787E4EBF , NATIVE_57C812979B812DD1 , RUST_57C812979B812DD1 , REFERENCE_57C812979B812DD1 , NATIVE_7DC1417C7950746D , RUST_7DC1417C7950746D , REFERENCE_7DC1417C7950746D , RUST_5F6E9FDD7415B25F , REFERENCE_5F6E9FDD7415B25F , RUST_3190747402DF609E , REFERENCE_3190747402DF609E , RUST_585EDA2CF8955A04 , REFERENCE_585EDA2CF8955A04] , } , } ,);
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
