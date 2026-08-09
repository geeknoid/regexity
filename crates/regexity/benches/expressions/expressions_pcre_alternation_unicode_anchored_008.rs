//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_unicode_anchored_008";
regexity::regex!(
    Native0,
    "\\bsqlite_create_function[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "\\bsqlite_create_function[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "\\barray_uintersect_assoc[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "\\barray_uintersect_assoc[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "\\barray_uintersect[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "\\barray_uintersect[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "\\bcreate_function[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "\\bcreate_function[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "\\bregister_tick_function[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "\\bregister_tick_function[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "\\bshell_exec[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "\\bshell_exec[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "\\bsystem[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "\\bsystem[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "\\barray_walk_recursive[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "\\barray_walk_recursive[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "\\barray_udiff_uassoc[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "\\barray_udiff_uassoc[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "\\bpreg_replace[\\n\\t ]{0,500}\\([^\\)]{1,100}\\/[ismxADSUXju]{0,11}(e|\\\\x65)",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "\\bpreg_replace[\\n\\t ]{0,500}\\([^\\)]{1,100}\\/[ismxADSUXju]{0,11}(e|\\\\x65)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "\\bASN(?:Organization|Org)?\\b.*?([A-Z][A-Za-z0-9\\-\\._\\s]+)",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "\\bASN(?:Organization|Org)?\\b.*?([A-Z][A-Za-z0-9\\-\\._\\s]+)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "\\b(?:HTC/|HTC/[a-z0-9]{1,20}/|)HTC[ _\\-;]? {0,2}(.{0,200}?)(?:-?Mozilla|fingerPrint|[;/\\(\\)]|$)",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "\\b(?:HTC/|HTC/[a-z0-9]{1,20}/|)HTC[ _\\-;]? {0,2}(.{0,200}?)(?:-?Mozilla|fingerPrint|[;/\\(\\)]|$)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\b(?:use|require)\\s+([\\w::]+)", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\b(?:use|require)\\s+([\\w::]+)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "\\b(?:require|do)\\s+['\"]([^'\"]+)['\"]",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "\\b(?:require|do)\\s+['\"]([^'\"]+)['\"]",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "\\b(?:LEFT|RIGHT|INNER)\\s+JOIN\\s+(\\w+)",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "\\b(?:LEFT|RIGHT|INNER)\\s+JOIN\\s+(\\w+)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "\\b(?:from|of|merge|merging|merged) ([-\\w]+)",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "\\b(?:from|of|merge|merging|merged) ([-\\w]+)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "\\s+(?i)(MATCTX|B|CRTS|CTSD|CTD)\\b",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "\\s+(?i)(MATCTX|B|CRTS|CTSD|CTD)\\b",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\s+(ASC|DESC)$", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\s+(ASC|DESC)$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, ".+\\.(yaml|md)$", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, ".+\\.(yaml|md)$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "\\s*\\b(EXTENDS|IMPLEMENTS)\\b\\s*\\b([a-zA-Z_0-9]*)\\b",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "\\s*\\b(EXTENDS|IMPLEMENTS)\\b\\s*\\b([a-zA-Z_0-9]*)\\b",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "\\s*\\b(PROGRAM|FUNCTION_BLOCK|FUNCTION|TYPE)\\b\\s*(PRIVATE|PUBLIC|PROTECTED)?\\s*\\b([a-zA-Z_0-9]*)\\b",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "\\s*\\b(PROGRAM|FUNCTION_BLOCK|FUNCTION|TYPE)\\b\\s*(PRIVATE|PUBLIC|PROTECTED)?\\s*\\b([a-zA-Z_0-9]*)\\b",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, ".\\.(yml|yaml)$", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, ".\\.(yml|yaml)$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "DEFAULT (.+?)(, CHANGE |$)", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "DEFAULT (.+?)(, CHANGE |$)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "/([^/]+?)(?:List|Detail)?Response$",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "/([^/]+?)(?:List|Detail)?Response$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, " (PTST)/(\\d+)(?:\\.(\\d+)|)$", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, " (PTST)/(\\d+)(?:\\.(\\d+)|)$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, " ^(\\$(?:\\_[\\w:]|::)) ", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, " ^(\\$(?:\\_[\\w:]|::)) ", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "<img[^a-z0-9]+([^>]*?)(?:\\s?/?>|$)",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "<img[^a-z0-9]+([^>]*?)(?:\\s?/?>|$)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, " PTST/\\d+(?:\\.\\d+|)$", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, " PTST/\\d+(?:\\.\\d+|)$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "\\/remote_agent\\.php.{1,300}(whoami|\\/bin\\/bash|\\/bin\\/sh|\\bwget\\b|powershell|cmd \\/c|cmd\\.exe \\/c).{1,300} 200 ",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "\\/remote_agent\\.php.{1,300}(whoami|\\/bin\\/bash|\\/bin\\/sh|\\bwget\\b|powershell|cmd \\/c|cmd\\.exe \\/c).{1,300} 200 ",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "ASNOrganization\\s*[:\\-]?\\s*\"?([A-Za-z0-9\\-\\._\\s]+?)\"?(\\.|$)",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "ASNOrganization\\s*[:\\-]?\\s*\"?([A-Za-z0-9\\-\\._\\s]+?)\"?(\\.|$)",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "&\\s*\\{[^}]*(\\}\\s*;?|$)", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "&\\s*\\{[^}]*(\\}\\s*;?|$)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "https://.*github.*/(archive|releases)/.*\\.zip$",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "https://.*github.*/(archive|releases)/.*\\.zip$",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 7983usize,
        id: "c1a25b79c65d479f",
        pattern: "\\bsqlite_create_function[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 7875usize,
        id: "c884e7fffb077af7",
        pattern: "\\barray_uintersect_assoc[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 7874usize,
        id: "cdaca540df553f4f",
        pattern: "\\barray_uintersect[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 7887usize,
        id: "ec99500706d1b6e0",
        pattern: "\\bcreate_function[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 7966usize,
        id: "edbeab36d86ef469",
        pattern: "\\bregister_tick_function[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 7976usize,
        id: "ef913e4a9605c843",
        pattern: "\\bshell_exec[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 7988usize,
        id: "f021e2ddab101e76",
        pattern: "\\bsystem[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 7878usize,
        id: "f24b5e6be0e43941",
        pattern: "\\barray_walk_recursive[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 7873usize,
        id: "fd8fe8b5b2358846",
        pattern: "\\barray_udiff_uassoc[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 7955usize,
        id: "883859fb91b81235",
        pattern: "\\bpreg_replace[\\n\\t ]{0,500}\\([^\\)]{1,100}\\/[ismxADSUXju]{0,11}(e|\\\\x65)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 7759usize,
        id: "e4eaf3f888d42329",
        pattern: "\\bASN(?:Organization|Org)?\\b.*?([A-Z][A-Za-z0-9\\-\\._\\s]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Model/WorkflowModules/action/Module_tag_country_asn_from_enrichment.php",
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
        index: 7593usize,
        id: "a237ef86819387a3",
        pattern: "\\b(?:HTC/|HTC/[a-z0-9]{1,20}/|)HTC[ _\\-;]? {0,2}(.{0,200}?)(?:-?Mozilla|fingerPrint|[;/\\(\\)]|$)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 7614usize,
        id: "a6cb149db1a52f92",
        pattern: "\\b(?:use|require)\\s+([\\w::]+)",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/check_compliance.pl",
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
        index: 7611usize,
        id: "3ad9f23e36042120",
        pattern: "\\b(?:require|do)\\s+['\"]([^'\"]+)['\"]",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/check_compliance.pl",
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
        index: 7595usize,
        id: "a58138224350e653",
        pattern: "\\b(?:LEFT|RIGHT|INNER)\\s+JOIN\\s+(\\w+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/services/user_query_validator.rb",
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
        index: 7605usize,
        id: "a691461659b4185b",
        pattern: "\\b(?:from|of|merge|merging|merged) ([-\\w]+)",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-cvsimport.perl",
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
        index: 8297usize,
        id: "57e83913c84e3c1b",
        pattern: "\\s+(?i)(MATCTX|B|CRTS|CTSD|CTD)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/barrettotte/vscode-ibmi-languages/blob/49a32800fb6dc5c6fb89349156e32320f6c978f3/syntaxes/mi.tmLanguage.json",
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
        index: 8298usize,
        id: "6cf277d7d649e44c",
        pattern: "\\s+(ASC|DESC)$",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/database/DB_query_builder.php",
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
        index: 3546usize,
        id: "31be063d84d54125",
        pattern: ".+\\.(yaml|md)$",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Debugger.php",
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
        index: 8269usize,
        id: "575ea87fdd62f473",
        pattern: "\\s*\\b(EXTENDS|IMPLEMENTS)\\b\\s*\\b([a-zA-Z_0-9]*)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/Serhioromano/vscode-st/blob/4178d989f74a9986359db0f65b3b0e1f6721d4d7/syntaxes/st.tmLanguage.json",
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
        index: 8270usize,
        id: "82423f7d5a818053",
        pattern: "\\s*\\b(PROGRAM|FUNCTION_BLOCK|FUNCTION|TYPE)\\b\\s*(PRIVATE|PUBLIC|PROTECTED)?\\s*\\b([a-zA-Z_0-9]*)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/Serhioromano/vscode-st/blob/4178d989f74a9986359db0f65b3b0e1f6721d4d7/syntaxes/st.tmLanguage.json",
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
        index: 3556usize,
        id: "38f6f078bd01e395",
        pattern: ".\\.(yml|yaml)$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/src/Core/Addon/Theme/ThemeRepository.php",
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
        index: 4794usize,
        id: "07b01fbd3f8fd110",
        pattern: "DEFAULT (.+?)(, CHANGE |$)",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/src/PrestaShopBundle/Command/UpdateSchemaCommand.php",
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
        index: 3578usize,
        id: "ca75cea2effc2027",
        pattern: "/([^/]+?)(?:List|Detail)?Response$",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/Framework/Api/ApiDefinition/Generator/StoreApiGenerator.php",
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
        index: 120usize,
        id: "9fe09eb42ec265cc",
        pattern: " (PTST)/(\\d+)(?:\\.(\\d+)|)$",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 218usize,
        id: "3c0197c80d1e77ba",
        pattern: " ^(\\$(?:\\_[\\w:]|::)) ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/Variables/ProhibitPunctuationVars.pm",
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
        index: 4402usize,
        id: "ddd61e02b0306ae1",
        pattern: "<img[^a-z0-9]+([^>]*?)(?:\\s?/?>|$)",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/core/Security.php",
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
        index: 148usize,
        id: "2444ae3821835ab7",
        pattern: " PTST/\\d+(?:\\.\\d+|)$",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 6893usize,
        id: "ad61ebc89c3d0823",
        pattern: "\\/remote_agent\\.php.{1,300}(whoami|\\/bin\\/bash|\\/bin\\/sh|\\bwget\\b|powershell|cmd \\/c|cmd\\.exe \\/c).{1,300} 200 ",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/expl_cve_2022_46169_cacti.yar",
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
        index: 4595usize,
        id: "7eb27d0e145ce6c3",
        pattern: "ASNOrganization\\s*[:\\-]?\\s*\"?([A-Za-z0-9\\-\\._\\s]+?)\"?(\\.|$)",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Model/WorkflowModules/action/Module_tag_country_asn_from_enrichment.php",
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
        index: 450usize,
        id: "44c99de5e70ada2b",
        pattern: "&\\s*\\{[^}]*(\\}\\s*;?|$)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/deprecated.php",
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
        index: 13384usize,
        id: "a082ee70c9b6f57d",
        pattern: "https://.*github.*/(archive|releases)/.*\\.zip$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/url_helper.rb",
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
    fn setup_native_c1a25b79c65d479f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C1A25B79C65D479F,
        GROUP_NAME,
        "count_pcre_bsqlite_create_function_n_c1a25b79c65d479f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c1a25b79c65d479f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c1a25b79c65d479f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c1a25b79c65d479f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c1a25b79c65d479f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c1a25b79c65d479f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c1a25b79c65d479f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c1a25b79c65d479f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c1a25b79c65d479f)]
    #[bench::space_run(args = (8usize), setup = setup_native_c1a25b79c65d479f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c1a25b79c65d479f)]
    #[bench::alternating(args = (10usize), setup = setup_native_c1a25b79c65d479f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c1a25b79c65d479f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c1a25b79c65d479f)]
    fn native_c1a25b79c65d479f(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c1a25b79c65d479f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c1a25b79c65d479f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C1A25B79C65D479F,
        GROUP_NAME,
        "count_rust_bsqlite_create_function_n_c1a25b79c65d479f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c1a25b79c65d479f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c1a25b79c65d479f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c1a25b79c65d479f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c1a25b79c65d479f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c1a25b79c65d479f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c1a25b79c65d479f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c1a25b79c65d479f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c1a25b79c65d479f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c1a25b79c65d479f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c1a25b79c65d479f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c1a25b79c65d479f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c1a25b79c65d479f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c1a25b79c65d479f)]
    fn rust_c1a25b79c65d479f(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c1a25b79c65d479f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c1a25b79c65d479f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C1A25B79C65D479F,
        GROUP_NAME,
        "count_rust_bsqlite_create_function_n_c1a25b79c65d479f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c1a25b79c65d479f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c1a25b79c65d479f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c1a25b79c65d479f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c1a25b79c65d479f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c1a25b79c65d479f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c1a25b79c65d479f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c1a25b79c65d479f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c1a25b79c65d479f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c1a25b79c65d479f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c1a25b79c65d479f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c1a25b79c65d479f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c1a25b79c65d479f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c1a25b79c65d479f)]
    fn reference_c1a25b79c65d479f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c1a25b79c65d479f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c884e7fffb077af7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C884E7FFFB077AF7,
        GROUP_NAME,
        "count_pcre_barray_uintersect_assoc_n_c884e7fffb077af7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c884e7fffb077af7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c884e7fffb077af7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c884e7fffb077af7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c884e7fffb077af7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c884e7fffb077af7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c884e7fffb077af7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c884e7fffb077af7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c884e7fffb077af7)]
    #[bench::space_run(args = (8usize), setup = setup_native_c884e7fffb077af7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c884e7fffb077af7)]
    #[bench::alternating(args = (10usize), setup = setup_native_c884e7fffb077af7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c884e7fffb077af7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c884e7fffb077af7)]
    fn native_c884e7fffb077af7(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c884e7fffb077af7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c884e7fffb077af7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C884E7FFFB077AF7,
        GROUP_NAME,
        "count_rust_barray_uintersect_assoc_n_c884e7fffb077af7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c884e7fffb077af7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c884e7fffb077af7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c884e7fffb077af7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c884e7fffb077af7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c884e7fffb077af7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c884e7fffb077af7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c884e7fffb077af7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c884e7fffb077af7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c884e7fffb077af7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c884e7fffb077af7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c884e7fffb077af7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c884e7fffb077af7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c884e7fffb077af7)]
    fn rust_c884e7fffb077af7(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c884e7fffb077af7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c884e7fffb077af7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C884E7FFFB077AF7,
        GROUP_NAME,
        "count_rust_barray_uintersect_assoc_n_c884e7fffb077af7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c884e7fffb077af7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c884e7fffb077af7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c884e7fffb077af7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c884e7fffb077af7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c884e7fffb077af7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c884e7fffb077af7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c884e7fffb077af7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c884e7fffb077af7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c884e7fffb077af7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c884e7fffb077af7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c884e7fffb077af7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c884e7fffb077af7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c884e7fffb077af7)]
    fn reference_c884e7fffb077af7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c884e7fffb077af7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cdaca540df553f4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CDACA540DF553F4F,
        GROUP_NAME,
        "count_pcre_barray_uintersect_n_t_cdaca540df553f4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cdaca540df553f4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cdaca540df553f4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cdaca540df553f4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cdaca540df553f4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cdaca540df553f4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cdaca540df553f4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cdaca540df553f4f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cdaca540df553f4f)]
    #[bench::space_run(args = (8usize), setup = setup_native_cdaca540df553f4f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cdaca540df553f4f)]
    #[bench::alternating(args = (10usize), setup = setup_native_cdaca540df553f4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cdaca540df553f4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cdaca540df553f4f)]
    fn native_cdaca540df553f4f(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cdaca540df553f4f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cdaca540df553f4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CDACA540DF553F4F,
        GROUP_NAME,
        "count_rust_barray_uintersect_n_t_cdaca540df553f4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cdaca540df553f4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cdaca540df553f4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cdaca540df553f4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cdaca540df553f4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cdaca540df553f4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cdaca540df553f4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cdaca540df553f4f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cdaca540df553f4f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cdaca540df553f4f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cdaca540df553f4f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cdaca540df553f4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cdaca540df553f4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cdaca540df553f4f)]
    fn rust_cdaca540df553f4f(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cdaca540df553f4f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cdaca540df553f4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CDACA540DF553F4F,
        GROUP_NAME,
        "count_rust_barray_uintersect_n_t_cdaca540df553f4f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cdaca540df553f4f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cdaca540df553f4f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cdaca540df553f4f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cdaca540df553f4f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cdaca540df553f4f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cdaca540df553f4f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cdaca540df553f4f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cdaca540df553f4f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cdaca540df553f4f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cdaca540df553f4f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cdaca540df553f4f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cdaca540df553f4f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cdaca540df553f4f)]
    fn reference_cdaca540df553f4f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cdaca540df553f4f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ec99500706d1b6e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EC99500706D1B6E0,
        GROUP_NAME,
        "count_pcre_bcreate_function_n_t_ec99500706d1b6e0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ec99500706d1b6e0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ec99500706d1b6e0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ec99500706d1b6e0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ec99500706d1b6e0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ec99500706d1b6e0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ec99500706d1b6e0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ec99500706d1b6e0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ec99500706d1b6e0)]
    #[bench::space_run(args = (8usize), setup = setup_native_ec99500706d1b6e0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ec99500706d1b6e0)]
    #[bench::alternating(args = (10usize), setup = setup_native_ec99500706d1b6e0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ec99500706d1b6e0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ec99500706d1b6e0)]
    fn native_ec99500706d1b6e0(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ec99500706d1b6e0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec99500706d1b6e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EC99500706D1B6E0,
        GROUP_NAME,
        "count_rust_bcreate_function_n_t_ec99500706d1b6e0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ec99500706d1b6e0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec99500706d1b6e0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec99500706d1b6e0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec99500706d1b6e0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec99500706d1b6e0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec99500706d1b6e0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec99500706d1b6e0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec99500706d1b6e0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec99500706d1b6e0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec99500706d1b6e0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec99500706d1b6e0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec99500706d1b6e0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec99500706d1b6e0)]
    fn rust_ec99500706d1b6e0(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec99500706d1b6e0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec99500706d1b6e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC99500706D1B6E0,
        GROUP_NAME,
        "count_rust_bcreate_function_n_t_ec99500706d1b6e0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec99500706d1b6e0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec99500706d1b6e0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec99500706d1b6e0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec99500706d1b6e0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec99500706d1b6e0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec99500706d1b6e0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec99500706d1b6e0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec99500706d1b6e0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec99500706d1b6e0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec99500706d1b6e0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec99500706d1b6e0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec99500706d1b6e0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec99500706d1b6e0)]
    fn reference_ec99500706d1b6e0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec99500706d1b6e0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_edbeab36d86ef469(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EDBEAB36D86EF469,
        GROUP_NAME,
        "count_pcre_bregister_tick_function_n_edbeab36d86ef469"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_edbeab36d86ef469)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_edbeab36d86ef469)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_edbeab36d86ef469)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_edbeab36d86ef469)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_edbeab36d86ef469)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_edbeab36d86ef469)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_edbeab36d86ef469)]
    #[bench::zero_run(args = (7usize), setup = setup_native_edbeab36d86ef469)]
    #[bench::space_run(args = (8usize), setup = setup_native_edbeab36d86ef469)]
    #[bench::newline_run(args = (9usize), setup = setup_native_edbeab36d86ef469)]
    #[bench::alternating(args = (10usize), setup = setup_native_edbeab36d86ef469)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_edbeab36d86ef469)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_edbeab36d86ef469)]
    fn native_edbeab36d86ef469(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_edbeab36d86ef469"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_edbeab36d86ef469(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EDBEAB36D86EF469,
        GROUP_NAME,
        "count_rust_bregister_tick_function_n_edbeab36d86ef469"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_edbeab36d86ef469)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_edbeab36d86ef469)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_edbeab36d86ef469)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_edbeab36d86ef469)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_edbeab36d86ef469)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_edbeab36d86ef469)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_edbeab36d86ef469)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_edbeab36d86ef469)]
    #[bench::space_run(args = (8usize), setup = setup_rust_edbeab36d86ef469)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_edbeab36d86ef469)]
    #[bench::alternating(args = (10usize), setup = setup_rust_edbeab36d86ef469)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_edbeab36d86ef469)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_edbeab36d86ef469)]
    fn rust_edbeab36d86ef469(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_edbeab36d86ef469"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_edbeab36d86ef469(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EDBEAB36D86EF469,
        GROUP_NAME,
        "count_rust_bregister_tick_function_n_edbeab36d86ef469"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_edbeab36d86ef469)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_edbeab36d86ef469)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_edbeab36d86ef469)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_edbeab36d86ef469)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_edbeab36d86ef469)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_edbeab36d86ef469)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_edbeab36d86ef469)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_edbeab36d86ef469)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_edbeab36d86ef469)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_edbeab36d86ef469)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_edbeab36d86ef469)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_edbeab36d86ef469)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_edbeab36d86ef469)]
    fn reference_edbeab36d86ef469(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_edbeab36d86ef469"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ef913e4a9605c843(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EF913E4A9605C843,
        GROUP_NAME,
        "count_pcre_bshell_exec_n_t_ef913e4a9605c843"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ef913e4a9605c843)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ef913e4a9605c843)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ef913e4a9605c843)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ef913e4a9605c843)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ef913e4a9605c843)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ef913e4a9605c843)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ef913e4a9605c843)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ef913e4a9605c843)]
    #[bench::space_run(args = (8usize), setup = setup_native_ef913e4a9605c843)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ef913e4a9605c843)]
    #[bench::alternating(args = (10usize), setup = setup_native_ef913e4a9605c843)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ef913e4a9605c843)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ef913e4a9605c843)]
    fn native_ef913e4a9605c843(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ef913e4a9605c843"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ef913e4a9605c843(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EF913E4A9605C843,
        GROUP_NAME,
        "count_rust_bshell_exec_n_t_ef913e4a9605c843"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ef913e4a9605c843)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ef913e4a9605c843)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ef913e4a9605c843)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ef913e4a9605c843)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ef913e4a9605c843)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ef913e4a9605c843)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ef913e4a9605c843)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ef913e4a9605c843)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ef913e4a9605c843)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ef913e4a9605c843)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ef913e4a9605c843)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ef913e4a9605c843)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ef913e4a9605c843)]
    fn rust_ef913e4a9605c843(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ef913e4a9605c843"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ef913e4a9605c843(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EF913E4A9605C843,
        GROUP_NAME,
        "count_rust_bshell_exec_n_t_ef913e4a9605c843"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ef913e4a9605c843)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ef913e4a9605c843)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ef913e4a9605c843)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ef913e4a9605c843)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ef913e4a9605c843)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ef913e4a9605c843)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ef913e4a9605c843)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ef913e4a9605c843)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ef913e4a9605c843)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ef913e4a9605c843)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ef913e4a9605c843)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ef913e4a9605c843)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ef913e4a9605c843)]
    fn reference_ef913e4a9605c843(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ef913e4a9605c843"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f021e2ddab101e76(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F021E2DDAB101E76,
        GROUP_NAME,
        "count_pcre_bsystem_n_t_0_f021e2ddab101e76"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f021e2ddab101e76)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f021e2ddab101e76)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f021e2ddab101e76)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f021e2ddab101e76)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f021e2ddab101e76)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f021e2ddab101e76)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f021e2ddab101e76)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f021e2ddab101e76)]
    #[bench::space_run(args = (8usize), setup = setup_native_f021e2ddab101e76)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f021e2ddab101e76)]
    #[bench::alternating(args = (10usize), setup = setup_native_f021e2ddab101e76)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f021e2ddab101e76)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f021e2ddab101e76)]
    fn native_f021e2ddab101e76(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f021e2ddab101e76"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f021e2ddab101e76(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F021E2DDAB101E76,
        GROUP_NAME,
        "count_rust_bsystem_n_t_0_f021e2ddab101e76"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f021e2ddab101e76)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f021e2ddab101e76)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f021e2ddab101e76)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f021e2ddab101e76)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f021e2ddab101e76)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f021e2ddab101e76)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f021e2ddab101e76)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f021e2ddab101e76)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f021e2ddab101e76)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f021e2ddab101e76)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f021e2ddab101e76)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f021e2ddab101e76)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f021e2ddab101e76)]
    fn rust_f021e2ddab101e76(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f021e2ddab101e76"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f021e2ddab101e76(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F021E2DDAB101E76,
        GROUP_NAME,
        "count_rust_bsystem_n_t_0_f021e2ddab101e76"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f021e2ddab101e76)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f021e2ddab101e76)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f021e2ddab101e76)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f021e2ddab101e76)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f021e2ddab101e76)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f021e2ddab101e76)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f021e2ddab101e76)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f021e2ddab101e76)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f021e2ddab101e76)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f021e2ddab101e76)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f021e2ddab101e76)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f021e2ddab101e76)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f021e2ddab101e76)]
    fn reference_f021e2ddab101e76(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f021e2ddab101e76"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f24b5e6be0e43941(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F24B5E6BE0E43941,
        GROUP_NAME,
        "count_pcre_barray_walk_recursive_n_f24b5e6be0e43941"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f24b5e6be0e43941)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f24b5e6be0e43941)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f24b5e6be0e43941)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f24b5e6be0e43941)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f24b5e6be0e43941)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f24b5e6be0e43941)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f24b5e6be0e43941)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f24b5e6be0e43941)]
    #[bench::space_run(args = (8usize), setup = setup_native_f24b5e6be0e43941)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f24b5e6be0e43941)]
    #[bench::alternating(args = (10usize), setup = setup_native_f24b5e6be0e43941)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f24b5e6be0e43941)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f24b5e6be0e43941)]
    fn native_f24b5e6be0e43941(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f24b5e6be0e43941"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f24b5e6be0e43941(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F24B5E6BE0E43941,
        GROUP_NAME,
        "count_rust_barray_walk_recursive_n_f24b5e6be0e43941"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f24b5e6be0e43941)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f24b5e6be0e43941)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f24b5e6be0e43941)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f24b5e6be0e43941)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f24b5e6be0e43941)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f24b5e6be0e43941)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f24b5e6be0e43941)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f24b5e6be0e43941)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f24b5e6be0e43941)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f24b5e6be0e43941)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f24b5e6be0e43941)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f24b5e6be0e43941)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f24b5e6be0e43941)]
    fn rust_f24b5e6be0e43941(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f24b5e6be0e43941"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f24b5e6be0e43941(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F24B5E6BE0E43941,
        GROUP_NAME,
        "count_rust_barray_walk_recursive_n_f24b5e6be0e43941"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f24b5e6be0e43941)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f24b5e6be0e43941)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f24b5e6be0e43941)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f24b5e6be0e43941)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f24b5e6be0e43941)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f24b5e6be0e43941)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f24b5e6be0e43941)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f24b5e6be0e43941)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f24b5e6be0e43941)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f24b5e6be0e43941)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f24b5e6be0e43941)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f24b5e6be0e43941)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f24b5e6be0e43941)]
    fn reference_f24b5e6be0e43941(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f24b5e6be0e43941"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fd8fe8b5b2358846(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FD8FE8B5B2358846,
        GROUP_NAME,
        "count_pcre_barray_udiff_uassoc_n_fd8fe8b5b2358846"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fd8fe8b5b2358846)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fd8fe8b5b2358846)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fd8fe8b5b2358846)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fd8fe8b5b2358846)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fd8fe8b5b2358846)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fd8fe8b5b2358846)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fd8fe8b5b2358846)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fd8fe8b5b2358846)]
    #[bench::space_run(args = (8usize), setup = setup_native_fd8fe8b5b2358846)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fd8fe8b5b2358846)]
    #[bench::alternating(args = (10usize), setup = setup_native_fd8fe8b5b2358846)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fd8fe8b5b2358846)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fd8fe8b5b2358846)]
    fn native_fd8fe8b5b2358846(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fd8fe8b5b2358846"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fd8fe8b5b2358846(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FD8FE8B5B2358846,
        GROUP_NAME,
        "count_rust_barray_udiff_uassoc_n_fd8fe8b5b2358846"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fd8fe8b5b2358846)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fd8fe8b5b2358846)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fd8fe8b5b2358846)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fd8fe8b5b2358846)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fd8fe8b5b2358846)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fd8fe8b5b2358846)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fd8fe8b5b2358846)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fd8fe8b5b2358846)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fd8fe8b5b2358846)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fd8fe8b5b2358846)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fd8fe8b5b2358846)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fd8fe8b5b2358846)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fd8fe8b5b2358846)]
    fn rust_fd8fe8b5b2358846(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fd8fe8b5b2358846"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fd8fe8b5b2358846(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FD8FE8B5B2358846,
        GROUP_NAME,
        "count_rust_barray_udiff_uassoc_n_fd8fe8b5b2358846"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fd8fe8b5b2358846)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fd8fe8b5b2358846)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fd8fe8b5b2358846)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fd8fe8b5b2358846)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fd8fe8b5b2358846)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fd8fe8b5b2358846)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fd8fe8b5b2358846)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fd8fe8b5b2358846)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fd8fe8b5b2358846)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fd8fe8b5b2358846)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fd8fe8b5b2358846)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fd8fe8b5b2358846)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fd8fe8b5b2358846)]
    fn reference_fd8fe8b5b2358846(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fd8fe8b5b2358846"
        );
        std::hint::black_box(result)
    }
    fn setup_native_883859fb91b81235(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_883859FB91B81235,
        GROUP_NAME,
        "count_pcre_bpreg_replace_n_t_883859fb91b81235"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_883859fb91b81235)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_883859fb91b81235)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_883859fb91b81235)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_883859fb91b81235)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_883859fb91b81235)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_883859fb91b81235)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_883859fb91b81235)]
    #[bench::zero_run(args = (7usize), setup = setup_native_883859fb91b81235)]
    #[bench::space_run(args = (8usize), setup = setup_native_883859fb91b81235)]
    #[bench::newline_run(args = (9usize), setup = setup_native_883859fb91b81235)]
    #[bench::alternating(args = (10usize), setup = setup_native_883859fb91b81235)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_883859fb91b81235)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_883859fb91b81235)]
    fn native_883859fb91b81235(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_883859fb91b81235"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_883859fb91b81235(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_883859FB91B81235,
        GROUP_NAME,
        "count_rust_bpreg_replace_n_t_883859fb91b81235"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_883859fb91b81235)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_883859fb91b81235)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_883859fb91b81235)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_883859fb91b81235)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_883859fb91b81235)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_883859fb91b81235)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_883859fb91b81235)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_883859fb91b81235)]
    #[bench::space_run(args = (8usize), setup = setup_rust_883859fb91b81235)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_883859fb91b81235)]
    #[bench::alternating(args = (10usize), setup = setup_rust_883859fb91b81235)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_883859fb91b81235)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_883859fb91b81235)]
    fn rust_883859fb91b81235(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_883859fb91b81235"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_883859fb91b81235(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_883859FB91B81235,
        GROUP_NAME,
        "count_rust_bpreg_replace_n_t_883859fb91b81235"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_883859fb91b81235)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_883859fb91b81235)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_883859fb91b81235)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_883859fb91b81235)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_883859fb91b81235)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_883859fb91b81235)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_883859fb91b81235)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_883859fb91b81235)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_883859fb91b81235)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_883859fb91b81235)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_883859fb91b81235)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_883859fb91b81235)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_883859fb91b81235)]
    fn reference_883859fb91b81235(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_883859fb91b81235"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e4eaf3f888d42329(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E4EAF3F888D42329,
        GROUP_NAME,
        "count_rust_basn_organization_org_b_e4eaf3f888d42329"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e4eaf3f888d42329)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e4eaf3f888d42329)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e4eaf3f888d42329)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e4eaf3f888d42329)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e4eaf3f888d42329)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e4eaf3f888d42329)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e4eaf3f888d42329)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e4eaf3f888d42329)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e4eaf3f888d42329)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e4eaf3f888d42329)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e4eaf3f888d42329)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e4eaf3f888d42329)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e4eaf3f888d42329)]
    fn rust_e4eaf3f888d42329(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e4eaf3f888d42329"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e4eaf3f888d42329(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E4EAF3F888D42329,
        GROUP_NAME,
        "count_rust_basn_organization_org_b_e4eaf3f888d42329"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e4eaf3f888d42329)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e4eaf3f888d42329)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e4eaf3f888d42329)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e4eaf3f888d42329)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e4eaf3f888d42329)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e4eaf3f888d42329)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e4eaf3f888d42329)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e4eaf3f888d42329)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e4eaf3f888d42329)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e4eaf3f888d42329)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e4eaf3f888d42329)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e4eaf3f888d42329)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e4eaf3f888d42329)]
    fn reference_e4eaf3f888d42329(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e4eaf3f888d42329"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a237ef86819387a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A237EF86819387A3,
        GROUP_NAME,
        "count_pcre_b_htc_htc_a_a237ef86819387a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a237ef86819387a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a237ef86819387a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a237ef86819387a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a237ef86819387a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a237ef86819387a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a237ef86819387a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a237ef86819387a3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a237ef86819387a3)]
    #[bench::space_run(args = (8usize), setup = setup_native_a237ef86819387a3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a237ef86819387a3)]
    #[bench::alternating(args = (10usize), setup = setup_native_a237ef86819387a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a237ef86819387a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a237ef86819387a3)]
    fn native_a237ef86819387a3(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a237ef86819387a3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a237ef86819387a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A237EF86819387A3,
        GROUP_NAME,
        "count_rust_b_htc_htc_a_a237ef86819387a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a237ef86819387a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a237ef86819387a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a237ef86819387a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a237ef86819387a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a237ef86819387a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a237ef86819387a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a237ef86819387a3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a237ef86819387a3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a237ef86819387a3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a237ef86819387a3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a237ef86819387a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a237ef86819387a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a237ef86819387a3)]
    fn rust_a237ef86819387a3(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a237ef86819387a3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a237ef86819387a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A237EF86819387A3,
        GROUP_NAME,
        "count_rust_b_htc_htc_a_a237ef86819387a3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a237ef86819387a3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a237ef86819387a3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a237ef86819387a3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a237ef86819387a3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a237ef86819387a3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a237ef86819387a3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a237ef86819387a3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a237ef86819387a3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a237ef86819387a3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a237ef86819387a3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a237ef86819387a3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a237ef86819387a3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a237ef86819387a3)]
    fn reference_a237ef86819387a3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a237ef86819387a3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a6cb149db1a52f92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A6CB149DB1A52F92,
        GROUP_NAME,
        "count_pcre_b_use_require_s_a6cb149db1a52f92"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a6cb149db1a52f92)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a6cb149db1a52f92)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a6cb149db1a52f92)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a6cb149db1a52f92)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a6cb149db1a52f92)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a6cb149db1a52f92)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a6cb149db1a52f92)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a6cb149db1a52f92)]
    #[bench::space_run(args = (8usize), setup = setup_native_a6cb149db1a52f92)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a6cb149db1a52f92)]
    #[bench::alternating(args = (10usize), setup = setup_native_a6cb149db1a52f92)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a6cb149db1a52f92)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a6cb149db1a52f92)]
    fn native_a6cb149db1a52f92(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a6cb149db1a52f92"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a6cb149db1a52f92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A6CB149DB1A52F92,
        GROUP_NAME,
        "count_rust_b_use_require_s_a6cb149db1a52f92"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a6cb149db1a52f92)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a6cb149db1a52f92)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a6cb149db1a52f92)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a6cb149db1a52f92)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a6cb149db1a52f92)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a6cb149db1a52f92)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a6cb149db1a52f92)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a6cb149db1a52f92)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a6cb149db1a52f92)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a6cb149db1a52f92)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a6cb149db1a52f92)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a6cb149db1a52f92)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a6cb149db1a52f92)]
    fn rust_a6cb149db1a52f92(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a6cb149db1a52f92"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a6cb149db1a52f92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A6CB149DB1A52F92,
        GROUP_NAME,
        "count_rust_b_use_require_s_a6cb149db1a52f92"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a6cb149db1a52f92)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a6cb149db1a52f92)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a6cb149db1a52f92)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a6cb149db1a52f92)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a6cb149db1a52f92)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a6cb149db1a52f92)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a6cb149db1a52f92)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a6cb149db1a52f92)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a6cb149db1a52f92)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a6cb149db1a52f92)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a6cb149db1a52f92)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a6cb149db1a52f92)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a6cb149db1a52f92)]
    fn reference_a6cb149db1a52f92(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a6cb149db1a52f92"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3ad9f23e36042120(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3AD9F23E36042120,
        GROUP_NAME,
        "count_rust_b_require_do_s_3ad9f23e36042120"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3ad9f23e36042120)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3ad9f23e36042120)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3ad9f23e36042120)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3ad9f23e36042120)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3ad9f23e36042120)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3ad9f23e36042120)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3ad9f23e36042120)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3ad9f23e36042120)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3ad9f23e36042120)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3ad9f23e36042120)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3ad9f23e36042120)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3ad9f23e36042120)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3ad9f23e36042120)]
    fn rust_3ad9f23e36042120(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3ad9f23e36042120"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3ad9f23e36042120(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3AD9F23E36042120,
        GROUP_NAME,
        "count_rust_b_require_do_s_3ad9f23e36042120"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3ad9f23e36042120)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3ad9f23e36042120)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3ad9f23e36042120)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3ad9f23e36042120)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3ad9f23e36042120)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3ad9f23e36042120)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3ad9f23e36042120)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3ad9f23e36042120)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3ad9f23e36042120)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3ad9f23e36042120)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3ad9f23e36042120)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3ad9f23e36042120)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3ad9f23e36042120)]
    fn reference_3ad9f23e36042120(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3ad9f23e36042120"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a58138224350e653(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A58138224350E653,
        GROUP_NAME,
        "count_pcre_b_left_right_inner_a58138224350e653"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a58138224350e653)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a58138224350e653)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a58138224350e653)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a58138224350e653)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a58138224350e653)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a58138224350e653)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a58138224350e653)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a58138224350e653)]
    #[bench::space_run(args = (8usize), setup = setup_native_a58138224350e653)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a58138224350e653)]
    #[bench::alternating(args = (10usize), setup = setup_native_a58138224350e653)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a58138224350e653)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a58138224350e653)]
    fn native_a58138224350e653(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a58138224350e653"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a58138224350e653(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A58138224350E653,
        GROUP_NAME,
        "count_rust_b_left_right_inner_a58138224350e653"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a58138224350e653)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a58138224350e653)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a58138224350e653)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a58138224350e653)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a58138224350e653)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a58138224350e653)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a58138224350e653)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a58138224350e653)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a58138224350e653)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a58138224350e653)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a58138224350e653)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a58138224350e653)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a58138224350e653)]
    fn rust_a58138224350e653(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a58138224350e653"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a58138224350e653(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A58138224350E653,
        GROUP_NAME,
        "count_rust_b_left_right_inner_a58138224350e653"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a58138224350e653)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a58138224350e653)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a58138224350e653)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a58138224350e653)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a58138224350e653)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a58138224350e653)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a58138224350e653)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a58138224350e653)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a58138224350e653)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a58138224350e653)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a58138224350e653)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a58138224350e653)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a58138224350e653)]
    fn reference_a58138224350e653(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a58138224350e653"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a691461659b4185b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A691461659B4185B,
        GROUP_NAME,
        "count_pcre_b_from_of_merge_a691461659b4185b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a691461659b4185b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a691461659b4185b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a691461659b4185b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a691461659b4185b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a691461659b4185b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a691461659b4185b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a691461659b4185b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a691461659b4185b)]
    #[bench::space_run(args = (8usize), setup = setup_native_a691461659b4185b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a691461659b4185b)]
    #[bench::alternating(args = (10usize), setup = setup_native_a691461659b4185b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a691461659b4185b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a691461659b4185b)]
    fn native_a691461659b4185b(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a691461659b4185b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a691461659b4185b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A691461659B4185B,
        GROUP_NAME,
        "count_rust_b_from_of_merge_a691461659b4185b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a691461659b4185b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a691461659b4185b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a691461659b4185b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a691461659b4185b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a691461659b4185b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a691461659b4185b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a691461659b4185b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a691461659b4185b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a691461659b4185b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a691461659b4185b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a691461659b4185b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a691461659b4185b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a691461659b4185b)]
    fn rust_a691461659b4185b(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a691461659b4185b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a691461659b4185b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A691461659B4185B,
        GROUP_NAME,
        "count_rust_b_from_of_merge_a691461659b4185b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a691461659b4185b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a691461659b4185b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a691461659b4185b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a691461659b4185b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a691461659b4185b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a691461659b4185b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a691461659b4185b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a691461659b4185b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a691461659b4185b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a691461659b4185b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a691461659b4185b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a691461659b4185b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a691461659b4185b)]
    fn reference_a691461659b4185b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a691461659b4185b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_57e83913c84e3c1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_57E83913C84E3C1B,
        GROUP_NAME,
        "count_rust_s_i_matctx_b_57e83913c84e3c1b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_57e83913c84e3c1b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_57e83913c84e3c1b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_57e83913c84e3c1b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_57e83913c84e3c1b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_57e83913c84e3c1b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_57e83913c84e3c1b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_57e83913c84e3c1b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_57e83913c84e3c1b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_57e83913c84e3c1b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_57e83913c84e3c1b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_57e83913c84e3c1b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_57e83913c84e3c1b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_57e83913c84e3c1b)]
    fn rust_57e83913c84e3c1b(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_57e83913c84e3c1b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_57e83913c84e3c1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_57E83913C84E3C1B,
        GROUP_NAME,
        "count_rust_s_i_matctx_b_57e83913c84e3c1b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_57e83913c84e3c1b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_57e83913c84e3c1b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_57e83913c84e3c1b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_57e83913c84e3c1b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_57e83913c84e3c1b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_57e83913c84e3c1b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_57e83913c84e3c1b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_57e83913c84e3c1b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_57e83913c84e3c1b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_57e83913c84e3c1b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_57e83913c84e3c1b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_57e83913c84e3c1b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_57e83913c84e3c1b)]
    fn reference_57e83913c84e3c1b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_57e83913c84e3c1b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6cf277d7d649e44c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6CF277D7D649E44C,
        GROUP_NAME,
        "count_pcre_s_asc_desc_6cf277d7d649e44c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6cf277d7d649e44c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6cf277d7d649e44c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6cf277d7d649e44c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6cf277d7d649e44c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6cf277d7d649e44c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6cf277d7d649e44c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6cf277d7d649e44c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6cf277d7d649e44c)]
    #[bench::space_run(args = (8usize), setup = setup_native_6cf277d7d649e44c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6cf277d7d649e44c)]
    #[bench::alternating(args = (10usize), setup = setup_native_6cf277d7d649e44c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6cf277d7d649e44c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6cf277d7d649e44c)]
    fn native_6cf277d7d649e44c(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6cf277d7d649e44c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6cf277d7d649e44c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6CF277D7D649E44C,
        GROUP_NAME,
        "count_rust_s_asc_desc_6cf277d7d649e44c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6cf277d7d649e44c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6cf277d7d649e44c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6cf277d7d649e44c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6cf277d7d649e44c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6cf277d7d649e44c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6cf277d7d649e44c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6cf277d7d649e44c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6cf277d7d649e44c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6cf277d7d649e44c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6cf277d7d649e44c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6cf277d7d649e44c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6cf277d7d649e44c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6cf277d7d649e44c)]
    fn rust_6cf277d7d649e44c(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6cf277d7d649e44c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6cf277d7d649e44c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6CF277D7D649E44C,
        GROUP_NAME,
        "count_rust_s_asc_desc_6cf277d7d649e44c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6cf277d7d649e44c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6cf277d7d649e44c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6cf277d7d649e44c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6cf277d7d649e44c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6cf277d7d649e44c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6cf277d7d649e44c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6cf277d7d649e44c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6cf277d7d649e44c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6cf277d7d649e44c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6cf277d7d649e44c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6cf277d7d649e44c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6cf277d7d649e44c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6cf277d7d649e44c)]
    fn reference_6cf277d7d649e44c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6cf277d7d649e44c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_31be063d84d54125(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_31BE063D84D54125,
        GROUP_NAME,
        "count_pcre_yaml_md_31be063d84d54125"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_31be063d84d54125)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_31be063d84d54125)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_31be063d84d54125)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_31be063d84d54125)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_31be063d84d54125)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_31be063d84d54125)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_31be063d84d54125)]
    #[bench::zero_run(args = (7usize), setup = setup_native_31be063d84d54125)]
    #[bench::space_run(args = (8usize), setup = setup_native_31be063d84d54125)]
    #[bench::newline_run(args = (9usize), setup = setup_native_31be063d84d54125)]
    #[bench::alternating(args = (10usize), setup = setup_native_31be063d84d54125)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_31be063d84d54125)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_31be063d84d54125)]
    fn native_31be063d84d54125(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_31be063d84d54125"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_31be063d84d54125(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_31BE063D84D54125,
        GROUP_NAME,
        "count_rust_yaml_md_31be063d84d54125"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_31be063d84d54125)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_31be063d84d54125)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_31be063d84d54125)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_31be063d84d54125)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_31be063d84d54125)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_31be063d84d54125)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_31be063d84d54125)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_31be063d84d54125)]
    #[bench::space_run(args = (8usize), setup = setup_rust_31be063d84d54125)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_31be063d84d54125)]
    #[bench::alternating(args = (10usize), setup = setup_rust_31be063d84d54125)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_31be063d84d54125)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_31be063d84d54125)]
    fn rust_31be063d84d54125(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_31be063d84d54125"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_31be063d84d54125(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_31BE063D84D54125,
        GROUP_NAME,
        "count_rust_yaml_md_31be063d84d54125"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_31be063d84d54125)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_31be063d84d54125)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_31be063d84d54125)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_31be063d84d54125)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_31be063d84d54125)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_31be063d84d54125)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_31be063d84d54125)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_31be063d84d54125)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_31be063d84d54125)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_31be063d84d54125)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_31be063d84d54125)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_31be063d84d54125)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_31be063d84d54125)]
    fn reference_31be063d84d54125(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_31be063d84d54125"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_575ea87fdd62f473(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_575EA87FDD62F473,
        GROUP_NAME,
        "count_rust_s_b_extends_implements_575ea87fdd62f473"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_575ea87fdd62f473)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_575ea87fdd62f473)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_575ea87fdd62f473)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_575ea87fdd62f473)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_575ea87fdd62f473)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_575ea87fdd62f473)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_575ea87fdd62f473)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_575ea87fdd62f473)]
    #[bench::space_run(args = (8usize), setup = setup_rust_575ea87fdd62f473)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_575ea87fdd62f473)]
    #[bench::alternating(args = (10usize), setup = setup_rust_575ea87fdd62f473)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_575ea87fdd62f473)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_575ea87fdd62f473)]
    fn rust_575ea87fdd62f473(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_575ea87fdd62f473"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_575ea87fdd62f473(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_575EA87FDD62F473,
        GROUP_NAME,
        "count_rust_s_b_extends_implements_575ea87fdd62f473"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_575ea87fdd62f473)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_575ea87fdd62f473)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_575ea87fdd62f473)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_575ea87fdd62f473)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_575ea87fdd62f473)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_575ea87fdd62f473)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_575ea87fdd62f473)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_575ea87fdd62f473)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_575ea87fdd62f473)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_575ea87fdd62f473)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_575ea87fdd62f473)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_575ea87fdd62f473)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_575ea87fdd62f473)]
    fn reference_575ea87fdd62f473(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_575ea87fdd62f473"
        );
        std::hint::black_box(result)
    }
    fn setup_native_82423f7d5a818053(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_82423F7D5A818053,
        GROUP_NAME,
        "count_pcre_s_b_program_function_82423f7d5a818053"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_82423f7d5a818053)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_82423f7d5a818053)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_82423f7d5a818053)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_82423f7d5a818053)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_82423f7d5a818053)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_82423f7d5a818053)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_82423f7d5a818053)]
    #[bench::zero_run(args = (7usize), setup = setup_native_82423f7d5a818053)]
    #[bench::space_run(args = (8usize), setup = setup_native_82423f7d5a818053)]
    #[bench::newline_run(args = (9usize), setup = setup_native_82423f7d5a818053)]
    #[bench::alternating(args = (10usize), setup = setup_native_82423f7d5a818053)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_82423f7d5a818053)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_82423f7d5a818053)]
    fn native_82423f7d5a818053(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_82423f7d5a818053"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_82423f7d5a818053(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_82423F7D5A818053,
        GROUP_NAME,
        "count_rust_s_b_program_function_82423f7d5a818053"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_82423f7d5a818053)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_82423f7d5a818053)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_82423f7d5a818053)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_82423f7d5a818053)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_82423f7d5a818053)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_82423f7d5a818053)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_82423f7d5a818053)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_82423f7d5a818053)]
    #[bench::space_run(args = (8usize), setup = setup_rust_82423f7d5a818053)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_82423f7d5a818053)]
    #[bench::alternating(args = (10usize), setup = setup_rust_82423f7d5a818053)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_82423f7d5a818053)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_82423f7d5a818053)]
    fn rust_82423f7d5a818053(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_82423f7d5a818053"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_82423f7d5a818053(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_82423F7D5A818053,
        GROUP_NAME,
        "count_rust_s_b_program_function_82423f7d5a818053"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_82423f7d5a818053)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_82423f7d5a818053)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_82423f7d5a818053)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_82423f7d5a818053)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_82423f7d5a818053)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_82423f7d5a818053)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_82423f7d5a818053)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_82423f7d5a818053)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_82423f7d5a818053)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_82423f7d5a818053)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_82423f7d5a818053)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_82423f7d5a818053)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_82423f7d5a818053)]
    fn reference_82423f7d5a818053(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_82423f7d5a818053"
        );
        std::hint::black_box(result)
    }
    fn setup_native_38f6f078bd01e395(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_38F6F078BD01E395,
        GROUP_NAME,
        "count_pcre_yml_yaml_38f6f078bd01e395"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_38f6f078bd01e395)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_38f6f078bd01e395)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_38f6f078bd01e395)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_38f6f078bd01e395)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_38f6f078bd01e395)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_38f6f078bd01e395)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_38f6f078bd01e395)]
    #[bench::zero_run(args = (7usize), setup = setup_native_38f6f078bd01e395)]
    #[bench::space_run(args = (8usize), setup = setup_native_38f6f078bd01e395)]
    #[bench::newline_run(args = (9usize), setup = setup_native_38f6f078bd01e395)]
    #[bench::alternating(args = (10usize), setup = setup_native_38f6f078bd01e395)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_38f6f078bd01e395)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_38f6f078bd01e395)]
    fn native_38f6f078bd01e395(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_38f6f078bd01e395"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_38f6f078bd01e395(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_38F6F078BD01E395,
        GROUP_NAME,
        "count_rust_yml_yaml_38f6f078bd01e395"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_38f6f078bd01e395)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_38f6f078bd01e395)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_38f6f078bd01e395)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_38f6f078bd01e395)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_38f6f078bd01e395)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_38f6f078bd01e395)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_38f6f078bd01e395)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_38f6f078bd01e395)]
    #[bench::space_run(args = (8usize), setup = setup_rust_38f6f078bd01e395)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_38f6f078bd01e395)]
    #[bench::alternating(args = (10usize), setup = setup_rust_38f6f078bd01e395)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_38f6f078bd01e395)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_38f6f078bd01e395)]
    fn rust_38f6f078bd01e395(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_38f6f078bd01e395"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_38f6f078bd01e395(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_38F6F078BD01E395,
        GROUP_NAME,
        "count_rust_yml_yaml_38f6f078bd01e395"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_38f6f078bd01e395)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_38f6f078bd01e395)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_38f6f078bd01e395)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_38f6f078bd01e395)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_38f6f078bd01e395)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_38f6f078bd01e395)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_38f6f078bd01e395)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_38f6f078bd01e395)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_38f6f078bd01e395)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_38f6f078bd01e395)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_38f6f078bd01e395)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_38f6f078bd01e395)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_38f6f078bd01e395)]
    fn reference_38f6f078bd01e395(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_38f6f078bd01e395"
        );
        std::hint::black_box(result)
    }
    fn setup_native_07b01fbd3f8fd110(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_07B01FBD3F8FD110,
        GROUP_NAME,
        "count_pcre_default_change_07b01fbd3f8fd110"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_07b01fbd3f8fd110)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_07b01fbd3f8fd110)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_07b01fbd3f8fd110)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_07b01fbd3f8fd110)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_07b01fbd3f8fd110)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_07b01fbd3f8fd110)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_07b01fbd3f8fd110)]
    #[bench::zero_run(args = (7usize), setup = setup_native_07b01fbd3f8fd110)]
    #[bench::space_run(args = (8usize), setup = setup_native_07b01fbd3f8fd110)]
    #[bench::newline_run(args = (9usize), setup = setup_native_07b01fbd3f8fd110)]
    #[bench::alternating(args = (10usize), setup = setup_native_07b01fbd3f8fd110)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_07b01fbd3f8fd110)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_07b01fbd3f8fd110)]
    fn native_07b01fbd3f8fd110(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_07b01fbd3f8fd110"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_07b01fbd3f8fd110(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_07B01FBD3F8FD110,
        GROUP_NAME,
        "count_rust_default_change_07b01fbd3f8fd110"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_07b01fbd3f8fd110)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_07b01fbd3f8fd110)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_07b01fbd3f8fd110)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_07b01fbd3f8fd110)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_07b01fbd3f8fd110)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_07b01fbd3f8fd110)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_07b01fbd3f8fd110)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_07b01fbd3f8fd110)]
    #[bench::space_run(args = (8usize), setup = setup_rust_07b01fbd3f8fd110)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_07b01fbd3f8fd110)]
    #[bench::alternating(args = (10usize), setup = setup_rust_07b01fbd3f8fd110)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_07b01fbd3f8fd110)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_07b01fbd3f8fd110)]
    fn rust_07b01fbd3f8fd110(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_07b01fbd3f8fd110"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_07b01fbd3f8fd110(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_07B01FBD3F8FD110,
        GROUP_NAME,
        "count_rust_default_change_07b01fbd3f8fd110"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_07b01fbd3f8fd110)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_07b01fbd3f8fd110)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_07b01fbd3f8fd110)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_07b01fbd3f8fd110)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_07b01fbd3f8fd110)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_07b01fbd3f8fd110)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_07b01fbd3f8fd110)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_07b01fbd3f8fd110)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_07b01fbd3f8fd110)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_07b01fbd3f8fd110)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_07b01fbd3f8fd110)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_07b01fbd3f8fd110)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_07b01fbd3f8fd110)]
    fn reference_07b01fbd3f8fd110(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_07b01fbd3f8fd110"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ca75cea2effc2027(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CA75CEA2EFFC2027,
        GROUP_NAME,
        "count_pcre_list_detail_response_ca75cea2effc2027"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ca75cea2effc2027)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ca75cea2effc2027)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ca75cea2effc2027)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ca75cea2effc2027)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ca75cea2effc2027)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ca75cea2effc2027)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ca75cea2effc2027)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ca75cea2effc2027)]
    #[bench::space_run(args = (8usize), setup = setup_native_ca75cea2effc2027)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ca75cea2effc2027)]
    #[bench::alternating(args = (10usize), setup = setup_native_ca75cea2effc2027)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ca75cea2effc2027)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ca75cea2effc2027)]
    fn native_ca75cea2effc2027(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ca75cea2effc2027"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ca75cea2effc2027(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CA75CEA2EFFC2027,
        GROUP_NAME,
        "count_rust_list_detail_response_ca75cea2effc2027"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ca75cea2effc2027)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ca75cea2effc2027)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ca75cea2effc2027)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ca75cea2effc2027)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ca75cea2effc2027)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ca75cea2effc2027)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ca75cea2effc2027)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ca75cea2effc2027)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ca75cea2effc2027)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ca75cea2effc2027)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ca75cea2effc2027)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ca75cea2effc2027)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ca75cea2effc2027)]
    fn rust_ca75cea2effc2027(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ca75cea2effc2027"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca75cea2effc2027(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA75CEA2EFFC2027,
        GROUP_NAME,
        "count_rust_list_detail_response_ca75cea2effc2027"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca75cea2effc2027)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca75cea2effc2027)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca75cea2effc2027)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca75cea2effc2027)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca75cea2effc2027)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca75cea2effc2027)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca75cea2effc2027)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca75cea2effc2027)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca75cea2effc2027)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca75cea2effc2027)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca75cea2effc2027)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca75cea2effc2027)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca75cea2effc2027)]
    fn reference_ca75cea2effc2027(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca75cea2effc2027"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9fe09eb42ec265cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9FE09EB42EC265CC,
        GROUP_NAME,
        "count_pcre_ptst_d_d_9fe09eb42ec265cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9fe09eb42ec265cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9fe09eb42ec265cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9fe09eb42ec265cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9fe09eb42ec265cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9fe09eb42ec265cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9fe09eb42ec265cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9fe09eb42ec265cc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9fe09eb42ec265cc)]
    #[bench::space_run(args = (8usize), setup = setup_native_9fe09eb42ec265cc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9fe09eb42ec265cc)]
    #[bench::alternating(args = (10usize), setup = setup_native_9fe09eb42ec265cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9fe09eb42ec265cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9fe09eb42ec265cc)]
    fn native_9fe09eb42ec265cc(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9fe09eb42ec265cc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9fe09eb42ec265cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9FE09EB42EC265CC,
        GROUP_NAME,
        "count_rust_ptst_d_d_9fe09eb42ec265cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9fe09eb42ec265cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9fe09eb42ec265cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9fe09eb42ec265cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9fe09eb42ec265cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9fe09eb42ec265cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9fe09eb42ec265cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9fe09eb42ec265cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9fe09eb42ec265cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9fe09eb42ec265cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9fe09eb42ec265cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9fe09eb42ec265cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9fe09eb42ec265cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9fe09eb42ec265cc)]
    fn rust_9fe09eb42ec265cc(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9fe09eb42ec265cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9fe09eb42ec265cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9FE09EB42EC265CC,
        GROUP_NAME,
        "count_rust_ptst_d_d_9fe09eb42ec265cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9fe09eb42ec265cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9fe09eb42ec265cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9fe09eb42ec265cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9fe09eb42ec265cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9fe09eb42ec265cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9fe09eb42ec265cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9fe09eb42ec265cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9fe09eb42ec265cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9fe09eb42ec265cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9fe09eb42ec265cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9fe09eb42ec265cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9fe09eb42ec265cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9fe09eb42ec265cc)]
    fn reference_9fe09eb42ec265cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9fe09eb42ec265cc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3c0197c80d1e77ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3C0197C80D1E77BA, GROUP_NAME, "count_rust_w_3c0197c80d1e77ba")]
    #[bench::empty(args = (0usize), setup = setup_rust_3c0197c80d1e77ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3c0197c80d1e77ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3c0197c80d1e77ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3c0197c80d1e77ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3c0197c80d1e77ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3c0197c80d1e77ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3c0197c80d1e77ba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3c0197c80d1e77ba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3c0197c80d1e77ba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3c0197c80d1e77ba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3c0197c80d1e77ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3c0197c80d1e77ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3c0197c80d1e77ba)]
    fn rust_3c0197c80d1e77ba(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3c0197c80d1e77ba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3c0197c80d1e77ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3C0197C80D1E77BA,
        GROUP_NAME,
        "count_rust_w_3c0197c80d1e77ba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3c0197c80d1e77ba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3c0197c80d1e77ba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3c0197c80d1e77ba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3c0197c80d1e77ba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3c0197c80d1e77ba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3c0197c80d1e77ba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3c0197c80d1e77ba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3c0197c80d1e77ba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3c0197c80d1e77ba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3c0197c80d1e77ba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3c0197c80d1e77ba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3c0197c80d1e77ba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3c0197c80d1e77ba)]
    fn reference_3c0197c80d1e77ba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3c0197c80d1e77ba"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ddd61e02b0306ae1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DDD61E02B0306AE1,
        GROUP_NAME,
        "count_pcre_img_a_z0_9_ddd61e02b0306ae1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ddd61e02b0306ae1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ddd61e02b0306ae1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ddd61e02b0306ae1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ddd61e02b0306ae1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ddd61e02b0306ae1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ddd61e02b0306ae1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ddd61e02b0306ae1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ddd61e02b0306ae1)]
    #[bench::space_run(args = (8usize), setup = setup_native_ddd61e02b0306ae1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ddd61e02b0306ae1)]
    #[bench::alternating(args = (10usize), setup = setup_native_ddd61e02b0306ae1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ddd61e02b0306ae1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ddd61e02b0306ae1)]
    fn native_ddd61e02b0306ae1(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ddd61e02b0306ae1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ddd61e02b0306ae1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DDD61E02B0306AE1,
        GROUP_NAME,
        "count_rust_img_a_z0_9_ddd61e02b0306ae1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ddd61e02b0306ae1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ddd61e02b0306ae1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ddd61e02b0306ae1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ddd61e02b0306ae1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ddd61e02b0306ae1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ddd61e02b0306ae1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ddd61e02b0306ae1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ddd61e02b0306ae1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ddd61e02b0306ae1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ddd61e02b0306ae1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ddd61e02b0306ae1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ddd61e02b0306ae1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ddd61e02b0306ae1)]
    fn rust_ddd61e02b0306ae1(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ddd61e02b0306ae1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ddd61e02b0306ae1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DDD61E02B0306AE1,
        GROUP_NAME,
        "count_rust_img_a_z0_9_ddd61e02b0306ae1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ddd61e02b0306ae1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ddd61e02b0306ae1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ddd61e02b0306ae1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ddd61e02b0306ae1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ddd61e02b0306ae1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ddd61e02b0306ae1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ddd61e02b0306ae1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ddd61e02b0306ae1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ddd61e02b0306ae1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ddd61e02b0306ae1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ddd61e02b0306ae1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ddd61e02b0306ae1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ddd61e02b0306ae1)]
    fn reference_ddd61e02b0306ae1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ddd61e02b0306ae1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2444ae3821835ab7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2444AE3821835AB7,
        GROUP_NAME,
        "count_pcre_ptst_d_d_2444ae3821835ab7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2444ae3821835ab7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2444ae3821835ab7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2444ae3821835ab7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2444ae3821835ab7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2444ae3821835ab7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2444ae3821835ab7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2444ae3821835ab7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2444ae3821835ab7)]
    #[bench::space_run(args = (8usize), setup = setup_native_2444ae3821835ab7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2444ae3821835ab7)]
    #[bench::alternating(args = (10usize), setup = setup_native_2444ae3821835ab7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2444ae3821835ab7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2444ae3821835ab7)]
    fn native_2444ae3821835ab7(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2444ae3821835ab7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2444ae3821835ab7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2444AE3821835AB7,
        GROUP_NAME,
        "count_rust_ptst_d_d_2444ae3821835ab7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2444ae3821835ab7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2444ae3821835ab7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2444ae3821835ab7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2444ae3821835ab7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2444ae3821835ab7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2444ae3821835ab7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2444ae3821835ab7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2444ae3821835ab7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2444ae3821835ab7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2444ae3821835ab7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2444ae3821835ab7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2444ae3821835ab7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2444ae3821835ab7)]
    fn rust_2444ae3821835ab7(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2444ae3821835ab7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2444ae3821835ab7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2444AE3821835AB7,
        GROUP_NAME,
        "count_rust_ptst_d_d_2444ae3821835ab7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2444ae3821835ab7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2444ae3821835ab7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2444ae3821835ab7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2444ae3821835ab7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2444ae3821835ab7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2444ae3821835ab7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2444ae3821835ab7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2444ae3821835ab7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2444ae3821835ab7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2444ae3821835ab7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2444ae3821835ab7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2444ae3821835ab7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2444ae3821835ab7)]
    fn reference_2444ae3821835ab7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2444ae3821835ab7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ad61ebc89c3d0823(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AD61EBC89C3D0823,
        GROUP_NAME,
        "count_pcre_remote_agent_php_1_ad61ebc89c3d0823"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ad61ebc89c3d0823)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ad61ebc89c3d0823)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ad61ebc89c3d0823)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ad61ebc89c3d0823)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ad61ebc89c3d0823)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ad61ebc89c3d0823)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ad61ebc89c3d0823)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ad61ebc89c3d0823)]
    #[bench::space_run(args = (8usize), setup = setup_native_ad61ebc89c3d0823)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ad61ebc89c3d0823)]
    #[bench::alternating(args = (10usize), setup = setup_native_ad61ebc89c3d0823)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ad61ebc89c3d0823)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ad61ebc89c3d0823)]
    fn native_ad61ebc89c3d0823(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ad61ebc89c3d0823"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ad61ebc89c3d0823(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AD61EBC89C3D0823,
        GROUP_NAME,
        "count_rust_remote_agent_php_1_ad61ebc89c3d0823"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ad61ebc89c3d0823)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ad61ebc89c3d0823)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ad61ebc89c3d0823)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ad61ebc89c3d0823)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ad61ebc89c3d0823)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ad61ebc89c3d0823)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ad61ebc89c3d0823)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ad61ebc89c3d0823)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ad61ebc89c3d0823)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ad61ebc89c3d0823)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ad61ebc89c3d0823)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ad61ebc89c3d0823)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ad61ebc89c3d0823)]
    fn rust_ad61ebc89c3d0823(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ad61ebc89c3d0823"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad61ebc89c3d0823(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD61EBC89C3D0823,
        GROUP_NAME,
        "count_rust_remote_agent_php_1_ad61ebc89c3d0823"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad61ebc89c3d0823)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad61ebc89c3d0823)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad61ebc89c3d0823)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad61ebc89c3d0823)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad61ebc89c3d0823)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad61ebc89c3d0823)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad61ebc89c3d0823)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad61ebc89c3d0823)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad61ebc89c3d0823)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad61ebc89c3d0823)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad61ebc89c3d0823)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad61ebc89c3d0823)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad61ebc89c3d0823)]
    fn reference_ad61ebc89c3d0823(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad61ebc89c3d0823"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7eb27d0e145ce6c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7EB27D0E145CE6C3,
        GROUP_NAME,
        "count_pcre_asnorganization_s_s_a_7eb27d0e145ce6c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7eb27d0e145ce6c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7eb27d0e145ce6c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7eb27d0e145ce6c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7eb27d0e145ce6c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7eb27d0e145ce6c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7eb27d0e145ce6c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7eb27d0e145ce6c3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7eb27d0e145ce6c3)]
    #[bench::space_run(args = (8usize), setup = setup_native_7eb27d0e145ce6c3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7eb27d0e145ce6c3)]
    #[bench::alternating(args = (10usize), setup = setup_native_7eb27d0e145ce6c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7eb27d0e145ce6c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7eb27d0e145ce6c3)]
    fn native_7eb27d0e145ce6c3(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7eb27d0e145ce6c3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7eb27d0e145ce6c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7EB27D0E145CE6C3,
        GROUP_NAME,
        "count_rust_asnorganization_s_s_a_7eb27d0e145ce6c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7eb27d0e145ce6c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7eb27d0e145ce6c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7eb27d0e145ce6c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7eb27d0e145ce6c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7eb27d0e145ce6c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7eb27d0e145ce6c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7eb27d0e145ce6c3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7eb27d0e145ce6c3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7eb27d0e145ce6c3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7eb27d0e145ce6c3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7eb27d0e145ce6c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7eb27d0e145ce6c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7eb27d0e145ce6c3)]
    fn rust_7eb27d0e145ce6c3(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7eb27d0e145ce6c3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7eb27d0e145ce6c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7EB27D0E145CE6C3,
        GROUP_NAME,
        "count_rust_asnorganization_s_s_a_7eb27d0e145ce6c3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7eb27d0e145ce6c3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7eb27d0e145ce6c3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7eb27d0e145ce6c3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7eb27d0e145ce6c3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7eb27d0e145ce6c3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7eb27d0e145ce6c3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7eb27d0e145ce6c3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7eb27d0e145ce6c3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7eb27d0e145ce6c3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7eb27d0e145ce6c3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7eb27d0e145ce6c3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7eb27d0e145ce6c3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7eb27d0e145ce6c3)]
    fn reference_7eb27d0e145ce6c3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7eb27d0e145ce6c3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_44c99de5e70ada2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_44C99DE5E70ADA2B, GROUP_NAME, "count_pcre_s_s_44c99de5e70ada2b")]
    #[bench::empty(args = (0usize), setup = setup_native_44c99de5e70ada2b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_44c99de5e70ada2b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_44c99de5e70ada2b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_44c99de5e70ada2b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_44c99de5e70ada2b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_44c99de5e70ada2b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_44c99de5e70ada2b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_44c99de5e70ada2b)]
    #[bench::space_run(args = (8usize), setup = setup_native_44c99de5e70ada2b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_44c99de5e70ada2b)]
    #[bench::alternating(args = (10usize), setup = setup_native_44c99de5e70ada2b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_44c99de5e70ada2b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_44c99de5e70ada2b)]
    fn native_44c99de5e70ada2b(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_44c99de5e70ada2b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_44c99de5e70ada2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_44C99DE5E70ADA2B, GROUP_NAME, "count_rust_s_s_44c99de5e70ada2b")]
    #[bench::empty(args = (0usize), setup = setup_rust_44c99de5e70ada2b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_44c99de5e70ada2b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_44c99de5e70ada2b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_44c99de5e70ada2b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_44c99de5e70ada2b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_44c99de5e70ada2b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_44c99de5e70ada2b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_44c99de5e70ada2b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_44c99de5e70ada2b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_44c99de5e70ada2b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_44c99de5e70ada2b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_44c99de5e70ada2b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_44c99de5e70ada2b)]
    fn rust_44c99de5e70ada2b(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_44c99de5e70ada2b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_44c99de5e70ada2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_44C99DE5E70ADA2B,
        GROUP_NAME,
        "count_rust_s_s_44c99de5e70ada2b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_44c99de5e70ada2b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_44c99de5e70ada2b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_44c99de5e70ada2b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_44c99de5e70ada2b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_44c99de5e70ada2b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_44c99de5e70ada2b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_44c99de5e70ada2b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_44c99de5e70ada2b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_44c99de5e70ada2b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_44c99de5e70ada2b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_44c99de5e70ada2b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_44c99de5e70ada2b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_44c99de5e70ada2b)]
    fn reference_44c99de5e70ada2b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_44c99de5e70ada2b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a082ee70c9b6f57d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A082EE70C9B6F57D,
        GROUP_NAME,
        "count_pcre_https_github_archive_release_a082ee70c9b6f57d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a082ee70c9b6f57d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a082ee70c9b6f57d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a082ee70c9b6f57d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a082ee70c9b6f57d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a082ee70c9b6f57d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a082ee70c9b6f57d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a082ee70c9b6f57d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a082ee70c9b6f57d)]
    #[bench::space_run(args = (8usize), setup = setup_native_a082ee70c9b6f57d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a082ee70c9b6f57d)]
    #[bench::alternating(args = (10usize), setup = setup_native_a082ee70c9b6f57d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a082ee70c9b6f57d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a082ee70c9b6f57d)]
    fn native_a082ee70c9b6f57d(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a082ee70c9b6f57d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a082ee70c9b6f57d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A082EE70C9B6F57D,
        GROUP_NAME,
        "count_rust_https_github_archive_release_a082ee70c9b6f57d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a082ee70c9b6f57d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a082ee70c9b6f57d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a082ee70c9b6f57d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a082ee70c9b6f57d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a082ee70c9b6f57d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a082ee70c9b6f57d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a082ee70c9b6f57d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a082ee70c9b6f57d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a082ee70c9b6f57d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a082ee70c9b6f57d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a082ee70c9b6f57d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a082ee70c9b6f57d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a082ee70c9b6f57d)]
    fn rust_a082ee70c9b6f57d(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a082ee70c9b6f57d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a082ee70c9b6f57d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A082EE70C9B6F57D,
        GROUP_NAME,
        "count_rust_https_github_archive_release_a082ee70c9b6f57d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a082ee70c9b6f57d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a082ee70c9b6f57d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a082ee70c9b6f57d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a082ee70c9b6f57d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a082ee70c9b6f57d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a082ee70c9b6f57d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a082ee70c9b6f57d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a082ee70c9b6f57d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a082ee70c9b6f57d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a082ee70c9b6f57d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a082ee70c9b6f57d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a082ee70c9b6f57d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a082ee70c9b6f57d)]
    fn reference_a082ee70c9b6f57d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a082ee70c9b6f57d"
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
                criterion::BenchmarkId::new(NATIVE_C1A25B79C65D479F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c1a25b79c65d479f(regime);
                    bencher.iter(|| native_c1a25b79c65d479f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C1A25B79C65D479F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c1a25b79c65d479f(regime);
                    bencher.iter(|| rust_c1a25b79c65d479f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C1A25B79C65D479F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c1a25b79c65d479f(regime);
                    bencher.iter(|| reference_c1a25b79c65d479f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C884E7FFFB077AF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c884e7fffb077af7(regime);
                    bencher.iter(|| native_c884e7fffb077af7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C884E7FFFB077AF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c884e7fffb077af7(regime);
                    bencher.iter(|| rust_c884e7fffb077af7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C884E7FFFB077AF7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c884e7fffb077af7(regime);
                    bencher.iter(|| reference_c884e7fffb077af7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CDACA540DF553F4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cdaca540df553f4f(regime);
                    bencher.iter(|| native_cdaca540df553f4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CDACA540DF553F4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cdaca540df553f4f(regime);
                    bencher.iter(|| rust_cdaca540df553f4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CDACA540DF553F4F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cdaca540df553f4f(regime);
                    bencher.iter(|| reference_cdaca540df553f4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EC99500706D1B6E0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ec99500706d1b6e0(regime);
                    bencher.iter(|| native_ec99500706d1b6e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC99500706D1B6E0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec99500706d1b6e0(regime);
                    bencher.iter(|| rust_ec99500706d1b6e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC99500706D1B6E0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec99500706d1b6e0(regime);
                    bencher.iter(|| reference_ec99500706d1b6e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EDBEAB36D86EF469.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_edbeab36d86ef469(regime);
                    bencher.iter(|| native_edbeab36d86ef469(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EDBEAB36D86EF469.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_edbeab36d86ef469(regime);
                    bencher.iter(|| rust_edbeab36d86ef469(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EDBEAB36D86EF469.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_edbeab36d86ef469(regime);
                    bencher.iter(|| reference_edbeab36d86ef469(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EF913E4A9605C843.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ef913e4a9605c843(regime);
                    bencher.iter(|| native_ef913e4a9605c843(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EF913E4A9605C843.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ef913e4a9605c843(regime);
                    bencher.iter(|| rust_ef913e4a9605c843(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EF913E4A9605C843.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ef913e4a9605c843(regime);
                    bencher.iter(|| reference_ef913e4a9605c843(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F021E2DDAB101E76.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f021e2ddab101e76(regime);
                    bencher.iter(|| native_f021e2ddab101e76(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F021E2DDAB101E76.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f021e2ddab101e76(regime);
                    bencher.iter(|| rust_f021e2ddab101e76(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F021E2DDAB101E76.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f021e2ddab101e76(regime);
                    bencher.iter(|| reference_f021e2ddab101e76(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F24B5E6BE0E43941.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f24b5e6be0e43941(regime);
                    bencher.iter(|| native_f24b5e6be0e43941(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F24B5E6BE0E43941.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f24b5e6be0e43941(regime);
                    bencher.iter(|| rust_f24b5e6be0e43941(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F24B5E6BE0E43941.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f24b5e6be0e43941(regime);
                    bencher.iter(|| reference_f24b5e6be0e43941(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FD8FE8B5B2358846.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fd8fe8b5b2358846(regime);
                    bencher.iter(|| native_fd8fe8b5b2358846(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FD8FE8B5B2358846.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fd8fe8b5b2358846(regime);
                    bencher.iter(|| rust_fd8fe8b5b2358846(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FD8FE8B5B2358846.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fd8fe8b5b2358846(regime);
                    bencher.iter(|| reference_fd8fe8b5b2358846(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_883859FB91B81235.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_883859fb91b81235(regime);
                    bencher.iter(|| native_883859fb91b81235(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_883859FB91B81235.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_883859fb91b81235(regime);
                    bencher.iter(|| rust_883859fb91b81235(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_883859FB91B81235.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_883859fb91b81235(regime);
                    bencher.iter(|| reference_883859fb91b81235(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E4EAF3F888D42329.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e4eaf3f888d42329(regime);
                    bencher.iter(|| rust_e4eaf3f888d42329(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E4EAF3F888D42329.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e4eaf3f888d42329(regime);
                    bencher.iter(|| reference_e4eaf3f888d42329(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A237EF86819387A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a237ef86819387a3(regime);
                    bencher.iter(|| native_a237ef86819387a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A237EF86819387A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a237ef86819387a3(regime);
                    bencher.iter(|| rust_a237ef86819387a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A237EF86819387A3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a237ef86819387a3(regime);
                    bencher.iter(|| reference_a237ef86819387a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A6CB149DB1A52F92.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a6cb149db1a52f92(regime);
                    bencher.iter(|| native_a6cb149db1a52f92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A6CB149DB1A52F92.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a6cb149db1a52f92(regime);
                    bencher.iter(|| rust_a6cb149db1a52f92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A6CB149DB1A52F92.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a6cb149db1a52f92(regime);
                    bencher.iter(|| reference_a6cb149db1a52f92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3AD9F23E36042120.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3ad9f23e36042120(regime);
                    bencher.iter(|| rust_3ad9f23e36042120(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3AD9F23E36042120.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3ad9f23e36042120(regime);
                    bencher.iter(|| reference_3ad9f23e36042120(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A58138224350E653.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a58138224350e653(regime);
                    bencher.iter(|| native_a58138224350e653(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A58138224350E653.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a58138224350e653(regime);
                    bencher.iter(|| rust_a58138224350e653(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A58138224350E653.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a58138224350e653(regime);
                    bencher.iter(|| reference_a58138224350e653(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A691461659B4185B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a691461659b4185b(regime);
                    bencher.iter(|| native_a691461659b4185b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A691461659B4185B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a691461659b4185b(regime);
                    bencher.iter(|| rust_a691461659b4185b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A691461659B4185B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a691461659b4185b(regime);
                    bencher.iter(|| reference_a691461659b4185b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_57E83913C84E3C1B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_57e83913c84e3c1b(regime);
                    bencher.iter(|| rust_57e83913c84e3c1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_57E83913C84E3C1B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_57e83913c84e3c1b(regime);
                    bencher.iter(|| reference_57e83913c84e3c1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6CF277D7D649E44C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6cf277d7d649e44c(regime);
                    bencher.iter(|| native_6cf277d7d649e44c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6CF277D7D649E44C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6cf277d7d649e44c(regime);
                    bencher.iter(|| rust_6cf277d7d649e44c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6CF277D7D649E44C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6cf277d7d649e44c(regime);
                    bencher.iter(|| reference_6cf277d7d649e44c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_31BE063D84D54125.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_31be063d84d54125(regime);
                    bencher.iter(|| native_31be063d84d54125(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_31BE063D84D54125.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_31be063d84d54125(regime);
                    bencher.iter(|| rust_31be063d84d54125(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_31BE063D84D54125.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_31be063d84d54125(regime);
                    bencher.iter(|| reference_31be063d84d54125(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_575EA87FDD62F473.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_575ea87fdd62f473(regime);
                    bencher.iter(|| rust_575ea87fdd62f473(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_575EA87FDD62F473.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_575ea87fdd62f473(regime);
                    bencher.iter(|| reference_575ea87fdd62f473(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_82423F7D5A818053.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_82423f7d5a818053(regime);
                    bencher.iter(|| native_82423f7d5a818053(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_82423F7D5A818053.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_82423f7d5a818053(regime);
                    bencher.iter(|| rust_82423f7d5a818053(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_82423F7D5A818053.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_82423f7d5a818053(regime);
                    bencher.iter(|| reference_82423f7d5a818053(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_38F6F078BD01E395.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_38f6f078bd01e395(regime);
                    bencher.iter(|| native_38f6f078bd01e395(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_38F6F078BD01E395.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_38f6f078bd01e395(regime);
                    bencher.iter(|| rust_38f6f078bd01e395(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_38F6F078BD01E395.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_38f6f078bd01e395(regime);
                    bencher.iter(|| reference_38f6f078bd01e395(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_07B01FBD3F8FD110.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_07b01fbd3f8fd110(regime);
                    bencher.iter(|| native_07b01fbd3f8fd110(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_07B01FBD3F8FD110.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_07b01fbd3f8fd110(regime);
                    bencher.iter(|| rust_07b01fbd3f8fd110(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_07B01FBD3F8FD110.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_07b01fbd3f8fd110(regime);
                    bencher.iter(|| reference_07b01fbd3f8fd110(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CA75CEA2EFFC2027.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ca75cea2effc2027(regime);
                    bencher.iter(|| native_ca75cea2effc2027(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CA75CEA2EFFC2027.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ca75cea2effc2027(regime);
                    bencher.iter(|| rust_ca75cea2effc2027(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA75CEA2EFFC2027.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca75cea2effc2027(regime);
                    bencher.iter(|| reference_ca75cea2effc2027(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9FE09EB42EC265CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9fe09eb42ec265cc(regime);
                    bencher.iter(|| native_9fe09eb42ec265cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9FE09EB42EC265CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9fe09eb42ec265cc(regime);
                    bencher.iter(|| rust_9fe09eb42ec265cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9FE09EB42EC265CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9fe09eb42ec265cc(regime);
                    bencher.iter(|| reference_9fe09eb42ec265cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3C0197C80D1E77BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3c0197c80d1e77ba(regime);
                    bencher.iter(|| rust_3c0197c80d1e77ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3C0197C80D1E77BA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3c0197c80d1e77ba(regime);
                    bencher.iter(|| reference_3c0197c80d1e77ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DDD61E02B0306AE1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ddd61e02b0306ae1(regime);
                    bencher.iter(|| native_ddd61e02b0306ae1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DDD61E02B0306AE1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ddd61e02b0306ae1(regime);
                    bencher.iter(|| rust_ddd61e02b0306ae1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DDD61E02B0306AE1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ddd61e02b0306ae1(regime);
                    bencher.iter(|| reference_ddd61e02b0306ae1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2444AE3821835AB7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2444ae3821835ab7(regime);
                    bencher.iter(|| native_2444ae3821835ab7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2444AE3821835AB7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2444ae3821835ab7(regime);
                    bencher.iter(|| rust_2444ae3821835ab7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2444AE3821835AB7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2444ae3821835ab7(regime);
                    bencher.iter(|| reference_2444ae3821835ab7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AD61EBC89C3D0823.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ad61ebc89c3d0823(regime);
                    bencher.iter(|| native_ad61ebc89c3d0823(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AD61EBC89C3D0823.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ad61ebc89c3d0823(regime);
                    bencher.iter(|| rust_ad61ebc89c3d0823(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD61EBC89C3D0823.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad61ebc89c3d0823(regime);
                    bencher.iter(|| reference_ad61ebc89c3d0823(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7EB27D0E145CE6C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7eb27d0e145ce6c3(regime);
                    bencher.iter(|| native_7eb27d0e145ce6c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7EB27D0E145CE6C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7eb27d0e145ce6c3(regime);
                    bencher.iter(|| rust_7eb27d0e145ce6c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7EB27D0E145CE6C3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7eb27d0e145ce6c3(regime);
                    bencher.iter(|| reference_7eb27d0e145ce6c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_44C99DE5E70ADA2B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_44c99de5e70ada2b(regime);
                    bencher.iter(|| native_44c99de5e70ada2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_44C99DE5E70ADA2B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_44c99de5e70ada2b(regime);
                    bencher.iter(|| rust_44c99de5e70ada2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_44C99DE5E70ADA2B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_44c99de5e70ada2b(regime);
                    bencher.iter(|| reference_44c99de5e70ada2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A082EE70C9B6F57D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a082ee70c9b6f57d(regime);
                    bencher.iter(|| native_a082ee70c9b6f57d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A082EE70C9B6F57D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a082ee70c9b6f57d(regime);
                    bencher.iter(|| rust_a082ee70c9b6f57d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A082EE70C9B6F57D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a082ee70c9b6f57d(regime);
                    bencher.iter(|| reference_a082ee70c9b6f57d(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_C1A25B79C65D479F , RUST_C1A25B79C65D479F , REFERENCE_C1A25B79C65D479F , NATIVE_C884E7FFFB077AF7 , RUST_C884E7FFFB077AF7 , REFERENCE_C884E7FFFB077AF7 , NATIVE_CDACA540DF553F4F , RUST_CDACA540DF553F4F , REFERENCE_CDACA540DF553F4F , NATIVE_EC99500706D1B6E0 , RUST_EC99500706D1B6E0 , REFERENCE_EC99500706D1B6E0 , NATIVE_EDBEAB36D86EF469 , RUST_EDBEAB36D86EF469 , REFERENCE_EDBEAB36D86EF469 , NATIVE_EF913E4A9605C843 , RUST_EF913E4A9605C843 , REFERENCE_EF913E4A9605C843 , NATIVE_F021E2DDAB101E76 , RUST_F021E2DDAB101E76 , REFERENCE_F021E2DDAB101E76 , NATIVE_F24B5E6BE0E43941 , RUST_F24B5E6BE0E43941 , REFERENCE_F24B5E6BE0E43941 , NATIVE_FD8FE8B5B2358846 , RUST_FD8FE8B5B2358846 , REFERENCE_FD8FE8B5B2358846 , NATIVE_883859FB91B81235 , RUST_883859FB91B81235 , REFERENCE_883859FB91B81235 , RUST_E4EAF3F888D42329 , REFERENCE_E4EAF3F888D42329 , NATIVE_A237EF86819387A3 , RUST_A237EF86819387A3 , REFERENCE_A237EF86819387A3 , NATIVE_A6CB149DB1A52F92 , RUST_A6CB149DB1A52F92 , REFERENCE_A6CB149DB1A52F92 , RUST_3AD9F23E36042120 , REFERENCE_3AD9F23E36042120 , NATIVE_A58138224350E653 , RUST_A58138224350E653 , REFERENCE_A58138224350E653 , NATIVE_A691461659B4185B , RUST_A691461659B4185B , REFERENCE_A691461659B4185B , RUST_57E83913C84E3C1B , REFERENCE_57E83913C84E3C1B , NATIVE_6CF277D7D649E44C , RUST_6CF277D7D649E44C , REFERENCE_6CF277D7D649E44C , NATIVE_31BE063D84D54125 , RUST_31BE063D84D54125 , REFERENCE_31BE063D84D54125 , RUST_575EA87FDD62F473 , REFERENCE_575EA87FDD62F473 , NATIVE_82423F7D5A818053 , RUST_82423F7D5A818053 , REFERENCE_82423F7D5A818053 , NATIVE_38F6F078BD01E395 , RUST_38F6F078BD01E395 , REFERENCE_38F6F078BD01E395 , NATIVE_07B01FBD3F8FD110 , RUST_07B01FBD3F8FD110 , REFERENCE_07B01FBD3F8FD110 , NATIVE_CA75CEA2EFFC2027 , RUST_CA75CEA2EFFC2027 , REFERENCE_CA75CEA2EFFC2027 , NATIVE_9FE09EB42EC265CC , RUST_9FE09EB42EC265CC , REFERENCE_9FE09EB42EC265CC , RUST_3C0197C80D1E77BA , REFERENCE_3C0197C80D1E77BA , NATIVE_DDD61E02B0306AE1 , RUST_DDD61E02B0306AE1 , REFERENCE_DDD61E02B0306AE1 , NATIVE_2444AE3821835AB7 , RUST_2444AE3821835AB7 , REFERENCE_2444AE3821835AB7 , NATIVE_AD61EBC89C3D0823 , RUST_AD61EBC89C3D0823 , REFERENCE_AD61EBC89C3D0823 , NATIVE_7EB27D0E145CE6C3 , RUST_7EB27D0E145CE6C3 , REFERENCE_7EB27D0E145CE6C3 , NATIVE_44C99DE5E70ADA2B , RUST_44C99DE5E70ADA2B , REFERENCE_44C99DE5E70ADA2B , NATIVE_A082EE70C9B6F57D , RUST_A082EE70C9B6F57D , REFERENCE_A082EE70C9B6F57D] , } , } ,);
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
