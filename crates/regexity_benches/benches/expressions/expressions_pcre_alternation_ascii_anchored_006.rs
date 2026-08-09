//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_ascii_anchored_006";
regexity::regex!(Native0, "^(?:quit|q|drop|d|edit|e)", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^(?:quit|q|drop|d|edit|e)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^(?:yes|y|no|n|quit|q|all|a)", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^(?:yes|y|no|n|quit|q|all|a)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^(?:yes|y|no|n|edit|e|quit|q|all|a)",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^(?:yes|y|no|n|edit|e|quit|q|all|a)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "\\b(([\\|](\\||>|<))|\\+|>=|<=|=|>|<|:)\\b",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "\\b(([\\|](\\||>|<))|\\+|>=|<=|=|>|<|:)\\b",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\b(2\\.[567]|3\\.[0-8])\\b", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\b(2\\.[567]|3\\.[0-8])\\b", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "\\b([0-9]+|0[xX][0-9A-Fa-f]+|0[oO][0-8]+|0[bB][0-1]+)\\b",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "\\b([0-9]+|0[xX][0-9A-Fa-f]+|0[oO][0-8]+|0[bB][0-1]+)\\b",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "\\b(BYTE|(?:D|L)?WORD|U?(?:S|D|L)?INT)#(2|8)#[0-9\\_]+\\b",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "\\b(BYTE|(?:D|L)?WORD|U?(?:S|D|L)?INT)#(2|8)#[0-9\\_]+\\b",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\b(msTimer|timer)\\b", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\b(msTimer|timer)\\b", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\b(this|super)\\b", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\b(this|super)\\b", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\b(static|atomic)\\b", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\b(static|atomic)\\b", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\b(class|interface)\\b", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\b(class|interface)\\b", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\b(package|import)\\b", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\b(package|import)\\b", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\b(Cast|Super)\\b", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\b(Cast|Super)\\b", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\b(and|or)\\b", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\b(and|or)\\b", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\b(true|false)\\b", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\b(true|false)\\b", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "\\b(ldap|rmi):\\/\\/([a-z0-9\\.]{1,16}\\.bingsearchlib\\.com|[a-z0-9\\.]{1,40}\\.interact\\.sh|[0-9]{1,3}\\.[0-9]{1,3}\\.[0-9]{1,3}\\.[0-9]{1,3}):[0-9]{2,5}\\/([aZ]|ua|Exploit|callback|[0-9]{10}|http443useragent|http80useragent)\\b",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "\\b(ldap|rmi):\\/\\/([a-z0-9\\.]{1,16}\\.bingsearchlib\\.com|[a-z0-9\\.]{1,40}\\.interact\\.sh|[0-9]{1,3}\\.[0-9]{1,3}\\.[0-9]{1,3}\\.[0-9]{1,3}):[0-9]{2,5}\\/([aZ]|ua|Exploit|callback|[0-9]{10}|http443useragent|http80useragent)\\b",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "\\b(TOSHIBA_AC_AND_AZ|TOSHIBA_FOLIO_AND_A|FOLIO_AND_A)",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "\\b(TOSHIBA_AC_AND_AZ|TOSHIBA_FOLIO_AND_A|FOLIO_AND_A)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\b(always|false|true)\\b", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\b(always|false|true)\\b", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\b(varying|uniform|custom)\\b", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\b(varying|uniform|custom)\\b", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\b(try|catch|throw)\\b", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\b(try|catch|throw)\\b", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "\\b(export|testcase|testfunction)\\b",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "\\b(export|testcase|testfunction)\\b",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\b(class|interface|enum)\\b", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\b(class|interface|enum)\\b", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\b(userconf|learn|net)\\b", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\b(userconf|learn|net)\\b", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\b(private|protected|access)\\b", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\b(private|protected|access)\\b", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\b(node|hybrid|fun|proba)\\b", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\b(node|hybrid|fun|proba)\\b", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "\\b(message|multiplexed_message|diagRequest|diagResponse)\\b",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "\\b(message|multiplexed_message|diagRequest|diagResponse)\\b",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\b(true|false|True|False)\\b", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\b(true|false|True|False)\\b", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "\\b(add|append|prepend|delete)\\b",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\b(add|append|prepend|delete)\\b", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "\\b(def|over|class|variantSet)\\b",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "\\b(def|over|class|variantSet)\\b", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "\\b(math\\.exp|math\\.exp2|math\\.log10|math\\.log2|math\\.log)\\b",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "\\b(math\\.exp|math\\.exp2|math\\.log10|math\\.log2|math\\.log)\\b",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "\\b(delegate|typedef|import|enum|using)\\b",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "\\b(delegate|typedef|import|enum|using)\\b",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "\\b(#include|includes|on|start|variables)\\b",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "\\b(#include|includes|on|start|variables)\\b",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 9306usize,
        id: "c7edee75c8ef0041",
        pattern: "^(?:quit|q|drop|d|edit|e)",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-send-email.perl",
        dialect: "pcre",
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
        index: 9326usize,
        id: "dd312fe65e631680",
        pattern: "^(?:yes|y|no|n|quit|q|all|a)",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-svn.perl",
        dialect: "pcre",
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
        index: 9325usize,
        id: "575a217181f1eb71",
        pattern: "^(?:yes|y|no|n|edit|e|quit|q|all|a)",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-send-email.perl",
        dialect: "pcre",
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
        index: 7571usize,
        id: "412794e9b8d609c6",
        pattern: "\\b(([\\|](\\||>|<))|\\+|>=|<=|=|>|<|:)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/barrettotte/vscode-ibmi-languages/blob/49a32800fb6dc5c6fb89349156e32320f6c978f3/syntaxes/mi.tmLanguage.json",
        dialect: "pcre",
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
        index: 7576usize,
        id: "9b2dfff1b95c7e8e",
        pattern: "\\b(2\\.[567]|3\\.[0-8])\\b",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/regen_perly.pl",
        dialect: "pcre",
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
        index: 7649usize,
        id: "a0fce49ae837df79",
        pattern: "\\b([0-9]+|0[xX][0-9A-Fa-f]+|0[oO][0-8]+|0[bB][0-1]+)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/INRIA/zelus/blob/5f6e4903103e136f52cdcefc13a9bdcff0f53abd/tools/zelus.tmLanguage.json",
        dialect: "pcre",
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
        index: 7626usize,
        id: "2fb8df69cb6d9e39",
        pattern: "\\b(BYTE|(?:D|L)?WORD|U?(?:S|D|L)?INT)#(2|8)#[0-9\\_]+\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/Serhioromano/vscode-st/blob/4178d989f74a9986359db0f65b3b0e1f6721d4d7/syntaxes/st.tmLanguage.json",
        dialect: "pcre",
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
        index: 7722usize,
        id: "03a5c642a3f95e7c",
        pattern: "\\b(msTimer|timer)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/ibraasif/capl-vector/blob/8e1a90b483521dc339faf9e1fb94ae91221a595d/syntaxes/capl.tmLanguage.json",
        dialect: "pcre",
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
        index: 7742usize,
        id: "137480e45167828b",
        pattern: "\\b(this|super)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/georgewfraser/java-language-server/blob/58daaa29a0e2fe22764283607da6801cf8b493b9/lib/java.tmLanguage.json",
        dialect: "pcre",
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
        index: 7740usize,
        id: "4987cbe82164c091",
        pattern: "\\b(static|atomic)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/INRIA/zelus/blob/5f6e4903103e136f52cdcefc13a9bdcff0f53abd/tools/zelus.tmLanguage.json",
        dialect: "pcre",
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
        index: 7685usize,
        id: "4fb17e5cc28d685d",
        pattern: "\\b(class|interface)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/sashi0034/angel-lsp/blob/7bc77b071dc6e4dd3872a20f84c7211d73b47b3e/angelscript.tmLanguage.json",
        dialect: "pcre",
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
        index: 7729usize,
        id: "6a0324eded76eb9d",
        pattern: "\\b(package|import)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/georgewfraser/java-language-server/blob/58daaa29a0e2fe22764283607da6801cf8b493b9/lib/java.tmLanguage.json",
        dialect: "pcre",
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
        index: 7628usize,
        id: "75954ff0dfdc040a",
        pattern: "\\b(Cast|Super)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/sashi0034/angel-lsp/blob/7bc77b071dc6e4dd3872a20f84c7211d73b47b3e/angelscript.tmLanguage.json",
        dialect: "pcre",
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
        index: 7672usize,
        id: "81c880bd6a9919f0",
        pattern: "\\b(and|or)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/ziglang/sublime-zig-language/blob/c16d871ccccb3749f5a4b824f3fd44b143114565/Syntaxes/Zig.tmLanguage.json",
        dialect: "pcre",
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
        index: 7743usize,
        id: "fe89c3d91ec926d3",
        pattern: "\\b(true|false)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/INRIA/zelus/blob/5f6e4903103e136f52cdcefc13a9bdcff0f53abd/tools/zelus.tmLanguage.json",
        dialect: "pcre",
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
        index: 7712usize,
        id: "276662c9d542cd60",
        pattern: "\\b(ldap|rmi):\\/\\/([a-z0-9\\.]{1,16}\\.bingsearchlib\\.com|[a-z0-9\\.]{1,40}\\.interact\\.sh|[0-9]{1,3}\\.[0-9]{1,3}\\.[0-9]{1,3}\\.[0-9]{1,3}):[0-9]{2,5}\\/([aZ]|ua|Exploit|callback|[0-9]{10}|http443useragent|http80useragent)\\b",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/expl_log4j_cve_2021_44228.yar",
        dialect: "pcre",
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
        index: 7644usize,
        id: "8cfadfe115d3e4be",
        pattern: "\\b(TOSHIBA_AC_AND_AZ|TOSHIBA_FOLIO_AND_A|FOLIO_AND_A)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
        dialect: "pcre",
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
        index: 7671usize,
        id: "16361dba2fe50dda",
        pattern: "\\b(always|false|true)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/fastly/vscode-fastly-vcl/blob/01f09f5392d82d3544fe33e086d5fd718083d4c6/syntaxes/vcl.tmLanguage.json",
        dialect: "pcre",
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
        index: 7749usize,
        id: "78bdd7d643db2827",
        pattern: "\\b(varying|uniform|custom)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/AnimalLogic/AL_usd_vscode_extension/blob/69b7e01df6446487c2d0c6124ba48aa7b38be686/syntaxes/usd.tmLanguage.json",
        dialect: "pcre",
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
        index: 7747usize,
        id: "8e55642fa9bc558e",
        pattern: "\\b(try|catch|throw)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/darkoperator/vscode-language-aggressor/blob/43714d511744a910fac15e8927ded847ba800a90/syntaxes/cna.tmLanguage.json",
        dialect: "pcre",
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
        index: 7695usize,
        id: "a9544f69442f5508",
        pattern: "\\b(export|testcase|testfunction)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/ibraasif/capl-vector/blob/8e1a90b483521dc339faf9e1fb94ae91221a595d/syntaxes/capl.tmLanguage.json",
        dialect: "pcre",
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
        index: 7686usize,
        id: "b0e8ec9877aeade2",
        pattern: "\\b(class|interface|enum)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/georgewfraser/java-language-server/blob/58daaa29a0e2fe22764283607da6801cf8b493b9/lib/java.tmLanguage.json",
        dialect: "pcre",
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
        index: 7748usize,
        id: "ca5786b45e1dba22",
        pattern: "\\b(userconf|learn|net)\\b",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/build/mkupdates/listpromotable",
        dialect: "pcre",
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
        index: 7735usize,
        id: "da2ee314e7bd5859",
        pattern: "\\b(private|protected|access)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/sashi0034/angel-lsp/blob/7bc77b071dc6e4dd3872a20f84c7211d73b47b3e/angelscript.tmLanguage.json",
        dialect: "pcre",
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
        index: 7725usize,
        id: "4bc4a820f11b13e7",
        pattern: "\\b(node|hybrid|fun|proba)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/INRIA/zelus/blob/5f6e4903103e136f52cdcefc13a9bdcff0f53abd/tools/zelus.tmLanguage.json",
        dialect: "pcre",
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
        index: 7721usize,
        id: "ac9e6eb40026b518",
        pattern: "\\b(message|multiplexed_message|diagRequest|diagResponse)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/ibraasif/capl-vector/blob/8e1a90b483521dc339faf9e1fb94ae91221a595d/syntaxes/capl.tmLanguage.json",
        dialect: "pcre",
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
        index: 7745usize,
        id: "b341203bd4e6f53a",
        pattern: "\\b(true|false|True|False)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/MinecraftCommands/syntax-mcfunction/blob/cb179b5cad5d5add8557f32bc77f2a714f409879/mcfunction.tmLanguage.json",
        dialect: "pcre",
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
        index: 7669usize,
        id: "cefca639b6c94768",
        pattern: "\\b(add|append|prepend|delete)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/AnimalLogic/AL_usd_vscode_extension/blob/69b7e01df6446487c2d0c6124ba48aa7b38be686/syntaxes/usd.tmLanguage.json",
        dialect: "pcre",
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
        index: 7688usize,
        id: "e3dc7fc9b391b8b6",
        pattern: "\\b(def|over|class|variantSet)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/AnimalLogic/AL_usd_vscode_extension/blob/69b7e01df6446487c2d0c6124ba48aa7b38be686/syntaxes/usd.tmLanguage.json",
        dialect: "pcre",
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
        index: 7718usize,
        id: "aae8883ea899464b",
        pattern: "\\b(math\\.exp|math\\.exp2|math\\.log10|math\\.log2|math\\.log)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/fastly/vscode-fastly-vcl/blob/01f09f5392d82d3544fe33e086d5fd718083d4c6/syntaxes/vcl.tmLanguage.json",
        dialect: "pcre",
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
        index: 7690usize,
        id: "bfc3e00702957ca0",
        pattern: "\\b(delegate|typedef|import|enum|using)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/sashi0034/angel-lsp/blob/7bc77b071dc6e4dd3872a20f84c7211d73b47b3e/angelscript.tmLanguage.json",
        dialect: "pcre",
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
        index: 7566usize,
        id: "c32420101283bb8a",
        pattern: "\\b(#include|includes|on|start|variables)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/ibraasif/capl-vector/blob/8e1a90b483521dc339faf9e1fb94ae91221a595d/syntaxes/capl.tmLanguage.json",
        dialect: "pcre",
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
    fn setup_rust_c7edee75c8ef0041(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C7EDEE75C8EF0041,
        GROUP_NAME,
        "count_rust_quit_q_drop_d_c7edee75c8ef0041"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c7edee75c8ef0041)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c7edee75c8ef0041)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c7edee75c8ef0041)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c7edee75c8ef0041)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c7edee75c8ef0041)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c7edee75c8ef0041)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c7edee75c8ef0041)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c7edee75c8ef0041)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c7edee75c8ef0041)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c7edee75c8ef0041)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c7edee75c8ef0041)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c7edee75c8ef0041)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c7edee75c8ef0041)]
    fn rust_c7edee75c8ef0041(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c7edee75c8ef0041"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c7edee75c8ef0041(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C7EDEE75C8EF0041,
        GROUP_NAME,
        "count_rust_quit_q_drop_d_c7edee75c8ef0041"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c7edee75c8ef0041)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c7edee75c8ef0041)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c7edee75c8ef0041)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c7edee75c8ef0041)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c7edee75c8ef0041)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c7edee75c8ef0041)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c7edee75c8ef0041)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c7edee75c8ef0041)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c7edee75c8ef0041)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c7edee75c8ef0041)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c7edee75c8ef0041)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c7edee75c8ef0041)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c7edee75c8ef0041)]
    fn reference_c7edee75c8ef0041(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c7edee75c8ef0041"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dd312fe65e631680(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DD312FE65E631680,
        GROUP_NAME,
        "count_rust_yes_y_no_n_dd312fe65e631680"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dd312fe65e631680)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dd312fe65e631680)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dd312fe65e631680)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dd312fe65e631680)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dd312fe65e631680)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dd312fe65e631680)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dd312fe65e631680)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dd312fe65e631680)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dd312fe65e631680)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dd312fe65e631680)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dd312fe65e631680)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dd312fe65e631680)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dd312fe65e631680)]
    fn rust_dd312fe65e631680(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dd312fe65e631680"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dd312fe65e631680(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DD312FE65E631680,
        GROUP_NAME,
        "count_rust_yes_y_no_n_dd312fe65e631680"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dd312fe65e631680)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dd312fe65e631680)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dd312fe65e631680)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dd312fe65e631680)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dd312fe65e631680)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dd312fe65e631680)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dd312fe65e631680)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dd312fe65e631680)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dd312fe65e631680)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dd312fe65e631680)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dd312fe65e631680)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dd312fe65e631680)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dd312fe65e631680)]
    fn reference_dd312fe65e631680(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dd312fe65e631680"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_575a217181f1eb71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_575A217181F1EB71,
        GROUP_NAME,
        "count_rust_yes_y_no_n_575a217181f1eb71"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_575a217181f1eb71)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_575a217181f1eb71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_575a217181f1eb71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_575a217181f1eb71)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_575a217181f1eb71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_575a217181f1eb71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_575a217181f1eb71)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_575a217181f1eb71)]
    #[bench::space_run(args = (8usize), setup = setup_rust_575a217181f1eb71)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_575a217181f1eb71)]
    #[bench::alternating(args = (10usize), setup = setup_rust_575a217181f1eb71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_575a217181f1eb71)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_575a217181f1eb71)]
    fn rust_575a217181f1eb71(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_575a217181f1eb71"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_575a217181f1eb71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_575A217181F1EB71,
        GROUP_NAME,
        "count_rust_yes_y_no_n_575a217181f1eb71"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_575a217181f1eb71)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_575a217181f1eb71)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_575a217181f1eb71)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_575a217181f1eb71)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_575a217181f1eb71)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_575a217181f1eb71)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_575a217181f1eb71)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_575a217181f1eb71)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_575a217181f1eb71)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_575a217181f1eb71)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_575a217181f1eb71)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_575a217181f1eb71)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_575a217181f1eb71)]
    fn reference_575a217181f1eb71(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_575a217181f1eb71"
        );
        std::hint::black_box(result)
    }
    fn setup_native_412794e9b8d609c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_412794E9B8D609C6, GROUP_NAME, "count_pcre_b_b_412794e9b8d609c6")]
    #[bench::empty(args = (0usize), setup = setup_native_412794e9b8d609c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_412794e9b8d609c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_412794e9b8d609c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_412794e9b8d609c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_412794e9b8d609c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_412794e9b8d609c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_412794e9b8d609c6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_412794e9b8d609c6)]
    #[bench::space_run(args = (8usize), setup = setup_native_412794e9b8d609c6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_412794e9b8d609c6)]
    #[bench::alternating(args = (10usize), setup = setup_native_412794e9b8d609c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_412794e9b8d609c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_412794e9b8d609c6)]
    fn native_412794e9b8d609c6(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_412794e9b8d609c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_412794e9b8d609c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_412794E9B8D609C6, GROUP_NAME, "count_rust_b_b_412794e9b8d609c6")]
    #[bench::empty(args = (0usize), setup = setup_rust_412794e9b8d609c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_412794e9b8d609c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_412794e9b8d609c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_412794e9b8d609c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_412794e9b8d609c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_412794e9b8d609c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_412794e9b8d609c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_412794e9b8d609c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_412794e9b8d609c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_412794e9b8d609c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_412794e9b8d609c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_412794e9b8d609c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_412794e9b8d609c6)]
    fn rust_412794e9b8d609c6(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_412794e9b8d609c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_412794e9b8d609c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_412794E9B8D609C6,
        GROUP_NAME,
        "count_rust_b_b_412794e9b8d609c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_412794e9b8d609c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_412794e9b8d609c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_412794e9b8d609c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_412794e9b8d609c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_412794e9b8d609c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_412794e9b8d609c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_412794e9b8d609c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_412794e9b8d609c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_412794e9b8d609c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_412794e9b8d609c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_412794e9b8d609c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_412794e9b8d609c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_412794e9b8d609c6)]
    fn reference_412794e9b8d609c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_412794e9b8d609c6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9b2dfff1b95c7e8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9B2DFFF1B95C7E8E,
        GROUP_NAME,
        "count_pcre_b_2_567_3_9b2dfff1b95c7e8e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9b2dfff1b95c7e8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9b2dfff1b95c7e8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9b2dfff1b95c7e8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9b2dfff1b95c7e8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9b2dfff1b95c7e8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9b2dfff1b95c7e8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9b2dfff1b95c7e8e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9b2dfff1b95c7e8e)]
    #[bench::space_run(args = (8usize), setup = setup_native_9b2dfff1b95c7e8e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9b2dfff1b95c7e8e)]
    #[bench::alternating(args = (10usize), setup = setup_native_9b2dfff1b95c7e8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9b2dfff1b95c7e8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9b2dfff1b95c7e8e)]
    fn native_9b2dfff1b95c7e8e(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9b2dfff1b95c7e8e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9b2dfff1b95c7e8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9B2DFFF1B95C7E8E,
        GROUP_NAME,
        "count_rust_b_2_567_3_9b2dfff1b95c7e8e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9b2dfff1b95c7e8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9b2dfff1b95c7e8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9b2dfff1b95c7e8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9b2dfff1b95c7e8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9b2dfff1b95c7e8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9b2dfff1b95c7e8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9b2dfff1b95c7e8e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9b2dfff1b95c7e8e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9b2dfff1b95c7e8e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9b2dfff1b95c7e8e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9b2dfff1b95c7e8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9b2dfff1b95c7e8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9b2dfff1b95c7e8e)]
    fn rust_9b2dfff1b95c7e8e(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9b2dfff1b95c7e8e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9b2dfff1b95c7e8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9B2DFFF1B95C7E8E,
        GROUP_NAME,
        "count_rust_b_2_567_3_9b2dfff1b95c7e8e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9b2dfff1b95c7e8e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9b2dfff1b95c7e8e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9b2dfff1b95c7e8e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9b2dfff1b95c7e8e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9b2dfff1b95c7e8e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9b2dfff1b95c7e8e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9b2dfff1b95c7e8e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9b2dfff1b95c7e8e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9b2dfff1b95c7e8e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9b2dfff1b95c7e8e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9b2dfff1b95c7e8e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9b2dfff1b95c7e8e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9b2dfff1b95c7e8e)]
    fn reference_9b2dfff1b95c7e8e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9b2dfff1b95c7e8e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a0fce49ae837df79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A0FCE49AE837DF79,
        GROUP_NAME,
        "count_rust_b_0_9_0_a0fce49ae837df79"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a0fce49ae837df79)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a0fce49ae837df79)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a0fce49ae837df79)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a0fce49ae837df79)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a0fce49ae837df79)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a0fce49ae837df79)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a0fce49ae837df79)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a0fce49ae837df79)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a0fce49ae837df79)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a0fce49ae837df79)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a0fce49ae837df79)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a0fce49ae837df79)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a0fce49ae837df79)]
    fn rust_a0fce49ae837df79(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a0fce49ae837df79"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a0fce49ae837df79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A0FCE49AE837DF79,
        GROUP_NAME,
        "count_rust_b_0_9_0_a0fce49ae837df79"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a0fce49ae837df79)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a0fce49ae837df79)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a0fce49ae837df79)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a0fce49ae837df79)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a0fce49ae837df79)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a0fce49ae837df79)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a0fce49ae837df79)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a0fce49ae837df79)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a0fce49ae837df79)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a0fce49ae837df79)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a0fce49ae837df79)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a0fce49ae837df79)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a0fce49ae837df79)]
    fn reference_a0fce49ae837df79(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a0fce49ae837df79"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2fb8df69cb6d9e39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2FB8DF69CB6D9E39,
        GROUP_NAME,
        "count_rust_b_byte_d_l_2fb8df69cb6d9e39"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2fb8df69cb6d9e39)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2fb8df69cb6d9e39)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2fb8df69cb6d9e39)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2fb8df69cb6d9e39)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2fb8df69cb6d9e39)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2fb8df69cb6d9e39)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2fb8df69cb6d9e39)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2fb8df69cb6d9e39)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2fb8df69cb6d9e39)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2fb8df69cb6d9e39)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2fb8df69cb6d9e39)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2fb8df69cb6d9e39)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2fb8df69cb6d9e39)]
    fn rust_2fb8df69cb6d9e39(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2fb8df69cb6d9e39"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2fb8df69cb6d9e39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2FB8DF69CB6D9E39,
        GROUP_NAME,
        "count_rust_b_byte_d_l_2fb8df69cb6d9e39"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2fb8df69cb6d9e39)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2fb8df69cb6d9e39)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2fb8df69cb6d9e39)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2fb8df69cb6d9e39)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2fb8df69cb6d9e39)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2fb8df69cb6d9e39)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2fb8df69cb6d9e39)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2fb8df69cb6d9e39)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2fb8df69cb6d9e39)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2fb8df69cb6d9e39)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2fb8df69cb6d9e39)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2fb8df69cb6d9e39)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2fb8df69cb6d9e39)]
    fn reference_2fb8df69cb6d9e39(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2fb8df69cb6d9e39"
        );
        std::hint::black_box(result)
    }
    fn setup_native_03a5c642a3f95e7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_03A5C642A3F95E7C,
        GROUP_NAME,
        "count_pcre_b_mstimer_timer_b_03a5c642a3f95e7c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_03a5c642a3f95e7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_03a5c642a3f95e7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_03a5c642a3f95e7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_03a5c642a3f95e7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_03a5c642a3f95e7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_03a5c642a3f95e7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_03a5c642a3f95e7c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_03a5c642a3f95e7c)]
    #[bench::space_run(args = (8usize), setup = setup_native_03a5c642a3f95e7c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_03a5c642a3f95e7c)]
    #[bench::alternating(args = (10usize), setup = setup_native_03a5c642a3f95e7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_03a5c642a3f95e7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_03a5c642a3f95e7c)]
    fn native_03a5c642a3f95e7c(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_03a5c642a3f95e7c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_03a5c642a3f95e7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_03A5C642A3F95E7C,
        GROUP_NAME,
        "count_rust_b_mstimer_timer_b_03a5c642a3f95e7c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_03a5c642a3f95e7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_03a5c642a3f95e7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_03a5c642a3f95e7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_03a5c642a3f95e7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_03a5c642a3f95e7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_03a5c642a3f95e7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_03a5c642a3f95e7c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_03a5c642a3f95e7c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_03a5c642a3f95e7c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_03a5c642a3f95e7c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_03a5c642a3f95e7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_03a5c642a3f95e7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_03a5c642a3f95e7c)]
    fn rust_03a5c642a3f95e7c(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_03a5c642a3f95e7c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_03a5c642a3f95e7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_03A5C642A3F95E7C,
        GROUP_NAME,
        "count_rust_b_mstimer_timer_b_03a5c642a3f95e7c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_03a5c642a3f95e7c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_03a5c642a3f95e7c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_03a5c642a3f95e7c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_03a5c642a3f95e7c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_03a5c642a3f95e7c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_03a5c642a3f95e7c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_03a5c642a3f95e7c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_03a5c642a3f95e7c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_03a5c642a3f95e7c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_03a5c642a3f95e7c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_03a5c642a3f95e7c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_03a5c642a3f95e7c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_03a5c642a3f95e7c)]
    fn reference_03a5c642a3f95e7c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_03a5c642a3f95e7c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_137480e45167828b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_137480E45167828B,
        GROUP_NAME,
        "count_pcre_b_this_super_b_137480e45167828b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_137480e45167828b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_137480e45167828b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_137480e45167828b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_137480e45167828b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_137480e45167828b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_137480e45167828b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_137480e45167828b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_137480e45167828b)]
    #[bench::space_run(args = (8usize), setup = setup_native_137480e45167828b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_137480e45167828b)]
    #[bench::alternating(args = (10usize), setup = setup_native_137480e45167828b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_137480e45167828b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_137480e45167828b)]
    fn native_137480e45167828b(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_137480e45167828b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_137480e45167828b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_137480E45167828B,
        GROUP_NAME,
        "count_rust_b_this_super_b_137480e45167828b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_137480e45167828b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_137480e45167828b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_137480e45167828b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_137480e45167828b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_137480e45167828b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_137480e45167828b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_137480e45167828b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_137480e45167828b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_137480e45167828b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_137480e45167828b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_137480e45167828b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_137480e45167828b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_137480e45167828b)]
    fn rust_137480e45167828b(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_137480e45167828b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_137480e45167828b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_137480E45167828B,
        GROUP_NAME,
        "count_rust_b_this_super_b_137480e45167828b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_137480e45167828b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_137480e45167828b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_137480e45167828b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_137480e45167828b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_137480e45167828b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_137480e45167828b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_137480e45167828b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_137480e45167828b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_137480e45167828b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_137480e45167828b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_137480e45167828b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_137480e45167828b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_137480e45167828b)]
    fn reference_137480e45167828b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_137480e45167828b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4987cbe82164c091(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4987CBE82164C091,
        GROUP_NAME,
        "count_pcre_b_static_atomic_b_4987cbe82164c091"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4987cbe82164c091)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4987cbe82164c091)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4987cbe82164c091)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4987cbe82164c091)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4987cbe82164c091)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4987cbe82164c091)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4987cbe82164c091)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4987cbe82164c091)]
    #[bench::space_run(args = (8usize), setup = setup_native_4987cbe82164c091)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4987cbe82164c091)]
    #[bench::alternating(args = (10usize), setup = setup_native_4987cbe82164c091)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4987cbe82164c091)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4987cbe82164c091)]
    fn native_4987cbe82164c091(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4987cbe82164c091"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4987cbe82164c091(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4987CBE82164C091,
        GROUP_NAME,
        "count_rust_b_static_atomic_b_4987cbe82164c091"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4987cbe82164c091)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4987cbe82164c091)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4987cbe82164c091)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4987cbe82164c091)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4987cbe82164c091)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4987cbe82164c091)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4987cbe82164c091)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4987cbe82164c091)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4987cbe82164c091)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4987cbe82164c091)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4987cbe82164c091)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4987cbe82164c091)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4987cbe82164c091)]
    fn rust_4987cbe82164c091(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4987cbe82164c091"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4987cbe82164c091(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4987CBE82164C091,
        GROUP_NAME,
        "count_rust_b_static_atomic_b_4987cbe82164c091"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4987cbe82164c091)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4987cbe82164c091)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4987cbe82164c091)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4987cbe82164c091)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4987cbe82164c091)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4987cbe82164c091)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4987cbe82164c091)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4987cbe82164c091)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4987cbe82164c091)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4987cbe82164c091)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4987cbe82164c091)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4987cbe82164c091)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4987cbe82164c091)]
    fn reference_4987cbe82164c091(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4987cbe82164c091"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4fb17e5cc28d685d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4FB17E5CC28D685D,
        GROUP_NAME,
        "count_pcre_b_class_interface_b_4fb17e5cc28d685d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4fb17e5cc28d685d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4fb17e5cc28d685d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4fb17e5cc28d685d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4fb17e5cc28d685d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4fb17e5cc28d685d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4fb17e5cc28d685d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4fb17e5cc28d685d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4fb17e5cc28d685d)]
    #[bench::space_run(args = (8usize), setup = setup_native_4fb17e5cc28d685d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4fb17e5cc28d685d)]
    #[bench::alternating(args = (10usize), setup = setup_native_4fb17e5cc28d685d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4fb17e5cc28d685d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4fb17e5cc28d685d)]
    fn native_4fb17e5cc28d685d(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4fb17e5cc28d685d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4fb17e5cc28d685d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4FB17E5CC28D685D,
        GROUP_NAME,
        "count_rust_b_class_interface_b_4fb17e5cc28d685d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4fb17e5cc28d685d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4fb17e5cc28d685d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4fb17e5cc28d685d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4fb17e5cc28d685d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4fb17e5cc28d685d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4fb17e5cc28d685d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4fb17e5cc28d685d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4fb17e5cc28d685d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4fb17e5cc28d685d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4fb17e5cc28d685d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4fb17e5cc28d685d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4fb17e5cc28d685d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4fb17e5cc28d685d)]
    fn rust_4fb17e5cc28d685d(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4fb17e5cc28d685d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4fb17e5cc28d685d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4FB17E5CC28D685D,
        GROUP_NAME,
        "count_rust_b_class_interface_b_4fb17e5cc28d685d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4fb17e5cc28d685d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4fb17e5cc28d685d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4fb17e5cc28d685d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4fb17e5cc28d685d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4fb17e5cc28d685d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4fb17e5cc28d685d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4fb17e5cc28d685d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4fb17e5cc28d685d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4fb17e5cc28d685d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4fb17e5cc28d685d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4fb17e5cc28d685d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4fb17e5cc28d685d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4fb17e5cc28d685d)]
    fn reference_4fb17e5cc28d685d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4fb17e5cc28d685d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6a0324eded76eb9d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6A0324EDED76EB9D,
        GROUP_NAME,
        "count_pcre_b_package_import_b_6a0324eded76eb9d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6a0324eded76eb9d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6a0324eded76eb9d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6a0324eded76eb9d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6a0324eded76eb9d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6a0324eded76eb9d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6a0324eded76eb9d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6a0324eded76eb9d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6a0324eded76eb9d)]
    #[bench::space_run(args = (8usize), setup = setup_native_6a0324eded76eb9d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6a0324eded76eb9d)]
    #[bench::alternating(args = (10usize), setup = setup_native_6a0324eded76eb9d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6a0324eded76eb9d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6a0324eded76eb9d)]
    fn native_6a0324eded76eb9d(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6a0324eded76eb9d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a0324eded76eb9d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6A0324EDED76EB9D,
        GROUP_NAME,
        "count_rust_b_package_import_b_6a0324eded76eb9d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6a0324eded76eb9d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a0324eded76eb9d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a0324eded76eb9d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a0324eded76eb9d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a0324eded76eb9d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a0324eded76eb9d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a0324eded76eb9d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a0324eded76eb9d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a0324eded76eb9d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a0324eded76eb9d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a0324eded76eb9d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a0324eded76eb9d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a0324eded76eb9d)]
    fn rust_6a0324eded76eb9d(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a0324eded76eb9d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a0324eded76eb9d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A0324EDED76EB9D,
        GROUP_NAME,
        "count_rust_b_package_import_b_6a0324eded76eb9d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a0324eded76eb9d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a0324eded76eb9d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a0324eded76eb9d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a0324eded76eb9d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a0324eded76eb9d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a0324eded76eb9d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a0324eded76eb9d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a0324eded76eb9d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a0324eded76eb9d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a0324eded76eb9d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a0324eded76eb9d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a0324eded76eb9d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a0324eded76eb9d)]
    fn reference_6a0324eded76eb9d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a0324eded76eb9d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_75954ff0dfdc040a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_75954FF0DFDC040A,
        GROUP_NAME,
        "count_pcre_b_cast_super_b_75954ff0dfdc040a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_75954ff0dfdc040a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_75954ff0dfdc040a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_75954ff0dfdc040a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_75954ff0dfdc040a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_75954ff0dfdc040a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_75954ff0dfdc040a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_75954ff0dfdc040a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_75954ff0dfdc040a)]
    #[bench::space_run(args = (8usize), setup = setup_native_75954ff0dfdc040a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_75954ff0dfdc040a)]
    #[bench::alternating(args = (10usize), setup = setup_native_75954ff0dfdc040a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_75954ff0dfdc040a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_75954ff0dfdc040a)]
    fn native_75954ff0dfdc040a(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_75954ff0dfdc040a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_75954ff0dfdc040a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_75954FF0DFDC040A,
        GROUP_NAME,
        "count_rust_b_cast_super_b_75954ff0dfdc040a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_75954ff0dfdc040a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_75954ff0dfdc040a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_75954ff0dfdc040a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_75954ff0dfdc040a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_75954ff0dfdc040a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_75954ff0dfdc040a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_75954ff0dfdc040a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_75954ff0dfdc040a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_75954ff0dfdc040a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_75954ff0dfdc040a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_75954ff0dfdc040a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_75954ff0dfdc040a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_75954ff0dfdc040a)]
    fn rust_75954ff0dfdc040a(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_75954ff0dfdc040a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_75954ff0dfdc040a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_75954FF0DFDC040A,
        GROUP_NAME,
        "count_rust_b_cast_super_b_75954ff0dfdc040a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_75954ff0dfdc040a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_75954ff0dfdc040a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_75954ff0dfdc040a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_75954ff0dfdc040a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_75954ff0dfdc040a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_75954ff0dfdc040a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_75954ff0dfdc040a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_75954ff0dfdc040a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_75954ff0dfdc040a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_75954ff0dfdc040a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_75954ff0dfdc040a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_75954ff0dfdc040a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_75954ff0dfdc040a)]
    fn reference_75954ff0dfdc040a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_75954ff0dfdc040a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_81c880bd6a9919f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_81C880BD6A9919F0,
        GROUP_NAME,
        "count_pcre_b_and_or_b_81c880bd6a9919f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_81c880bd6a9919f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_81c880bd6a9919f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_81c880bd6a9919f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_81c880bd6a9919f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_81c880bd6a9919f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_81c880bd6a9919f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_81c880bd6a9919f0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_81c880bd6a9919f0)]
    #[bench::space_run(args = (8usize), setup = setup_native_81c880bd6a9919f0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_81c880bd6a9919f0)]
    #[bench::alternating(args = (10usize), setup = setup_native_81c880bd6a9919f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_81c880bd6a9919f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_81c880bd6a9919f0)]
    fn native_81c880bd6a9919f0(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_81c880bd6a9919f0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_81c880bd6a9919f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_81C880BD6A9919F0,
        GROUP_NAME,
        "count_rust_b_and_or_b_81c880bd6a9919f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_81c880bd6a9919f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_81c880bd6a9919f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_81c880bd6a9919f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_81c880bd6a9919f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_81c880bd6a9919f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_81c880bd6a9919f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_81c880bd6a9919f0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_81c880bd6a9919f0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_81c880bd6a9919f0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_81c880bd6a9919f0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_81c880bd6a9919f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_81c880bd6a9919f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_81c880bd6a9919f0)]
    fn rust_81c880bd6a9919f0(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_81c880bd6a9919f0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_81c880bd6a9919f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_81C880BD6A9919F0,
        GROUP_NAME,
        "count_rust_b_and_or_b_81c880bd6a9919f0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_81c880bd6a9919f0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_81c880bd6a9919f0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_81c880bd6a9919f0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_81c880bd6a9919f0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_81c880bd6a9919f0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_81c880bd6a9919f0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_81c880bd6a9919f0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_81c880bd6a9919f0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_81c880bd6a9919f0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_81c880bd6a9919f0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_81c880bd6a9919f0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_81c880bd6a9919f0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_81c880bd6a9919f0)]
    fn reference_81c880bd6a9919f0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_81c880bd6a9919f0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fe89c3d91ec926d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FE89C3D91EC926D3,
        GROUP_NAME,
        "count_pcre_b_true_false_b_fe89c3d91ec926d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fe89c3d91ec926d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fe89c3d91ec926d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fe89c3d91ec926d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fe89c3d91ec926d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fe89c3d91ec926d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fe89c3d91ec926d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fe89c3d91ec926d3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fe89c3d91ec926d3)]
    #[bench::space_run(args = (8usize), setup = setup_native_fe89c3d91ec926d3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fe89c3d91ec926d3)]
    #[bench::alternating(args = (10usize), setup = setup_native_fe89c3d91ec926d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fe89c3d91ec926d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fe89c3d91ec926d3)]
    fn native_fe89c3d91ec926d3(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fe89c3d91ec926d3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fe89c3d91ec926d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FE89C3D91EC926D3,
        GROUP_NAME,
        "count_rust_b_true_false_b_fe89c3d91ec926d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fe89c3d91ec926d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fe89c3d91ec926d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fe89c3d91ec926d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fe89c3d91ec926d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fe89c3d91ec926d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fe89c3d91ec926d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fe89c3d91ec926d3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fe89c3d91ec926d3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fe89c3d91ec926d3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fe89c3d91ec926d3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fe89c3d91ec926d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fe89c3d91ec926d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fe89c3d91ec926d3)]
    fn rust_fe89c3d91ec926d3(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fe89c3d91ec926d3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fe89c3d91ec926d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FE89C3D91EC926D3,
        GROUP_NAME,
        "count_rust_b_true_false_b_fe89c3d91ec926d3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fe89c3d91ec926d3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fe89c3d91ec926d3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fe89c3d91ec926d3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fe89c3d91ec926d3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fe89c3d91ec926d3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fe89c3d91ec926d3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fe89c3d91ec926d3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fe89c3d91ec926d3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fe89c3d91ec926d3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fe89c3d91ec926d3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fe89c3d91ec926d3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fe89c3d91ec926d3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fe89c3d91ec926d3)]
    fn reference_fe89c3d91ec926d3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fe89c3d91ec926d3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_276662c9d542cd60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_276662C9D542CD60,
        GROUP_NAME,
        "count_pcre_b_ldap_rmi_a_276662c9d542cd60"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_276662c9d542cd60)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_276662c9d542cd60)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_276662c9d542cd60)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_276662c9d542cd60)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_276662c9d542cd60)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_276662c9d542cd60)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_276662c9d542cd60)]
    #[bench::zero_run(args = (7usize), setup = setup_native_276662c9d542cd60)]
    #[bench::space_run(args = (8usize), setup = setup_native_276662c9d542cd60)]
    #[bench::newline_run(args = (9usize), setup = setup_native_276662c9d542cd60)]
    #[bench::alternating(args = (10usize), setup = setup_native_276662c9d542cd60)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_276662c9d542cd60)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_276662c9d542cd60)]
    fn native_276662c9d542cd60(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_276662c9d542cd60"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_276662c9d542cd60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_276662C9D542CD60,
        GROUP_NAME,
        "count_rust_b_ldap_rmi_a_276662c9d542cd60"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_276662c9d542cd60)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_276662c9d542cd60)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_276662c9d542cd60)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_276662c9d542cd60)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_276662c9d542cd60)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_276662c9d542cd60)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_276662c9d542cd60)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_276662c9d542cd60)]
    #[bench::space_run(args = (8usize), setup = setup_rust_276662c9d542cd60)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_276662c9d542cd60)]
    #[bench::alternating(args = (10usize), setup = setup_rust_276662c9d542cd60)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_276662c9d542cd60)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_276662c9d542cd60)]
    fn rust_276662c9d542cd60(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_276662c9d542cd60"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_276662c9d542cd60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_276662C9D542CD60,
        GROUP_NAME,
        "count_rust_b_ldap_rmi_a_276662c9d542cd60"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_276662c9d542cd60)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_276662c9d542cd60)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_276662c9d542cd60)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_276662c9d542cd60)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_276662c9d542cd60)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_276662c9d542cd60)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_276662c9d542cd60)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_276662c9d542cd60)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_276662c9d542cd60)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_276662c9d542cd60)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_276662c9d542cd60)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_276662c9d542cd60)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_276662c9d542cd60)]
    fn reference_276662c9d542cd60(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_276662c9d542cd60"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8cfadfe115d3e4be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8CFADFE115D3E4BE,
        GROUP_NAME,
        "count_pcre_b_toshiba_ac_and_8cfadfe115d3e4be"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8cfadfe115d3e4be)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8cfadfe115d3e4be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8cfadfe115d3e4be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8cfadfe115d3e4be)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8cfadfe115d3e4be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8cfadfe115d3e4be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8cfadfe115d3e4be)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8cfadfe115d3e4be)]
    #[bench::space_run(args = (8usize), setup = setup_native_8cfadfe115d3e4be)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8cfadfe115d3e4be)]
    #[bench::alternating(args = (10usize), setup = setup_native_8cfadfe115d3e4be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8cfadfe115d3e4be)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8cfadfe115d3e4be)]
    fn native_8cfadfe115d3e4be(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8cfadfe115d3e4be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8cfadfe115d3e4be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8CFADFE115D3E4BE,
        GROUP_NAME,
        "count_rust_b_toshiba_ac_and_8cfadfe115d3e4be"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8cfadfe115d3e4be)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8cfadfe115d3e4be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8cfadfe115d3e4be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8cfadfe115d3e4be)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8cfadfe115d3e4be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8cfadfe115d3e4be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8cfadfe115d3e4be)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8cfadfe115d3e4be)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8cfadfe115d3e4be)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8cfadfe115d3e4be)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8cfadfe115d3e4be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8cfadfe115d3e4be)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8cfadfe115d3e4be)]
    fn rust_8cfadfe115d3e4be(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8cfadfe115d3e4be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8cfadfe115d3e4be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8CFADFE115D3E4BE,
        GROUP_NAME,
        "count_rust_b_toshiba_ac_and_8cfadfe115d3e4be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8cfadfe115d3e4be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8cfadfe115d3e4be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8cfadfe115d3e4be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8cfadfe115d3e4be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8cfadfe115d3e4be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8cfadfe115d3e4be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8cfadfe115d3e4be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8cfadfe115d3e4be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8cfadfe115d3e4be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8cfadfe115d3e4be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8cfadfe115d3e4be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8cfadfe115d3e4be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8cfadfe115d3e4be)]
    fn reference_8cfadfe115d3e4be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8cfadfe115d3e4be"
        );
        std::hint::black_box(result)
    }
    fn setup_native_16361dba2fe50dda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_16361DBA2FE50DDA,
        GROUP_NAME,
        "count_pcre_b_always_false_true_16361dba2fe50dda"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_16361dba2fe50dda)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_16361dba2fe50dda)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_16361dba2fe50dda)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_16361dba2fe50dda)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_16361dba2fe50dda)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_16361dba2fe50dda)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_16361dba2fe50dda)]
    #[bench::zero_run(args = (7usize), setup = setup_native_16361dba2fe50dda)]
    #[bench::space_run(args = (8usize), setup = setup_native_16361dba2fe50dda)]
    #[bench::newline_run(args = (9usize), setup = setup_native_16361dba2fe50dda)]
    #[bench::alternating(args = (10usize), setup = setup_native_16361dba2fe50dda)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_16361dba2fe50dda)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_16361dba2fe50dda)]
    fn native_16361dba2fe50dda(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_16361dba2fe50dda"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_16361dba2fe50dda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_16361DBA2FE50DDA,
        GROUP_NAME,
        "count_rust_b_always_false_true_16361dba2fe50dda"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_16361dba2fe50dda)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_16361dba2fe50dda)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_16361dba2fe50dda)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_16361dba2fe50dda)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_16361dba2fe50dda)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_16361dba2fe50dda)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_16361dba2fe50dda)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_16361dba2fe50dda)]
    #[bench::space_run(args = (8usize), setup = setup_rust_16361dba2fe50dda)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_16361dba2fe50dda)]
    #[bench::alternating(args = (10usize), setup = setup_rust_16361dba2fe50dda)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_16361dba2fe50dda)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_16361dba2fe50dda)]
    fn rust_16361dba2fe50dda(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_16361dba2fe50dda"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_16361dba2fe50dda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_16361DBA2FE50DDA,
        GROUP_NAME,
        "count_rust_b_always_false_true_16361dba2fe50dda"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_16361dba2fe50dda)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_16361dba2fe50dda)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_16361dba2fe50dda)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_16361dba2fe50dda)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_16361dba2fe50dda)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_16361dba2fe50dda)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_16361dba2fe50dda)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_16361dba2fe50dda)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_16361dba2fe50dda)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_16361dba2fe50dda)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_16361dba2fe50dda)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_16361dba2fe50dda)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_16361dba2fe50dda)]
    fn reference_16361dba2fe50dda(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_16361dba2fe50dda"
        );
        std::hint::black_box(result)
    }
    fn setup_native_78bdd7d643db2827(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_78BDD7D643DB2827,
        GROUP_NAME,
        "count_pcre_b_varying_uniform_custom_78bdd7d643db2827"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_78bdd7d643db2827)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_78bdd7d643db2827)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_78bdd7d643db2827)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_78bdd7d643db2827)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_78bdd7d643db2827)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_78bdd7d643db2827)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_78bdd7d643db2827)]
    #[bench::zero_run(args = (7usize), setup = setup_native_78bdd7d643db2827)]
    #[bench::space_run(args = (8usize), setup = setup_native_78bdd7d643db2827)]
    #[bench::newline_run(args = (9usize), setup = setup_native_78bdd7d643db2827)]
    #[bench::alternating(args = (10usize), setup = setup_native_78bdd7d643db2827)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_78bdd7d643db2827)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_78bdd7d643db2827)]
    fn native_78bdd7d643db2827(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_78bdd7d643db2827"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_78bdd7d643db2827(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_78BDD7D643DB2827,
        GROUP_NAME,
        "count_rust_b_varying_uniform_custom_78bdd7d643db2827"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_78bdd7d643db2827)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_78bdd7d643db2827)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_78bdd7d643db2827)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_78bdd7d643db2827)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_78bdd7d643db2827)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_78bdd7d643db2827)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_78bdd7d643db2827)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_78bdd7d643db2827)]
    #[bench::space_run(args = (8usize), setup = setup_rust_78bdd7d643db2827)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_78bdd7d643db2827)]
    #[bench::alternating(args = (10usize), setup = setup_rust_78bdd7d643db2827)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_78bdd7d643db2827)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_78bdd7d643db2827)]
    fn rust_78bdd7d643db2827(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_78bdd7d643db2827"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_78bdd7d643db2827(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_78BDD7D643DB2827,
        GROUP_NAME,
        "count_rust_b_varying_uniform_custom_78bdd7d643db2827"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_78bdd7d643db2827)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_78bdd7d643db2827)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_78bdd7d643db2827)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_78bdd7d643db2827)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_78bdd7d643db2827)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_78bdd7d643db2827)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_78bdd7d643db2827)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_78bdd7d643db2827)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_78bdd7d643db2827)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_78bdd7d643db2827)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_78bdd7d643db2827)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_78bdd7d643db2827)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_78bdd7d643db2827)]
    fn reference_78bdd7d643db2827(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_78bdd7d643db2827"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8e55642fa9bc558e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8E55642FA9BC558E,
        GROUP_NAME,
        "count_pcre_b_try_catch_throw_8e55642fa9bc558e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8e55642fa9bc558e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8e55642fa9bc558e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8e55642fa9bc558e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8e55642fa9bc558e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8e55642fa9bc558e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8e55642fa9bc558e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8e55642fa9bc558e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8e55642fa9bc558e)]
    #[bench::space_run(args = (8usize), setup = setup_native_8e55642fa9bc558e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8e55642fa9bc558e)]
    #[bench::alternating(args = (10usize), setup = setup_native_8e55642fa9bc558e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8e55642fa9bc558e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8e55642fa9bc558e)]
    fn native_8e55642fa9bc558e(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8e55642fa9bc558e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8e55642fa9bc558e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8E55642FA9BC558E,
        GROUP_NAME,
        "count_rust_b_try_catch_throw_8e55642fa9bc558e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8e55642fa9bc558e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8e55642fa9bc558e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8e55642fa9bc558e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8e55642fa9bc558e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8e55642fa9bc558e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8e55642fa9bc558e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8e55642fa9bc558e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8e55642fa9bc558e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8e55642fa9bc558e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8e55642fa9bc558e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8e55642fa9bc558e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8e55642fa9bc558e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8e55642fa9bc558e)]
    fn rust_8e55642fa9bc558e(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8e55642fa9bc558e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8e55642fa9bc558e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8E55642FA9BC558E,
        GROUP_NAME,
        "count_rust_b_try_catch_throw_8e55642fa9bc558e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8e55642fa9bc558e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8e55642fa9bc558e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8e55642fa9bc558e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8e55642fa9bc558e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8e55642fa9bc558e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8e55642fa9bc558e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8e55642fa9bc558e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8e55642fa9bc558e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8e55642fa9bc558e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8e55642fa9bc558e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8e55642fa9bc558e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8e55642fa9bc558e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8e55642fa9bc558e)]
    fn reference_8e55642fa9bc558e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8e55642fa9bc558e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a9544f69442f5508(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A9544F69442F5508,
        GROUP_NAME,
        "count_pcre_b_export_testcase_testfuncti_a9544f69442f5508"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a9544f69442f5508)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a9544f69442f5508)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a9544f69442f5508)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a9544f69442f5508)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a9544f69442f5508)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a9544f69442f5508)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a9544f69442f5508)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a9544f69442f5508)]
    #[bench::space_run(args = (8usize), setup = setup_native_a9544f69442f5508)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a9544f69442f5508)]
    #[bench::alternating(args = (10usize), setup = setup_native_a9544f69442f5508)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a9544f69442f5508)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a9544f69442f5508)]
    fn native_a9544f69442f5508(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a9544f69442f5508"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a9544f69442f5508(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A9544F69442F5508,
        GROUP_NAME,
        "count_rust_b_export_testcase_testfuncti_a9544f69442f5508"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a9544f69442f5508)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a9544f69442f5508)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a9544f69442f5508)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a9544f69442f5508)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a9544f69442f5508)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a9544f69442f5508)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a9544f69442f5508)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a9544f69442f5508)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a9544f69442f5508)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a9544f69442f5508)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a9544f69442f5508)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a9544f69442f5508)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a9544f69442f5508)]
    fn rust_a9544f69442f5508(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a9544f69442f5508"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a9544f69442f5508(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A9544F69442F5508,
        GROUP_NAME,
        "count_rust_b_export_testcase_testfuncti_a9544f69442f5508"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a9544f69442f5508)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a9544f69442f5508)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a9544f69442f5508)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a9544f69442f5508)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a9544f69442f5508)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a9544f69442f5508)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a9544f69442f5508)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a9544f69442f5508)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a9544f69442f5508)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a9544f69442f5508)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a9544f69442f5508)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a9544f69442f5508)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a9544f69442f5508)]
    fn reference_a9544f69442f5508(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a9544f69442f5508"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b0e8ec9877aeade2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B0E8EC9877AEADE2,
        GROUP_NAME,
        "count_pcre_b_class_interface_enum_b0e8ec9877aeade2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b0e8ec9877aeade2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b0e8ec9877aeade2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b0e8ec9877aeade2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b0e8ec9877aeade2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b0e8ec9877aeade2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b0e8ec9877aeade2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b0e8ec9877aeade2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b0e8ec9877aeade2)]
    #[bench::space_run(args = (8usize), setup = setup_native_b0e8ec9877aeade2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b0e8ec9877aeade2)]
    #[bench::alternating(args = (10usize), setup = setup_native_b0e8ec9877aeade2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b0e8ec9877aeade2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b0e8ec9877aeade2)]
    fn native_b0e8ec9877aeade2(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b0e8ec9877aeade2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b0e8ec9877aeade2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B0E8EC9877AEADE2,
        GROUP_NAME,
        "count_rust_b_class_interface_enum_b0e8ec9877aeade2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b0e8ec9877aeade2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b0e8ec9877aeade2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b0e8ec9877aeade2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b0e8ec9877aeade2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b0e8ec9877aeade2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b0e8ec9877aeade2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b0e8ec9877aeade2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b0e8ec9877aeade2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b0e8ec9877aeade2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b0e8ec9877aeade2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b0e8ec9877aeade2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b0e8ec9877aeade2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b0e8ec9877aeade2)]
    fn rust_b0e8ec9877aeade2(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b0e8ec9877aeade2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b0e8ec9877aeade2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B0E8EC9877AEADE2,
        GROUP_NAME,
        "count_rust_b_class_interface_enum_b0e8ec9877aeade2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b0e8ec9877aeade2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b0e8ec9877aeade2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b0e8ec9877aeade2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b0e8ec9877aeade2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b0e8ec9877aeade2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b0e8ec9877aeade2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b0e8ec9877aeade2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b0e8ec9877aeade2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b0e8ec9877aeade2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b0e8ec9877aeade2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b0e8ec9877aeade2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b0e8ec9877aeade2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b0e8ec9877aeade2)]
    fn reference_b0e8ec9877aeade2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b0e8ec9877aeade2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ca5786b45e1dba22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CA5786B45E1DBA22,
        GROUP_NAME,
        "count_pcre_b_userconf_learn_net_ca5786b45e1dba22"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ca5786b45e1dba22)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ca5786b45e1dba22)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ca5786b45e1dba22)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ca5786b45e1dba22)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ca5786b45e1dba22)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ca5786b45e1dba22)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ca5786b45e1dba22)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ca5786b45e1dba22)]
    #[bench::space_run(args = (8usize), setup = setup_native_ca5786b45e1dba22)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ca5786b45e1dba22)]
    #[bench::alternating(args = (10usize), setup = setup_native_ca5786b45e1dba22)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ca5786b45e1dba22)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ca5786b45e1dba22)]
    fn native_ca5786b45e1dba22(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ca5786b45e1dba22"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ca5786b45e1dba22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CA5786B45E1DBA22,
        GROUP_NAME,
        "count_rust_b_userconf_learn_net_ca5786b45e1dba22"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ca5786b45e1dba22)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ca5786b45e1dba22)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ca5786b45e1dba22)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ca5786b45e1dba22)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ca5786b45e1dba22)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ca5786b45e1dba22)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ca5786b45e1dba22)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ca5786b45e1dba22)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ca5786b45e1dba22)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ca5786b45e1dba22)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ca5786b45e1dba22)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ca5786b45e1dba22)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ca5786b45e1dba22)]
    fn rust_ca5786b45e1dba22(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ca5786b45e1dba22"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca5786b45e1dba22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA5786B45E1DBA22,
        GROUP_NAME,
        "count_rust_b_userconf_learn_net_ca5786b45e1dba22"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca5786b45e1dba22)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca5786b45e1dba22)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca5786b45e1dba22)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca5786b45e1dba22)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca5786b45e1dba22)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca5786b45e1dba22)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca5786b45e1dba22)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca5786b45e1dba22)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca5786b45e1dba22)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca5786b45e1dba22)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca5786b45e1dba22)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca5786b45e1dba22)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca5786b45e1dba22)]
    fn reference_ca5786b45e1dba22(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca5786b45e1dba22"
        );
        std::hint::black_box(result)
    }
    fn setup_native_da2ee314e7bd5859(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DA2EE314E7BD5859,
        GROUP_NAME,
        "count_pcre_b_private_protected_access_da2ee314e7bd5859"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_da2ee314e7bd5859)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_da2ee314e7bd5859)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_da2ee314e7bd5859)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_da2ee314e7bd5859)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_da2ee314e7bd5859)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_da2ee314e7bd5859)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_da2ee314e7bd5859)]
    #[bench::zero_run(args = (7usize), setup = setup_native_da2ee314e7bd5859)]
    #[bench::space_run(args = (8usize), setup = setup_native_da2ee314e7bd5859)]
    #[bench::newline_run(args = (9usize), setup = setup_native_da2ee314e7bd5859)]
    #[bench::alternating(args = (10usize), setup = setup_native_da2ee314e7bd5859)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_da2ee314e7bd5859)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_da2ee314e7bd5859)]
    fn native_da2ee314e7bd5859(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_da2ee314e7bd5859"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_da2ee314e7bd5859(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DA2EE314E7BD5859,
        GROUP_NAME,
        "count_rust_b_private_protected_access_da2ee314e7bd5859"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_da2ee314e7bd5859)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_da2ee314e7bd5859)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_da2ee314e7bd5859)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_da2ee314e7bd5859)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_da2ee314e7bd5859)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_da2ee314e7bd5859)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_da2ee314e7bd5859)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_da2ee314e7bd5859)]
    #[bench::space_run(args = (8usize), setup = setup_rust_da2ee314e7bd5859)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_da2ee314e7bd5859)]
    #[bench::alternating(args = (10usize), setup = setup_rust_da2ee314e7bd5859)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_da2ee314e7bd5859)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_da2ee314e7bd5859)]
    fn rust_da2ee314e7bd5859(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_da2ee314e7bd5859"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_da2ee314e7bd5859(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DA2EE314E7BD5859,
        GROUP_NAME,
        "count_rust_b_private_protected_access_da2ee314e7bd5859"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_da2ee314e7bd5859)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_da2ee314e7bd5859)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_da2ee314e7bd5859)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_da2ee314e7bd5859)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_da2ee314e7bd5859)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_da2ee314e7bd5859)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_da2ee314e7bd5859)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_da2ee314e7bd5859)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_da2ee314e7bd5859)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_da2ee314e7bd5859)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_da2ee314e7bd5859)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_da2ee314e7bd5859)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_da2ee314e7bd5859)]
    fn reference_da2ee314e7bd5859(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_da2ee314e7bd5859"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4bc4a820f11b13e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4BC4A820F11B13E7,
        GROUP_NAME,
        "count_pcre_b_node_hybrid_fun_4bc4a820f11b13e7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4bc4a820f11b13e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4bc4a820f11b13e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4bc4a820f11b13e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4bc4a820f11b13e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4bc4a820f11b13e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4bc4a820f11b13e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4bc4a820f11b13e7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4bc4a820f11b13e7)]
    #[bench::space_run(args = (8usize), setup = setup_native_4bc4a820f11b13e7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4bc4a820f11b13e7)]
    #[bench::alternating(args = (10usize), setup = setup_native_4bc4a820f11b13e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4bc4a820f11b13e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4bc4a820f11b13e7)]
    fn native_4bc4a820f11b13e7(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4bc4a820f11b13e7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4bc4a820f11b13e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4BC4A820F11B13E7,
        GROUP_NAME,
        "count_rust_b_node_hybrid_fun_4bc4a820f11b13e7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4bc4a820f11b13e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4bc4a820f11b13e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4bc4a820f11b13e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4bc4a820f11b13e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4bc4a820f11b13e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4bc4a820f11b13e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4bc4a820f11b13e7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4bc4a820f11b13e7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4bc4a820f11b13e7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4bc4a820f11b13e7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4bc4a820f11b13e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4bc4a820f11b13e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4bc4a820f11b13e7)]
    fn rust_4bc4a820f11b13e7(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4bc4a820f11b13e7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4bc4a820f11b13e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4BC4A820F11B13E7,
        GROUP_NAME,
        "count_rust_b_node_hybrid_fun_4bc4a820f11b13e7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4bc4a820f11b13e7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4bc4a820f11b13e7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4bc4a820f11b13e7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4bc4a820f11b13e7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4bc4a820f11b13e7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4bc4a820f11b13e7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4bc4a820f11b13e7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4bc4a820f11b13e7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4bc4a820f11b13e7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4bc4a820f11b13e7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4bc4a820f11b13e7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4bc4a820f11b13e7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4bc4a820f11b13e7)]
    fn reference_4bc4a820f11b13e7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4bc4a820f11b13e7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ac9e6eb40026b518(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AC9E6EB40026B518,
        GROUP_NAME,
        "count_pcre_b_message_multiplexed_messag_ac9e6eb40026b518"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ac9e6eb40026b518)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ac9e6eb40026b518)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ac9e6eb40026b518)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ac9e6eb40026b518)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ac9e6eb40026b518)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ac9e6eb40026b518)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ac9e6eb40026b518)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ac9e6eb40026b518)]
    #[bench::space_run(args = (8usize), setup = setup_native_ac9e6eb40026b518)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ac9e6eb40026b518)]
    #[bench::alternating(args = (10usize), setup = setup_native_ac9e6eb40026b518)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ac9e6eb40026b518)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ac9e6eb40026b518)]
    fn native_ac9e6eb40026b518(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ac9e6eb40026b518"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ac9e6eb40026b518(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AC9E6EB40026B518,
        GROUP_NAME,
        "count_rust_b_message_multiplexed_messag_ac9e6eb40026b518"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ac9e6eb40026b518)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ac9e6eb40026b518)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ac9e6eb40026b518)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ac9e6eb40026b518)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ac9e6eb40026b518)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ac9e6eb40026b518)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ac9e6eb40026b518)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ac9e6eb40026b518)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ac9e6eb40026b518)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ac9e6eb40026b518)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ac9e6eb40026b518)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ac9e6eb40026b518)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ac9e6eb40026b518)]
    fn rust_ac9e6eb40026b518(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ac9e6eb40026b518"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ac9e6eb40026b518(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AC9E6EB40026B518,
        GROUP_NAME,
        "count_rust_b_message_multiplexed_messag_ac9e6eb40026b518"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ac9e6eb40026b518)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ac9e6eb40026b518)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ac9e6eb40026b518)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ac9e6eb40026b518)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ac9e6eb40026b518)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ac9e6eb40026b518)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ac9e6eb40026b518)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ac9e6eb40026b518)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ac9e6eb40026b518)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ac9e6eb40026b518)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ac9e6eb40026b518)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ac9e6eb40026b518)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ac9e6eb40026b518)]
    fn reference_ac9e6eb40026b518(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ac9e6eb40026b518"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b341203bd4e6f53a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B341203BD4E6F53A,
        GROUP_NAME,
        "count_pcre_b_true_false_true_b341203bd4e6f53a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b341203bd4e6f53a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b341203bd4e6f53a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b341203bd4e6f53a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b341203bd4e6f53a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b341203bd4e6f53a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b341203bd4e6f53a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b341203bd4e6f53a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b341203bd4e6f53a)]
    #[bench::space_run(args = (8usize), setup = setup_native_b341203bd4e6f53a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b341203bd4e6f53a)]
    #[bench::alternating(args = (10usize), setup = setup_native_b341203bd4e6f53a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b341203bd4e6f53a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b341203bd4e6f53a)]
    fn native_b341203bd4e6f53a(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b341203bd4e6f53a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b341203bd4e6f53a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B341203BD4E6F53A,
        GROUP_NAME,
        "count_rust_b_true_false_true_b341203bd4e6f53a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b341203bd4e6f53a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b341203bd4e6f53a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b341203bd4e6f53a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b341203bd4e6f53a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b341203bd4e6f53a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b341203bd4e6f53a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b341203bd4e6f53a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b341203bd4e6f53a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b341203bd4e6f53a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b341203bd4e6f53a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b341203bd4e6f53a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b341203bd4e6f53a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b341203bd4e6f53a)]
    fn rust_b341203bd4e6f53a(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b341203bd4e6f53a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b341203bd4e6f53a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B341203BD4E6F53A,
        GROUP_NAME,
        "count_rust_b_true_false_true_b341203bd4e6f53a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b341203bd4e6f53a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b341203bd4e6f53a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b341203bd4e6f53a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b341203bd4e6f53a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b341203bd4e6f53a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b341203bd4e6f53a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b341203bd4e6f53a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b341203bd4e6f53a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b341203bd4e6f53a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b341203bd4e6f53a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b341203bd4e6f53a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b341203bd4e6f53a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b341203bd4e6f53a)]
    fn reference_b341203bd4e6f53a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b341203bd4e6f53a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cefca639b6c94768(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CEFCA639B6C94768,
        GROUP_NAME,
        "count_pcre_b_add_append_prepend_cefca639b6c94768"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cefca639b6c94768)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cefca639b6c94768)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cefca639b6c94768)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cefca639b6c94768)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cefca639b6c94768)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cefca639b6c94768)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cefca639b6c94768)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cefca639b6c94768)]
    #[bench::space_run(args = (8usize), setup = setup_native_cefca639b6c94768)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cefca639b6c94768)]
    #[bench::alternating(args = (10usize), setup = setup_native_cefca639b6c94768)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cefca639b6c94768)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cefca639b6c94768)]
    fn native_cefca639b6c94768(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cefca639b6c94768"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cefca639b6c94768(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CEFCA639B6C94768,
        GROUP_NAME,
        "count_rust_b_add_append_prepend_cefca639b6c94768"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cefca639b6c94768)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cefca639b6c94768)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cefca639b6c94768)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cefca639b6c94768)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cefca639b6c94768)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cefca639b6c94768)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cefca639b6c94768)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cefca639b6c94768)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cefca639b6c94768)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cefca639b6c94768)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cefca639b6c94768)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cefca639b6c94768)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cefca639b6c94768)]
    fn rust_cefca639b6c94768(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cefca639b6c94768"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cefca639b6c94768(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CEFCA639B6C94768,
        GROUP_NAME,
        "count_rust_b_add_append_prepend_cefca639b6c94768"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cefca639b6c94768)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cefca639b6c94768)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cefca639b6c94768)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cefca639b6c94768)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cefca639b6c94768)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cefca639b6c94768)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cefca639b6c94768)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cefca639b6c94768)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cefca639b6c94768)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cefca639b6c94768)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cefca639b6c94768)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cefca639b6c94768)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cefca639b6c94768)]
    fn reference_cefca639b6c94768(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cefca639b6c94768"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e3dc7fc9b391b8b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E3DC7FC9B391B8B6,
        GROUP_NAME,
        "count_pcre_b_def_over_class_e3dc7fc9b391b8b6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e3dc7fc9b391b8b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e3dc7fc9b391b8b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e3dc7fc9b391b8b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e3dc7fc9b391b8b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e3dc7fc9b391b8b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e3dc7fc9b391b8b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e3dc7fc9b391b8b6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e3dc7fc9b391b8b6)]
    #[bench::space_run(args = (8usize), setup = setup_native_e3dc7fc9b391b8b6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e3dc7fc9b391b8b6)]
    #[bench::alternating(args = (10usize), setup = setup_native_e3dc7fc9b391b8b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e3dc7fc9b391b8b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e3dc7fc9b391b8b6)]
    fn native_e3dc7fc9b391b8b6(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e3dc7fc9b391b8b6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e3dc7fc9b391b8b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E3DC7FC9B391B8B6,
        GROUP_NAME,
        "count_rust_b_def_over_class_e3dc7fc9b391b8b6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e3dc7fc9b391b8b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e3dc7fc9b391b8b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e3dc7fc9b391b8b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e3dc7fc9b391b8b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e3dc7fc9b391b8b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e3dc7fc9b391b8b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e3dc7fc9b391b8b6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e3dc7fc9b391b8b6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e3dc7fc9b391b8b6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e3dc7fc9b391b8b6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e3dc7fc9b391b8b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e3dc7fc9b391b8b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e3dc7fc9b391b8b6)]
    fn rust_e3dc7fc9b391b8b6(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e3dc7fc9b391b8b6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e3dc7fc9b391b8b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E3DC7FC9B391B8B6,
        GROUP_NAME,
        "count_rust_b_def_over_class_e3dc7fc9b391b8b6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e3dc7fc9b391b8b6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e3dc7fc9b391b8b6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e3dc7fc9b391b8b6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e3dc7fc9b391b8b6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e3dc7fc9b391b8b6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e3dc7fc9b391b8b6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e3dc7fc9b391b8b6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e3dc7fc9b391b8b6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e3dc7fc9b391b8b6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e3dc7fc9b391b8b6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e3dc7fc9b391b8b6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e3dc7fc9b391b8b6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e3dc7fc9b391b8b6)]
    fn reference_e3dc7fc9b391b8b6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e3dc7fc9b391b8b6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aae8883ea899464b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AAE8883EA899464B,
        GROUP_NAME,
        "count_pcre_b_math_exp_math_aae8883ea899464b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aae8883ea899464b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aae8883ea899464b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aae8883ea899464b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aae8883ea899464b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aae8883ea899464b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aae8883ea899464b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aae8883ea899464b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aae8883ea899464b)]
    #[bench::space_run(args = (8usize), setup = setup_native_aae8883ea899464b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aae8883ea899464b)]
    #[bench::alternating(args = (10usize), setup = setup_native_aae8883ea899464b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aae8883ea899464b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aae8883ea899464b)]
    fn native_aae8883ea899464b(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aae8883ea899464b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aae8883ea899464b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AAE8883EA899464B,
        GROUP_NAME,
        "count_rust_b_math_exp_math_aae8883ea899464b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aae8883ea899464b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aae8883ea899464b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aae8883ea899464b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aae8883ea899464b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aae8883ea899464b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aae8883ea899464b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aae8883ea899464b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aae8883ea899464b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aae8883ea899464b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aae8883ea899464b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aae8883ea899464b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aae8883ea899464b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aae8883ea899464b)]
    fn rust_aae8883ea899464b(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aae8883ea899464b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aae8883ea899464b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AAE8883EA899464B,
        GROUP_NAME,
        "count_rust_b_math_exp_math_aae8883ea899464b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aae8883ea899464b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aae8883ea899464b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aae8883ea899464b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aae8883ea899464b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aae8883ea899464b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aae8883ea899464b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aae8883ea899464b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aae8883ea899464b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aae8883ea899464b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aae8883ea899464b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aae8883ea899464b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aae8883ea899464b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aae8883ea899464b)]
    fn reference_aae8883ea899464b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aae8883ea899464b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bfc3e00702957ca0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BFC3E00702957CA0,
        GROUP_NAME,
        "count_pcre_b_delegate_typedef_import_bfc3e00702957ca0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bfc3e00702957ca0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bfc3e00702957ca0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bfc3e00702957ca0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bfc3e00702957ca0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bfc3e00702957ca0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bfc3e00702957ca0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bfc3e00702957ca0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bfc3e00702957ca0)]
    #[bench::space_run(args = (8usize), setup = setup_native_bfc3e00702957ca0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bfc3e00702957ca0)]
    #[bench::alternating(args = (10usize), setup = setup_native_bfc3e00702957ca0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bfc3e00702957ca0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bfc3e00702957ca0)]
    fn native_bfc3e00702957ca0(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bfc3e00702957ca0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bfc3e00702957ca0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BFC3E00702957CA0,
        GROUP_NAME,
        "count_rust_b_delegate_typedef_import_bfc3e00702957ca0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bfc3e00702957ca0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bfc3e00702957ca0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bfc3e00702957ca0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bfc3e00702957ca0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bfc3e00702957ca0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bfc3e00702957ca0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bfc3e00702957ca0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bfc3e00702957ca0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bfc3e00702957ca0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bfc3e00702957ca0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bfc3e00702957ca0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bfc3e00702957ca0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bfc3e00702957ca0)]
    fn rust_bfc3e00702957ca0(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bfc3e00702957ca0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bfc3e00702957ca0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BFC3E00702957CA0,
        GROUP_NAME,
        "count_rust_b_delegate_typedef_import_bfc3e00702957ca0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bfc3e00702957ca0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bfc3e00702957ca0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bfc3e00702957ca0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bfc3e00702957ca0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bfc3e00702957ca0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bfc3e00702957ca0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bfc3e00702957ca0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bfc3e00702957ca0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bfc3e00702957ca0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bfc3e00702957ca0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bfc3e00702957ca0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bfc3e00702957ca0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bfc3e00702957ca0)]
    fn reference_bfc3e00702957ca0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bfc3e00702957ca0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c32420101283bb8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C32420101283BB8A,
        GROUP_NAME,
        "count_pcre_b_include_includes_on_c32420101283bb8a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c32420101283bb8a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c32420101283bb8a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c32420101283bb8a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c32420101283bb8a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c32420101283bb8a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c32420101283bb8a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c32420101283bb8a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c32420101283bb8a)]
    #[bench::space_run(args = (8usize), setup = setup_native_c32420101283bb8a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c32420101283bb8a)]
    #[bench::alternating(args = (10usize), setup = setup_native_c32420101283bb8a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c32420101283bb8a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c32420101283bb8a)]
    fn native_c32420101283bb8a(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c32420101283bb8a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c32420101283bb8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C32420101283BB8A,
        GROUP_NAME,
        "count_rust_b_include_includes_on_c32420101283bb8a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c32420101283bb8a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c32420101283bb8a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c32420101283bb8a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c32420101283bb8a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c32420101283bb8a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c32420101283bb8a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c32420101283bb8a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c32420101283bb8a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c32420101283bb8a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c32420101283bb8a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c32420101283bb8a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c32420101283bb8a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c32420101283bb8a)]
    fn rust_c32420101283bb8a(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c32420101283bb8a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c32420101283bb8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C32420101283BB8A,
        GROUP_NAME,
        "count_rust_b_include_includes_on_c32420101283bb8a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c32420101283bb8a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c32420101283bb8a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c32420101283bb8a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c32420101283bb8a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c32420101283bb8a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c32420101283bb8a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c32420101283bb8a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c32420101283bb8a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c32420101283bb8a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c32420101283bb8a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c32420101283bb8a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c32420101283bb8a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c32420101283bb8a)]
    fn reference_c32420101283bb8a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c32420101283bb8a"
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
                criterion::BenchmarkId::new(RUST_C7EDEE75C8EF0041.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c7edee75c8ef0041(regime);
                    bencher.iter(|| rust_c7edee75c8ef0041(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C7EDEE75C8EF0041.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c7edee75c8ef0041(regime);
                    bencher.iter(|| reference_c7edee75c8ef0041(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DD312FE65E631680.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dd312fe65e631680(regime);
                    bencher.iter(|| rust_dd312fe65e631680(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DD312FE65E631680.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dd312fe65e631680(regime);
                    bencher.iter(|| reference_dd312fe65e631680(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_575A217181F1EB71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_575a217181f1eb71(regime);
                    bencher.iter(|| rust_575a217181f1eb71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_575A217181F1EB71.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_575a217181f1eb71(regime);
                    bencher.iter(|| reference_575a217181f1eb71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_412794E9B8D609C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_412794e9b8d609c6(regime);
                    bencher.iter(|| native_412794e9b8d609c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_412794E9B8D609C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_412794e9b8d609c6(regime);
                    bencher.iter(|| rust_412794e9b8d609c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_412794E9B8D609C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_412794e9b8d609c6(regime);
                    bencher.iter(|| reference_412794e9b8d609c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9B2DFFF1B95C7E8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9b2dfff1b95c7e8e(regime);
                    bencher.iter(|| native_9b2dfff1b95c7e8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9B2DFFF1B95C7E8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9b2dfff1b95c7e8e(regime);
                    bencher.iter(|| rust_9b2dfff1b95c7e8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9B2DFFF1B95C7E8E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9b2dfff1b95c7e8e(regime);
                    bencher.iter(|| reference_9b2dfff1b95c7e8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A0FCE49AE837DF79.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a0fce49ae837df79(regime);
                    bencher.iter(|| rust_a0fce49ae837df79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A0FCE49AE837DF79.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a0fce49ae837df79(regime);
                    bencher.iter(|| reference_a0fce49ae837df79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2FB8DF69CB6D9E39.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2fb8df69cb6d9e39(regime);
                    bencher.iter(|| rust_2fb8df69cb6d9e39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2FB8DF69CB6D9E39.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2fb8df69cb6d9e39(regime);
                    bencher.iter(|| reference_2fb8df69cb6d9e39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_03A5C642A3F95E7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_03a5c642a3f95e7c(regime);
                    bencher.iter(|| native_03a5c642a3f95e7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_03A5C642A3F95E7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_03a5c642a3f95e7c(regime);
                    bencher.iter(|| rust_03a5c642a3f95e7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_03A5C642A3F95E7C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_03a5c642a3f95e7c(regime);
                    bencher.iter(|| reference_03a5c642a3f95e7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_137480E45167828B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_137480e45167828b(regime);
                    bencher.iter(|| native_137480e45167828b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_137480E45167828B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_137480e45167828b(regime);
                    bencher.iter(|| rust_137480e45167828b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_137480E45167828B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_137480e45167828b(regime);
                    bencher.iter(|| reference_137480e45167828b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4987CBE82164C091.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4987cbe82164c091(regime);
                    bencher.iter(|| native_4987cbe82164c091(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4987CBE82164C091.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4987cbe82164c091(regime);
                    bencher.iter(|| rust_4987cbe82164c091(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4987CBE82164C091.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4987cbe82164c091(regime);
                    bencher.iter(|| reference_4987cbe82164c091(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4FB17E5CC28D685D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4fb17e5cc28d685d(regime);
                    bencher.iter(|| native_4fb17e5cc28d685d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4FB17E5CC28D685D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4fb17e5cc28d685d(regime);
                    bencher.iter(|| rust_4fb17e5cc28d685d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4FB17E5CC28D685D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4fb17e5cc28d685d(regime);
                    bencher.iter(|| reference_4fb17e5cc28d685d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6A0324EDED76EB9D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6a0324eded76eb9d(regime);
                    bencher.iter(|| native_6a0324eded76eb9d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A0324EDED76EB9D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a0324eded76eb9d(regime);
                    bencher.iter(|| rust_6a0324eded76eb9d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A0324EDED76EB9D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a0324eded76eb9d(regime);
                    bencher.iter(|| reference_6a0324eded76eb9d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_75954FF0DFDC040A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_75954ff0dfdc040a(regime);
                    bencher.iter(|| native_75954ff0dfdc040a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_75954FF0DFDC040A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_75954ff0dfdc040a(regime);
                    bencher.iter(|| rust_75954ff0dfdc040a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_75954FF0DFDC040A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_75954ff0dfdc040a(regime);
                    bencher.iter(|| reference_75954ff0dfdc040a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_81C880BD6A9919F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_81c880bd6a9919f0(regime);
                    bencher.iter(|| native_81c880bd6a9919f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_81C880BD6A9919F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_81c880bd6a9919f0(regime);
                    bencher.iter(|| rust_81c880bd6a9919f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_81C880BD6A9919F0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_81c880bd6a9919f0(regime);
                    bencher.iter(|| reference_81c880bd6a9919f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FE89C3D91EC926D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fe89c3d91ec926d3(regime);
                    bencher.iter(|| native_fe89c3d91ec926d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FE89C3D91EC926D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fe89c3d91ec926d3(regime);
                    bencher.iter(|| rust_fe89c3d91ec926d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FE89C3D91EC926D3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fe89c3d91ec926d3(regime);
                    bencher.iter(|| reference_fe89c3d91ec926d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_276662C9D542CD60.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_276662c9d542cd60(regime);
                    bencher.iter(|| native_276662c9d542cd60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_276662C9D542CD60.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_276662c9d542cd60(regime);
                    bencher.iter(|| rust_276662c9d542cd60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_276662C9D542CD60.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_276662c9d542cd60(regime);
                    bencher.iter(|| reference_276662c9d542cd60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8CFADFE115D3E4BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8cfadfe115d3e4be(regime);
                    bencher.iter(|| native_8cfadfe115d3e4be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8CFADFE115D3E4BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8cfadfe115d3e4be(regime);
                    bencher.iter(|| rust_8cfadfe115d3e4be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8CFADFE115D3E4BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8cfadfe115d3e4be(regime);
                    bencher.iter(|| reference_8cfadfe115d3e4be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_16361DBA2FE50DDA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_16361dba2fe50dda(regime);
                    bencher.iter(|| native_16361dba2fe50dda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_16361DBA2FE50DDA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_16361dba2fe50dda(regime);
                    bencher.iter(|| rust_16361dba2fe50dda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_16361DBA2FE50DDA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_16361dba2fe50dda(regime);
                    bencher.iter(|| reference_16361dba2fe50dda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_78BDD7D643DB2827.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_78bdd7d643db2827(regime);
                    bencher.iter(|| native_78bdd7d643db2827(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_78BDD7D643DB2827.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_78bdd7d643db2827(regime);
                    bencher.iter(|| rust_78bdd7d643db2827(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_78BDD7D643DB2827.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_78bdd7d643db2827(regime);
                    bencher.iter(|| reference_78bdd7d643db2827(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8E55642FA9BC558E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8e55642fa9bc558e(regime);
                    bencher.iter(|| native_8e55642fa9bc558e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8E55642FA9BC558E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8e55642fa9bc558e(regime);
                    bencher.iter(|| rust_8e55642fa9bc558e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8E55642FA9BC558E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8e55642fa9bc558e(regime);
                    bencher.iter(|| reference_8e55642fa9bc558e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A9544F69442F5508.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a9544f69442f5508(regime);
                    bencher.iter(|| native_a9544f69442f5508(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A9544F69442F5508.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a9544f69442f5508(regime);
                    bencher.iter(|| rust_a9544f69442f5508(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A9544F69442F5508.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a9544f69442f5508(regime);
                    bencher.iter(|| reference_a9544f69442f5508(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B0E8EC9877AEADE2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b0e8ec9877aeade2(regime);
                    bencher.iter(|| native_b0e8ec9877aeade2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B0E8EC9877AEADE2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b0e8ec9877aeade2(regime);
                    bencher.iter(|| rust_b0e8ec9877aeade2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B0E8EC9877AEADE2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b0e8ec9877aeade2(regime);
                    bencher.iter(|| reference_b0e8ec9877aeade2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CA5786B45E1DBA22.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ca5786b45e1dba22(regime);
                    bencher.iter(|| native_ca5786b45e1dba22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CA5786B45E1DBA22.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ca5786b45e1dba22(regime);
                    bencher.iter(|| rust_ca5786b45e1dba22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA5786B45E1DBA22.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca5786b45e1dba22(regime);
                    bencher.iter(|| reference_ca5786b45e1dba22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DA2EE314E7BD5859.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_da2ee314e7bd5859(regime);
                    bencher.iter(|| native_da2ee314e7bd5859(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DA2EE314E7BD5859.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_da2ee314e7bd5859(regime);
                    bencher.iter(|| rust_da2ee314e7bd5859(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DA2EE314E7BD5859.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_da2ee314e7bd5859(regime);
                    bencher.iter(|| reference_da2ee314e7bd5859(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4BC4A820F11B13E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4bc4a820f11b13e7(regime);
                    bencher.iter(|| native_4bc4a820f11b13e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4BC4A820F11B13E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4bc4a820f11b13e7(regime);
                    bencher.iter(|| rust_4bc4a820f11b13e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4BC4A820F11B13E7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4bc4a820f11b13e7(regime);
                    bencher.iter(|| reference_4bc4a820f11b13e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AC9E6EB40026B518.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ac9e6eb40026b518(regime);
                    bencher.iter(|| native_ac9e6eb40026b518(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AC9E6EB40026B518.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ac9e6eb40026b518(regime);
                    bencher.iter(|| rust_ac9e6eb40026b518(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AC9E6EB40026B518.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ac9e6eb40026b518(regime);
                    bencher.iter(|| reference_ac9e6eb40026b518(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B341203BD4E6F53A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b341203bd4e6f53a(regime);
                    bencher.iter(|| native_b341203bd4e6f53a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B341203BD4E6F53A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b341203bd4e6f53a(regime);
                    bencher.iter(|| rust_b341203bd4e6f53a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B341203BD4E6F53A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b341203bd4e6f53a(regime);
                    bencher.iter(|| reference_b341203bd4e6f53a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CEFCA639B6C94768.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cefca639b6c94768(regime);
                    bencher.iter(|| native_cefca639b6c94768(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CEFCA639B6C94768.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cefca639b6c94768(regime);
                    bencher.iter(|| rust_cefca639b6c94768(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CEFCA639B6C94768.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cefca639b6c94768(regime);
                    bencher.iter(|| reference_cefca639b6c94768(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E3DC7FC9B391B8B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e3dc7fc9b391b8b6(regime);
                    bencher.iter(|| native_e3dc7fc9b391b8b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E3DC7FC9B391B8B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e3dc7fc9b391b8b6(regime);
                    bencher.iter(|| rust_e3dc7fc9b391b8b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E3DC7FC9B391B8B6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e3dc7fc9b391b8b6(regime);
                    bencher.iter(|| reference_e3dc7fc9b391b8b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AAE8883EA899464B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aae8883ea899464b(regime);
                    bencher.iter(|| native_aae8883ea899464b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AAE8883EA899464B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aae8883ea899464b(regime);
                    bencher.iter(|| rust_aae8883ea899464b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AAE8883EA899464B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aae8883ea899464b(regime);
                    bencher.iter(|| reference_aae8883ea899464b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BFC3E00702957CA0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bfc3e00702957ca0(regime);
                    bencher.iter(|| native_bfc3e00702957ca0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BFC3E00702957CA0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bfc3e00702957ca0(regime);
                    bencher.iter(|| rust_bfc3e00702957ca0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BFC3E00702957CA0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bfc3e00702957ca0(regime);
                    bencher.iter(|| reference_bfc3e00702957ca0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C32420101283BB8A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c32420101283bb8a(regime);
                    bencher.iter(|| native_c32420101283bb8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C32420101283BB8A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c32420101283bb8a(regime);
                    bencher.iter(|| rust_c32420101283bb8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C32420101283BB8A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c32420101283bb8a(regime);
                    bencher.iter(|| reference_c32420101283bb8a(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_C7EDEE75C8EF0041 , REFERENCE_C7EDEE75C8EF0041 , RUST_DD312FE65E631680 , REFERENCE_DD312FE65E631680 , RUST_575A217181F1EB71 , REFERENCE_575A217181F1EB71 , NATIVE_412794E9B8D609C6 , RUST_412794E9B8D609C6 , REFERENCE_412794E9B8D609C6 , NATIVE_9B2DFFF1B95C7E8E , RUST_9B2DFFF1B95C7E8E , REFERENCE_9B2DFFF1B95C7E8E , RUST_A0FCE49AE837DF79 , REFERENCE_A0FCE49AE837DF79 , RUST_2FB8DF69CB6D9E39 , REFERENCE_2FB8DF69CB6D9E39 , NATIVE_03A5C642A3F95E7C , RUST_03A5C642A3F95E7C , REFERENCE_03A5C642A3F95E7C , NATIVE_137480E45167828B , RUST_137480E45167828B , REFERENCE_137480E45167828B , NATIVE_4987CBE82164C091 , RUST_4987CBE82164C091 , REFERENCE_4987CBE82164C091 , NATIVE_4FB17E5CC28D685D , RUST_4FB17E5CC28D685D , REFERENCE_4FB17E5CC28D685D , NATIVE_6A0324EDED76EB9D , RUST_6A0324EDED76EB9D , REFERENCE_6A0324EDED76EB9D , NATIVE_75954FF0DFDC040A , RUST_75954FF0DFDC040A , REFERENCE_75954FF0DFDC040A , NATIVE_81C880BD6A9919F0 , RUST_81C880BD6A9919F0 , REFERENCE_81C880BD6A9919F0 , NATIVE_FE89C3D91EC926D3 , RUST_FE89C3D91EC926D3 , REFERENCE_FE89C3D91EC926D3 , NATIVE_276662C9D542CD60 , RUST_276662C9D542CD60 , REFERENCE_276662C9D542CD60 , NATIVE_8CFADFE115D3E4BE , RUST_8CFADFE115D3E4BE , REFERENCE_8CFADFE115D3E4BE , NATIVE_16361DBA2FE50DDA , RUST_16361DBA2FE50DDA , REFERENCE_16361DBA2FE50DDA , NATIVE_78BDD7D643DB2827 , RUST_78BDD7D643DB2827 , REFERENCE_78BDD7D643DB2827 , NATIVE_8E55642FA9BC558E , RUST_8E55642FA9BC558E , REFERENCE_8E55642FA9BC558E , NATIVE_A9544F69442F5508 , RUST_A9544F69442F5508 , REFERENCE_A9544F69442F5508 , NATIVE_B0E8EC9877AEADE2 , RUST_B0E8EC9877AEADE2 , REFERENCE_B0E8EC9877AEADE2 , NATIVE_CA5786B45E1DBA22 , RUST_CA5786B45E1DBA22 , REFERENCE_CA5786B45E1DBA22 , NATIVE_DA2EE314E7BD5859 , RUST_DA2EE314E7BD5859 , REFERENCE_DA2EE314E7BD5859 , NATIVE_4BC4A820F11B13E7 , RUST_4BC4A820F11B13E7 , REFERENCE_4BC4A820F11B13E7 , NATIVE_AC9E6EB40026B518 , RUST_AC9E6EB40026B518 , REFERENCE_AC9E6EB40026B518 , NATIVE_B341203BD4E6F53A , RUST_B341203BD4E6F53A , REFERENCE_B341203BD4E6F53A , NATIVE_CEFCA639B6C94768 , RUST_CEFCA639B6C94768 , REFERENCE_CEFCA639B6C94768 , NATIVE_E3DC7FC9B391B8B6 , RUST_E3DC7FC9B391B8B6 , REFERENCE_E3DC7FC9B391B8B6 , NATIVE_AAE8883EA899464B , RUST_AAE8883EA899464B , REFERENCE_AAE8883EA899464B , NATIVE_BFC3E00702957CA0 , RUST_BFC3E00702957CA0 , REFERENCE_BFC3E00702957CA0 , NATIVE_C32420101283BB8A , RUST_C32420101283BB8A , REFERENCE_C32420101283BB8A] , } , } ,);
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
