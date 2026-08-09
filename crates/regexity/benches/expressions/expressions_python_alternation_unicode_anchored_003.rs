//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_alternation_unicode_anchored_003";
regexity::regex!(
    Native0,
    "certificates\\.(.+)\\.(cert|client-cert)$",
    dialect = Python
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "certificates\\.(.+)\\.(cert|client-cert)$",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "blk\\.(?P<bid>\\d+)\\.ffn_(?P<proj>down|gate|up)_projs\\.weight$",
    dialect = Python
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "blk\\.(?P<bid>\\d+)\\.ffn_(?P<proj>down|gate|up)_projs\\.weight$",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "\n    (   # This 'extends' _anon_identifier_re with the ordinary identifiers,\n        # make sure they are in sync.\n        (~?\\b[a-zA-Z_])  # ordinary identifiers\n    |   (@[a-zA-Z0-9_])  # our extension for names of anonymous entities\n    )\n    [a-zA-Z0-9_]*\\b\n    ",
    dialect = Python
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "\n    (   # This 'extends' _anon_identifier_re with the ordinary identifiers,\n        # make sure they are in sync.\n        (~?\\b[a-zA-Z_])  # ordinary identifiers\n    |   (@[a-zA-Z0-9_])  # our extension for names of anonymous entities\n    )\n    [a-zA-Z0-9_]*\\b\n    ",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "\n    ^                           # Start of the string\n    (?:\\++|00)                  # Match one or more '+' or '00' at the beginning\n    (?P<phone_number>[1-9]\\d*)  # a non-zero digit followed by any digits\n    $                           # End of the string\n    ",
    dialect = Python
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "\n    ^                           # Start of the string\n    (?:\\++|00)                  # Match one or more '+' or '00' at the beginning\n    (?P<phone_number>[1-9]\\d*)  # a non-zero digit followed by any digits\n    $                           # End of the string\n    ",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\.\\d+(\\.|$)", dialect = Python);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\.\\d+(\\.|$)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "for\\s+(all|every)\\s+customers?\\b",
    dialect = Python
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "for\\s+(all|every)\\s+customers?\\b", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "<a [^>]*\\bhref=\"(?P<path>/(?:cookscountry/|cooksillustrated/)?episode/(?P<id>\\d+)-[^\"]+)\"[^>]*>\\s*<h3[^>]*>(?P<title>[^<]+)</h3>",
    dialect = Python
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "<a [^>]*\\bhref=\"(?P<path>/(?:cookscountry/|cooksillustrated/)?episode/(?P<id>\\d+)-[^\"]+)\"[^>]*>\\s*<h3[^>]*>(?P<title>[^<]+)</h3>",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "-isysroot\\s*\\S+(?:\\s|$)", dialect = Python);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "-isysroot\\s*\\S+(?:\\s|$)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "\n    \\s*\n    (?: return\n    |   break\n    |   continue\n    |   raise\n    |   pass\n    )\n    \\b\n",
    dialect = Python
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "\n    \\s*\n    (?: return\n    |   break\n    |   continue\n    |   raise\n    |   pass\n    )\n    \\b\n",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "_(?:(?P<height>\\d+)|(?P<bitrate>\\d+)k)\\.mp4$",
    dialect = Python
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "_(?:(?P<height>\\d+)|(?P<bitrate>\\d+)k)\\.mp4$",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "(?:^|[^a-z])(true|false)(?:[^a-z]|$)",
    dialect = Python
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "(?:^|[^a-z])(true|false)(?:[^a-z]|$)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "(?:^|\\s)#(\\d+)", dialect = Python);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "(?:^|\\s)#(\\d+)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "(?:^|\\s)N/A\\b", dialect = Python);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "(?:^|\\s)N/A\\b", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^(\\'.*\\')|(\".*\")$", dialect = Python);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^(\\'.*\\')|(\".*\")$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^(>>>>>>)|(\\s*\\d+:)", dialect = Python);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^(>>>>>>)|(\\s*\\d+:)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^[\\[\\]{}&*!|>%@`#\\'\"-]|:\\s|:$|\\s#|^\\s|\\s$",
    dialect = Python
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "^[\\[\\]{}&*!|>%@`#\\'\"-]|:\\s|:$|\\s#|^\\s|\\s$",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^[^{]*\\}|\\{[^}]*$", dialect = Python);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^[^{]*\\}|\\{[^}]*$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^[\\d\\W]|[^\\w]", dialect = Python);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^[\\d\\W]|[^\\w]", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^\n\\#([0-9a-f]{6})$|\ncolor\\(([0-9]{1,3})\\)$|\nrgb\\(([\\d\\s,]+)\\)$\n",
    dialect = Python
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^\n\\#([0-9a-f]{6})$|\ncolor\\(([0-9]{1,3})\\)$|\nrgb\\(([\\d\\s,]+)\\)$\n",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "\n                (?P<WHITESPACES>[ \\t]+)                    | # spaces and horizontal tabs\n                (?P<NUMBER>[0-9]+\\b)                       | # decimal integer\n                (?P<NAME>n\\b)                              | # only n is allowed\n                (?P<PARENTHESIS>[()])                      |\n                (?P<OPERATOR>[-*/%+?:]|[><!]=?|==|&&|\\|\\|) | # !, *, /, %, +, -, <, >,\n                                                             # <=, >=, ==, !=, &&, ||,\n                                                             # ? :\n                                                             # unary and bitwise ops\n                                                             # not allowed\n                (?P<INVALID>\\w+|.)                           # invalid token\n            ",
    dialect = Python
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "\n                (?P<WHITESPACES>[ \\t]+)                    | # spaces and horizontal tabs\n                (?P<NUMBER>[0-9]+\\b)                       | # decimal integer\n                (?P<NAME>n\\b)                              | # only n is allowed\n                (?P<PARENTHESIS>[()])                      |\n                (?P<OPERATOR>[-*/%+?:]|[><!]=?|==|&&|\\|\\|) | # !, *, /, %, +, -, <, >,\n                                                             # <=, >=, ==, !=, &&, ||,\n                                                             # ? :\n                                                             # unary and bitwise ops\n                                                             # not allowed\n                (?P<INVALID>\\w+|.)                           # invalid token\n            ",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "\n                ^\n                    (?:Manufacturer:\\s+(?P<system_vendor>.+))|\n                    (?:Type:\\s+(?P<product_name>.+))|\n                    (?:Sequence\\ Code:\\s+0+(?P<product_serial>.+))\n                $\n            ",
    dialect = Python
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "\n                ^\n                    (?:Manufacturer:\\s+(?P<system_vendor>.+))|\n                    (?:Type:\\s+(?P<product_name>.+))|\n                    (?:Sequence\\ Code:\\s+0+(?P<product_serial>.+))\n                $\n            ",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "\n        \\[\\s*\\]\n    |   \\(\\s*\\)\n    |   \\+\\+ | --\n    |   ->\\*? | \\,\n    |   (<<|>>)=? | && | \\|\\|\n    |   <=>\n    |   [!<>=/*%+|&^~-]=?\n    |   (\\b(and|and_eq|bitand|bitor|compl|not|not_eq|or|or_eq|xor|xor_eq)\\b)\n    ",
    dialect = Python
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "\n        \\[\\s*\\]\n    |   \\(\\s*\\)\n    |   \\+\\+ | --\n    |   ->\\*? | \\,\n    |   (<<|>>)=? | && | \\|\\|\n    |   <=>\n    |   [!<>=/*%+|&^~-]=?\n    |   (\\b(and|and_eq|bitand|bitor|compl|not|not_eq|or|or_eq|xor|xor_eq)\\b)\n    ",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "\n            \"[^\"]*(?:\"|$)  # double-quoted string that ends with double quote or EOF\n            |\n            '[^']*(?:'|$)  # single-quoted string that ends with double quote or EOF\n        ",
    dialect = Python
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "\n            \"[^\"]*(?:\"|$)  # double-quoted string that ends with double quote or EOF\n            |\n            '[^']*(?:'|$)  # single-quoted string that ends with double quote or EOF\n        ",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "XXX|__|_$|^MBEDTLS_.*CONFIG_FILE$|MBEDTLS_TEST_LIBTESTDRIVER*|PSA_CRYPTO_DRIVER_TEST",
    dialect = Python
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "XXX|__|_$|^MBEDTLS_.*CONFIG_FILE$|MBEDTLS_TEST_LIBTESTDRIVER*|PSA_CRYPTO_DRIVER_TEST",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
static ENTRIES: [support::Entry; 24usize] = [
    support::Entry {
        local: 0usize,
        index: 13138usize,
        id: "6e4bc1c66c317a3e",
        pattern: "certificates\\.(.+)\\.(cert|client-cert)$",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/console/commands/config.py#L312",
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
        index: 13108usize,
        id: "08713d607616b8e5",
        pattern: "blk\\.(?P<bid>\\d+)\\.ffn_(?P<proj>down|gate|up)_projs\\.weight$",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/modeling_gguf_pytorch_utils.py#L184",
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
        index: 37usize,
        id: "9f27350e2fc4d6ad",
        pattern: "\n    (   # This 'extends' _anon_identifier_re with the ordinary identifiers,\n        # make sure they are in sync.\n        (~?\\b[a-zA-Z_])  # ordinary identifiers\n    |   (@[a-zA-Z0-9_])  # our extension for names of anonymous entities\n    )\n    [a-zA-Z0-9_]*\\b\n    ",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/util/cfamily.py#L28",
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
        index: 15412usize,
        id: "1e74ea43269aa8d2",
        pattern: "\n    ^                           # Start of the string\n    (?:\\++|00)                  # Match one or more '+' or '00' at the beginning\n    (?P<phone_number>[1-9]\\d*)  # a non-zero digit followed by any digits\n    $                           # End of the string\n    ",
        engine: "Python re",
        url: "https://github.com/chandsharma/odoo19-enterprise-crack/blob/5787e740c4b3db81d5245c476140cc4af51d4c96/voip/models/utils.py#L10",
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
        index: 6704usize,
        id: "344394ad06043609",
        pattern: "\\.\\d+(\\.|$)",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/distributed/tensor_parallel.py#L42",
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
        index: 15590usize,
        id: "b074b3fe71423d49",
        pattern: "for\\s+(all|every)\\s+customers?\\b",
        engine: "Python re",
        url: "https://github.com/anjijava16/account_check_agentic_orchestrator/blob/82d048c80f59fd885fe496d41f28aa74b8332b60/app/security/guardrails.py#L37",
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
        index: 4347usize,
        id: "e1706fc56086972b",
        pattern: "<a [^>]*\\bhref=\"(?P<path>/(?:cookscountry/|cooksillustrated/)?episode/(?P<id>\\d+)-[^\"]+)\"[^>]*>\\s*<h3[^>]*>(?P<title>[^<]+)</h3>",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/americastestkitchen.py#L216",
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
        index: 3399usize,
        id: "d048930d3b1e027e",
        pattern: "-isysroot\\s*\\S+(?:\\s|$)",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/_osx_support.py#L353",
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
        index: 59usize,
        id: "2632b6cbd30d12db",
        pattern: "\n    \\s*\n    (?: return\n    |   break\n    |   continue\n    |   raise\n    |   pass\n    )\n    \\b\n",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/idlelib/pyparse.py#L81",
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
        index: 12976usize,
        id: "993ee034e158239c",
        pattern: "_(?:(?P<height>\\d+)|(?P<bitrate>\\d+)k)\\.mp4$",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/abc.py#L162",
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
        index: 15357usize,
        id: "43b85cb1207b7741",
        pattern: "(?:^|[^a-z])(true|false)(?:[^a-z]|$)",
        engine: "Python re",
        url: "https://github.com/CSalcedoDataBI/dax-for-agents/blob/1df40774fb1814232af16338d54612ade4b09c59/skills/dax-reference/scripts/sync_query_docs.py#L671",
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
        index: 1068usize,
        id: "d8fc1416fbf1ab0b",
        pattern: "(?:^|\\s)#(\\d+)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/hacking/backport/backport_of_line_adder.py#L31",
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
        index: 1074usize,
        id: "bc44555a528502b0",
        pattern: "(?:^|\\s)N/A\\b",
        engine: "Python re",
        url: "https://github.com/django/django/blob/0b40210e4808937a7c0922e8b7502bff4752faa3/scripts/pr_quality/check_pr.py#L233",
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
        index: 9880usize,
        id: "d908c878c3ca45eb",
        pattern: "^(\\'.*\\')|(\".*\")$",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/core/magics/osm.py#L841",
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
        index: 15013usize,
        id: "372439153264316d",
        pattern: "^(>>>>>>)|(\\s*\\d+:)",
        engine: "Python re",
        url: "https://github.com/GStreamer/cerbero/blob/a0ef17740beebdd43cd5171d6acfb7171af85848/tools/show-coverage.py#L34",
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
        index: 15352usize,
        id: "0355071863c8a6d5",
        pattern: "^[\\[\\]{}&*!|>%@`#\\'\"-]|:\\s|:$|\\s#|^\\s|\\s$",
        engine: "Python re",
        url: "https://github.com/CSalcedoDataBI/dax-for-agents/blob/1df40774fb1814232af16338d54612ade4b09c59/skills/dax-reference/scripts/sync_query_docs.py#L609",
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
        index: 11406usize,
        id: "68b9f90174708baf",
        pattern: "^[^{]*\\}|\\{[^}]*$",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/distlib/util.py#L1431",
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
        index: 11249usize,
        id: "81541c24e24e9f3d",
        pattern: "^[\\d\\W]|[^\\w]",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/constants.py#L130",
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
        index: 8571usize,
        id: "9c48e2fa15dff9af",
        pattern: "^\n\\#([0-9a-f]{6})$|\ncolor\\(([0-9]{1,3})\\)$|\nrgb\\(([\\d\\s,]+)\\)$\n",
        engine: "Python re",
        url: "https://github.com/Textualize/rich/blob/9d8f9a372cc5916fd4781fec207ced7ddac2f08f/rich/color.py#L292",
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
        index: 8usize,
        id: "b0e8734e95fb6a5b",
        pattern: "\n                (?P<WHITESPACES>[ \\t]+)                    | # spaces and horizontal tabs\n                (?P<NUMBER>[0-9]+\\b)                       | # decimal integer\n                (?P<NAME>n\\b)                              | # only n is allowed\n                (?P<PARENTHESIS>[()])                      |\n                (?P<OPERATOR>[-*/%+?:]|[><!]=?|==|&&|\\|\\|) | # !, *, /, %, +, -, <, >,\n                                                             # <=, >=, ==, !=, &&, ||,\n                                                             # ? :\n                                                             # unary and bitwise ops\n                                                             # not allowed\n                (?P<INVALID>\\w+|.)                           # invalid token\n            ",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/gettext.py#L75",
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
        index: 10usize,
        id: "8d254083a00c4e11",
        pattern: "\n                ^\n                    (?:Manufacturer:\\s+(?P<system_vendor>.+))|\n                    (?:Type:\\s+(?P<product_name>.+))|\n                    (?:Sequence\\ Code:\\s+0+(?P<product_serial>.+))\n                $\n            ",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/facts/hardware/linux.py#L425",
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
        index: 32usize,
        id: "53986ebfd71f8fe9",
        pattern: "\n        \\[\\s*\\]\n    |   \\(\\s*\\)\n    |   \\+\\+ | --\n    |   ->\\*? | \\,\n    |   (<<|>>)=? | && | \\|\\|\n    |   <=>\n    |   [!<>=/*%+|&^~-]=?\n    |   (\\b(and|and_eq|bitand|bitor|compl|not|not_eq|or|or_eq|xor|xor_eq)\\b)\n    ",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/domains/cpp/_ids.py#L269",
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
        index: 18usize,
        id: "15fe55a2bccf6483",
        pattern: "\n            \"[^\"]*(?:\"|$)  # double-quoted string that ends with double quote or EOF\n            |\n            '[^']*(?:'|$)  # single-quoted string that ends with double quote or EOF\n        ",
        engine: "Python re",
        url: "https://github.com/mitmproxy/mitmproxy/blob/2ac5b089d953585c66026a53f678270e094e48e5/mitmproxy/command_lexer.py#L10",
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
        index: 15271usize,
        id: "0da81f193c216db5",
        pattern: "XXX|__|_$|^MBEDTLS_.*CONFIG_FILE$|MBEDTLS_TEST_LIBTESTDRIVER*|PSA_CRYPTO_DRIVER_TEST",
        engine: "Python re",
        url: "https://github.com/ruuvi/ruuvi.gateway_esp.c/blob/3530e6e650a07c6bec5a7a6a9974fcd279f5cd96/components/mbedtls/mbedtls/tests/scripts/check_names.py#L895",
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
];
mod measurements {
    use super::*;
    fn setup_native_6e4bc1c66c317a3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6E4BC1C66C317A3E,
        GROUP_NAME,
        "count_python_certificates_cert_client_cer_6e4bc1c66c317a3e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6e4bc1c66c317a3e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6e4bc1c66c317a3e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6e4bc1c66c317a3e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6e4bc1c66c317a3e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6e4bc1c66c317a3e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6e4bc1c66c317a3e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6e4bc1c66c317a3e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6e4bc1c66c317a3e)]
    #[bench::space_run(args = (8usize), setup = setup_native_6e4bc1c66c317a3e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6e4bc1c66c317a3e)]
    #[bench::alternating(args = (10usize), setup = setup_native_6e4bc1c66c317a3e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6e4bc1c66c317a3e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6e4bc1c66c317a3e)]
    fn native_6e4bc1c66c317a3e(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6e4bc1c66c317a3e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6e4bc1c66c317a3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6E4BC1C66C317A3E,
        GROUP_NAME,
        "count_rust_certificates_cert_client_cer_6e4bc1c66c317a3e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6e4bc1c66c317a3e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6e4bc1c66c317a3e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6e4bc1c66c317a3e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6e4bc1c66c317a3e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6e4bc1c66c317a3e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6e4bc1c66c317a3e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6e4bc1c66c317a3e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6e4bc1c66c317a3e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6e4bc1c66c317a3e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6e4bc1c66c317a3e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6e4bc1c66c317a3e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6e4bc1c66c317a3e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6e4bc1c66c317a3e)]
    fn rust_6e4bc1c66c317a3e(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6e4bc1c66c317a3e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6e4bc1c66c317a3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6E4BC1C66C317A3E,
        GROUP_NAME,
        "count_rust_certificates_cert_client_cer_6e4bc1c66c317a3e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6e4bc1c66c317a3e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6e4bc1c66c317a3e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6e4bc1c66c317a3e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6e4bc1c66c317a3e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6e4bc1c66c317a3e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6e4bc1c66c317a3e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6e4bc1c66c317a3e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6e4bc1c66c317a3e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6e4bc1c66c317a3e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6e4bc1c66c317a3e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6e4bc1c66c317a3e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6e4bc1c66c317a3e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6e4bc1c66c317a3e)]
    fn reference_6e4bc1c66c317a3e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6e4bc1c66c317a3e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_08713d607616b8e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_08713D607616B8E5,
        GROUP_NAME,
        "count_python_blk_p_bid_d_08713d607616b8e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_08713d607616b8e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_08713d607616b8e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_08713d607616b8e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_08713d607616b8e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_08713d607616b8e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_08713d607616b8e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_08713d607616b8e5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_08713d607616b8e5)]
    #[bench::space_run(args = (8usize), setup = setup_native_08713d607616b8e5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_08713d607616b8e5)]
    #[bench::alternating(args = (10usize), setup = setup_native_08713d607616b8e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_08713d607616b8e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_08713d607616b8e5)]
    fn native_08713d607616b8e5(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_08713d607616b8e5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_08713d607616b8e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_08713D607616B8E5,
        GROUP_NAME,
        "count_rust_blk_p_bid_d_08713d607616b8e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_08713d607616b8e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_08713d607616b8e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_08713d607616b8e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_08713d607616b8e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_08713d607616b8e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_08713d607616b8e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_08713d607616b8e5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_08713d607616b8e5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_08713d607616b8e5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_08713d607616b8e5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_08713d607616b8e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_08713d607616b8e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_08713d607616b8e5)]
    fn rust_08713d607616b8e5(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_08713d607616b8e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08713d607616b8e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08713D607616B8E5,
        GROUP_NAME,
        "count_rust_blk_p_bid_d_08713d607616b8e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08713d607616b8e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08713d607616b8e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08713d607616b8e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08713d607616b8e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08713d607616b8e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08713d607616b8e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08713d607616b8e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08713d607616b8e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08713d607616b8e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08713d607616b8e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08713d607616b8e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08713d607616b8e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08713d607616b8e5)]
    fn reference_08713d607616b8e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08713d607616b8e5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9f27350e2fc4d6ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9F27350E2FC4D6AD,
        GROUP_NAME,
        "count_python_this_extends_anon_identifier_9f27350e2fc4d6ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9f27350e2fc4d6ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9f27350e2fc4d6ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9f27350e2fc4d6ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9f27350e2fc4d6ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9f27350e2fc4d6ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9f27350e2fc4d6ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9f27350e2fc4d6ad)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9f27350e2fc4d6ad)]
    #[bench::space_run(args = (8usize), setup = setup_native_9f27350e2fc4d6ad)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9f27350e2fc4d6ad)]
    #[bench::alternating(args = (10usize), setup = setup_native_9f27350e2fc4d6ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9f27350e2fc4d6ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9f27350e2fc4d6ad)]
    fn native_9f27350e2fc4d6ad(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9f27350e2fc4d6ad"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9f27350e2fc4d6ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9F27350E2FC4D6AD,
        GROUP_NAME,
        "count_rust_this_extends_anon_identifier_9f27350e2fc4d6ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9f27350e2fc4d6ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9f27350e2fc4d6ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9f27350e2fc4d6ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9f27350e2fc4d6ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9f27350e2fc4d6ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9f27350e2fc4d6ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9f27350e2fc4d6ad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9f27350e2fc4d6ad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9f27350e2fc4d6ad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9f27350e2fc4d6ad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9f27350e2fc4d6ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9f27350e2fc4d6ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9f27350e2fc4d6ad)]
    fn rust_9f27350e2fc4d6ad(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9f27350e2fc4d6ad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9f27350e2fc4d6ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9F27350E2FC4D6AD,
        GROUP_NAME,
        "count_rust_this_extends_anon_identifier_9f27350e2fc4d6ad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9f27350e2fc4d6ad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9f27350e2fc4d6ad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9f27350e2fc4d6ad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9f27350e2fc4d6ad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9f27350e2fc4d6ad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9f27350e2fc4d6ad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9f27350e2fc4d6ad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9f27350e2fc4d6ad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9f27350e2fc4d6ad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9f27350e2fc4d6ad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9f27350e2fc4d6ad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9f27350e2fc4d6ad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9f27350e2fc4d6ad)]
    fn reference_9f27350e2fc4d6ad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9f27350e2fc4d6ad"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1e74ea43269aa8d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1E74EA43269AA8D2,
        GROUP_NAME,
        "count_python_start_of_the_string_1e74ea43269aa8d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1e74ea43269aa8d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1e74ea43269aa8d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1e74ea43269aa8d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1e74ea43269aa8d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1e74ea43269aa8d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1e74ea43269aa8d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1e74ea43269aa8d2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1e74ea43269aa8d2)]
    #[bench::space_run(args = (8usize), setup = setup_native_1e74ea43269aa8d2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1e74ea43269aa8d2)]
    #[bench::alternating(args = (10usize), setup = setup_native_1e74ea43269aa8d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1e74ea43269aa8d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1e74ea43269aa8d2)]
    fn native_1e74ea43269aa8d2(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1e74ea43269aa8d2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1e74ea43269aa8d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1E74EA43269AA8D2,
        GROUP_NAME,
        "count_rust_start_of_the_string_1e74ea43269aa8d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1e74ea43269aa8d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1e74ea43269aa8d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1e74ea43269aa8d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1e74ea43269aa8d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1e74ea43269aa8d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1e74ea43269aa8d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1e74ea43269aa8d2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1e74ea43269aa8d2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1e74ea43269aa8d2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1e74ea43269aa8d2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1e74ea43269aa8d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1e74ea43269aa8d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1e74ea43269aa8d2)]
    fn rust_1e74ea43269aa8d2(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1e74ea43269aa8d2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1e74ea43269aa8d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1E74EA43269AA8D2,
        GROUP_NAME,
        "count_rust_start_of_the_string_1e74ea43269aa8d2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1e74ea43269aa8d2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1e74ea43269aa8d2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1e74ea43269aa8d2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1e74ea43269aa8d2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1e74ea43269aa8d2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1e74ea43269aa8d2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1e74ea43269aa8d2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1e74ea43269aa8d2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1e74ea43269aa8d2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1e74ea43269aa8d2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1e74ea43269aa8d2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1e74ea43269aa8d2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1e74ea43269aa8d2)]
    fn reference_1e74ea43269aa8d2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1e74ea43269aa8d2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_344394ad06043609(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_344394AD06043609, GROUP_NAME, "count_python_d_344394ad06043609")]
    #[bench::empty(args = (0usize), setup = setup_native_344394ad06043609)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_344394ad06043609)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_344394ad06043609)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_344394ad06043609)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_344394ad06043609)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_344394ad06043609)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_344394ad06043609)]
    #[bench::zero_run(args = (7usize), setup = setup_native_344394ad06043609)]
    #[bench::space_run(args = (8usize), setup = setup_native_344394ad06043609)]
    #[bench::newline_run(args = (9usize), setup = setup_native_344394ad06043609)]
    #[bench::alternating(args = (10usize), setup = setup_native_344394ad06043609)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_344394ad06043609)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_344394ad06043609)]
    fn native_344394ad06043609(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_344394ad06043609"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_344394ad06043609(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_344394AD06043609, GROUP_NAME, "count_rust_d_344394ad06043609")]
    #[bench::empty(args = (0usize), setup = setup_rust_344394ad06043609)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_344394ad06043609)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_344394ad06043609)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_344394ad06043609)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_344394ad06043609)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_344394ad06043609)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_344394ad06043609)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_344394ad06043609)]
    #[bench::space_run(args = (8usize), setup = setup_rust_344394ad06043609)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_344394ad06043609)]
    #[bench::alternating(args = (10usize), setup = setup_rust_344394ad06043609)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_344394ad06043609)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_344394ad06043609)]
    fn rust_344394ad06043609(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_344394ad06043609"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_344394ad06043609(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_344394AD06043609,
        GROUP_NAME,
        "count_rust_d_344394ad06043609"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_344394ad06043609)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_344394ad06043609)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_344394ad06043609)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_344394ad06043609)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_344394ad06043609)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_344394ad06043609)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_344394ad06043609)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_344394ad06043609)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_344394ad06043609)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_344394ad06043609)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_344394ad06043609)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_344394ad06043609)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_344394ad06043609)]
    fn reference_344394ad06043609(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_344394ad06043609"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b074b3fe71423d49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B074B3FE71423D49,
        GROUP_NAME,
        "count_python_for_s_all_every_b074b3fe71423d49"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b074b3fe71423d49)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b074b3fe71423d49)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b074b3fe71423d49)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b074b3fe71423d49)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b074b3fe71423d49)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b074b3fe71423d49)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b074b3fe71423d49)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b074b3fe71423d49)]
    #[bench::space_run(args = (8usize), setup = setup_native_b074b3fe71423d49)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b074b3fe71423d49)]
    #[bench::alternating(args = (10usize), setup = setup_native_b074b3fe71423d49)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b074b3fe71423d49)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b074b3fe71423d49)]
    fn native_b074b3fe71423d49(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b074b3fe71423d49"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b074b3fe71423d49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B074B3FE71423D49,
        GROUP_NAME,
        "count_rust_for_s_all_every_b074b3fe71423d49"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b074b3fe71423d49)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b074b3fe71423d49)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b074b3fe71423d49)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b074b3fe71423d49)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b074b3fe71423d49)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b074b3fe71423d49)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b074b3fe71423d49)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b074b3fe71423d49)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b074b3fe71423d49)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b074b3fe71423d49)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b074b3fe71423d49)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b074b3fe71423d49)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b074b3fe71423d49)]
    fn rust_b074b3fe71423d49(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b074b3fe71423d49"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b074b3fe71423d49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B074B3FE71423D49,
        GROUP_NAME,
        "count_rust_for_s_all_every_b074b3fe71423d49"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b074b3fe71423d49)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b074b3fe71423d49)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b074b3fe71423d49)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b074b3fe71423d49)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b074b3fe71423d49)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b074b3fe71423d49)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b074b3fe71423d49)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b074b3fe71423d49)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b074b3fe71423d49)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b074b3fe71423d49)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b074b3fe71423d49)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b074b3fe71423d49)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b074b3fe71423d49)]
    fn reference_b074b3fe71423d49(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b074b3fe71423d49"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e1706fc56086972b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E1706FC56086972B,
        GROUP_NAME,
        "count_python_a_bhref_p_path_e1706fc56086972b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e1706fc56086972b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e1706fc56086972b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e1706fc56086972b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e1706fc56086972b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e1706fc56086972b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e1706fc56086972b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e1706fc56086972b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e1706fc56086972b)]
    #[bench::space_run(args = (8usize), setup = setup_native_e1706fc56086972b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e1706fc56086972b)]
    #[bench::alternating(args = (10usize), setup = setup_native_e1706fc56086972b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e1706fc56086972b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e1706fc56086972b)]
    fn native_e1706fc56086972b(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e1706fc56086972b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e1706fc56086972b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E1706FC56086972B,
        GROUP_NAME,
        "count_rust_a_bhref_p_path_e1706fc56086972b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e1706fc56086972b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e1706fc56086972b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e1706fc56086972b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e1706fc56086972b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e1706fc56086972b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e1706fc56086972b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e1706fc56086972b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e1706fc56086972b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e1706fc56086972b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e1706fc56086972b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e1706fc56086972b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e1706fc56086972b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e1706fc56086972b)]
    fn rust_e1706fc56086972b(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e1706fc56086972b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e1706fc56086972b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E1706FC56086972B,
        GROUP_NAME,
        "count_rust_a_bhref_p_path_e1706fc56086972b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e1706fc56086972b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e1706fc56086972b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e1706fc56086972b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e1706fc56086972b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e1706fc56086972b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e1706fc56086972b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e1706fc56086972b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e1706fc56086972b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e1706fc56086972b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e1706fc56086972b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e1706fc56086972b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e1706fc56086972b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e1706fc56086972b)]
    fn reference_e1706fc56086972b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e1706fc56086972b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d048930d3b1e027e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D048930D3B1E027E,
        GROUP_NAME,
        "count_python_isysroot_s_s_s_d048930d3b1e027e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d048930d3b1e027e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d048930d3b1e027e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d048930d3b1e027e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d048930d3b1e027e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d048930d3b1e027e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d048930d3b1e027e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d048930d3b1e027e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d048930d3b1e027e)]
    #[bench::space_run(args = (8usize), setup = setup_native_d048930d3b1e027e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d048930d3b1e027e)]
    #[bench::alternating(args = (10usize), setup = setup_native_d048930d3b1e027e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d048930d3b1e027e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d048930d3b1e027e)]
    fn native_d048930d3b1e027e(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d048930d3b1e027e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d048930d3b1e027e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D048930D3B1E027E,
        GROUP_NAME,
        "count_rust_isysroot_s_s_s_d048930d3b1e027e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d048930d3b1e027e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d048930d3b1e027e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d048930d3b1e027e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d048930d3b1e027e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d048930d3b1e027e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d048930d3b1e027e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d048930d3b1e027e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d048930d3b1e027e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d048930d3b1e027e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d048930d3b1e027e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d048930d3b1e027e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d048930d3b1e027e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d048930d3b1e027e)]
    fn rust_d048930d3b1e027e(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d048930d3b1e027e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d048930d3b1e027e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D048930D3B1E027E,
        GROUP_NAME,
        "count_rust_isysroot_s_s_s_d048930d3b1e027e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d048930d3b1e027e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d048930d3b1e027e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d048930d3b1e027e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d048930d3b1e027e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d048930d3b1e027e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d048930d3b1e027e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d048930d3b1e027e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d048930d3b1e027e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d048930d3b1e027e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d048930d3b1e027e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d048930d3b1e027e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d048930d3b1e027e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d048930d3b1e027e)]
    fn reference_d048930d3b1e027e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d048930d3b1e027e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2632b6cbd30d12db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2632B6CBD30D12DB,
        GROUP_NAME,
        "count_python_s_return_break_continue_2632b6cbd30d12db"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2632b6cbd30d12db)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2632b6cbd30d12db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2632b6cbd30d12db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2632b6cbd30d12db)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2632b6cbd30d12db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2632b6cbd30d12db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2632b6cbd30d12db)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2632b6cbd30d12db)]
    #[bench::space_run(args = (8usize), setup = setup_native_2632b6cbd30d12db)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2632b6cbd30d12db)]
    #[bench::alternating(args = (10usize), setup = setup_native_2632b6cbd30d12db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2632b6cbd30d12db)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2632b6cbd30d12db)]
    fn native_2632b6cbd30d12db(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2632b6cbd30d12db"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2632b6cbd30d12db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2632B6CBD30D12DB,
        GROUP_NAME,
        "count_rust_s_return_break_continue_2632b6cbd30d12db"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2632b6cbd30d12db)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2632b6cbd30d12db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2632b6cbd30d12db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2632b6cbd30d12db)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2632b6cbd30d12db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2632b6cbd30d12db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2632b6cbd30d12db)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2632b6cbd30d12db)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2632b6cbd30d12db)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2632b6cbd30d12db)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2632b6cbd30d12db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2632b6cbd30d12db)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2632b6cbd30d12db)]
    fn rust_2632b6cbd30d12db(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2632b6cbd30d12db"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2632b6cbd30d12db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2632B6CBD30D12DB,
        GROUP_NAME,
        "count_rust_s_return_break_continue_2632b6cbd30d12db"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2632b6cbd30d12db)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2632b6cbd30d12db)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2632b6cbd30d12db)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2632b6cbd30d12db)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2632b6cbd30d12db)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2632b6cbd30d12db)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2632b6cbd30d12db)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2632b6cbd30d12db)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2632b6cbd30d12db)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2632b6cbd30d12db)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2632b6cbd30d12db)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2632b6cbd30d12db)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2632b6cbd30d12db)]
    fn reference_2632b6cbd30d12db(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2632b6cbd30d12db"
        );
        std::hint::black_box(result)
    }
    fn setup_native_993ee034e158239c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_993EE034E158239C,
        GROUP_NAME,
        "count_python_p_height_d_p_993ee034e158239c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_993ee034e158239c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_993ee034e158239c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_993ee034e158239c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_993ee034e158239c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_993ee034e158239c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_993ee034e158239c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_993ee034e158239c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_993ee034e158239c)]
    #[bench::space_run(args = (8usize), setup = setup_native_993ee034e158239c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_993ee034e158239c)]
    #[bench::alternating(args = (10usize), setup = setup_native_993ee034e158239c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_993ee034e158239c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_993ee034e158239c)]
    fn native_993ee034e158239c(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_993ee034e158239c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_993ee034e158239c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_993EE034E158239C,
        GROUP_NAME,
        "count_rust_p_height_d_p_993ee034e158239c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_993ee034e158239c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_993ee034e158239c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_993ee034e158239c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_993ee034e158239c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_993ee034e158239c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_993ee034e158239c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_993ee034e158239c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_993ee034e158239c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_993ee034e158239c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_993ee034e158239c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_993ee034e158239c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_993ee034e158239c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_993ee034e158239c)]
    fn rust_993ee034e158239c(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_993ee034e158239c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_993ee034e158239c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_993EE034E158239C,
        GROUP_NAME,
        "count_rust_p_height_d_p_993ee034e158239c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_993ee034e158239c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_993ee034e158239c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_993ee034e158239c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_993ee034e158239c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_993ee034e158239c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_993ee034e158239c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_993ee034e158239c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_993ee034e158239c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_993ee034e158239c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_993ee034e158239c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_993ee034e158239c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_993ee034e158239c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_993ee034e158239c)]
    fn reference_993ee034e158239c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_993ee034e158239c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_43b85cb1207b7741(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_43B85CB1207B7741,
        GROUP_NAME,
        "count_python_a_z_true_false_43b85cb1207b7741"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_43b85cb1207b7741)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_43b85cb1207b7741)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_43b85cb1207b7741)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_43b85cb1207b7741)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_43b85cb1207b7741)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_43b85cb1207b7741)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_43b85cb1207b7741)]
    #[bench::zero_run(args = (7usize), setup = setup_native_43b85cb1207b7741)]
    #[bench::space_run(args = (8usize), setup = setup_native_43b85cb1207b7741)]
    #[bench::newline_run(args = (9usize), setup = setup_native_43b85cb1207b7741)]
    #[bench::alternating(args = (10usize), setup = setup_native_43b85cb1207b7741)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_43b85cb1207b7741)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_43b85cb1207b7741)]
    fn native_43b85cb1207b7741(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_43b85cb1207b7741"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_43b85cb1207b7741(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_43B85CB1207B7741,
        GROUP_NAME,
        "count_rust_a_z_true_false_43b85cb1207b7741"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_43b85cb1207b7741)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_43b85cb1207b7741)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_43b85cb1207b7741)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_43b85cb1207b7741)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_43b85cb1207b7741)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_43b85cb1207b7741)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_43b85cb1207b7741)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_43b85cb1207b7741)]
    #[bench::space_run(args = (8usize), setup = setup_rust_43b85cb1207b7741)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_43b85cb1207b7741)]
    #[bench::alternating(args = (10usize), setup = setup_rust_43b85cb1207b7741)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_43b85cb1207b7741)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_43b85cb1207b7741)]
    fn rust_43b85cb1207b7741(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_43b85cb1207b7741"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_43b85cb1207b7741(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_43B85CB1207B7741,
        GROUP_NAME,
        "count_rust_a_z_true_false_43b85cb1207b7741"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_43b85cb1207b7741)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_43b85cb1207b7741)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_43b85cb1207b7741)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_43b85cb1207b7741)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_43b85cb1207b7741)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_43b85cb1207b7741)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_43b85cb1207b7741)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_43b85cb1207b7741)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_43b85cb1207b7741)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_43b85cb1207b7741)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_43b85cb1207b7741)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_43b85cb1207b7741)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_43b85cb1207b7741)]
    fn reference_43b85cb1207b7741(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_43b85cb1207b7741"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d8fc1416fbf1ab0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D8FC1416FBF1AB0B,
        GROUP_NAME,
        "count_python_s_d_d8fc1416fbf1ab0b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d8fc1416fbf1ab0b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d8fc1416fbf1ab0b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d8fc1416fbf1ab0b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d8fc1416fbf1ab0b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d8fc1416fbf1ab0b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d8fc1416fbf1ab0b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d8fc1416fbf1ab0b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d8fc1416fbf1ab0b)]
    #[bench::space_run(args = (8usize), setup = setup_native_d8fc1416fbf1ab0b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d8fc1416fbf1ab0b)]
    #[bench::alternating(args = (10usize), setup = setup_native_d8fc1416fbf1ab0b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d8fc1416fbf1ab0b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d8fc1416fbf1ab0b)]
    fn native_d8fc1416fbf1ab0b(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d8fc1416fbf1ab0b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d8fc1416fbf1ab0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D8FC1416FBF1AB0B, GROUP_NAME, "count_rust_s_d_d8fc1416fbf1ab0b")]
    #[bench::empty(args = (0usize), setup = setup_rust_d8fc1416fbf1ab0b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d8fc1416fbf1ab0b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d8fc1416fbf1ab0b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d8fc1416fbf1ab0b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d8fc1416fbf1ab0b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d8fc1416fbf1ab0b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d8fc1416fbf1ab0b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d8fc1416fbf1ab0b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d8fc1416fbf1ab0b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d8fc1416fbf1ab0b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d8fc1416fbf1ab0b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d8fc1416fbf1ab0b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d8fc1416fbf1ab0b)]
    fn rust_d8fc1416fbf1ab0b(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d8fc1416fbf1ab0b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d8fc1416fbf1ab0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D8FC1416FBF1AB0B,
        GROUP_NAME,
        "count_rust_s_d_d8fc1416fbf1ab0b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d8fc1416fbf1ab0b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d8fc1416fbf1ab0b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d8fc1416fbf1ab0b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d8fc1416fbf1ab0b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d8fc1416fbf1ab0b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d8fc1416fbf1ab0b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d8fc1416fbf1ab0b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d8fc1416fbf1ab0b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d8fc1416fbf1ab0b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d8fc1416fbf1ab0b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d8fc1416fbf1ab0b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d8fc1416fbf1ab0b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d8fc1416fbf1ab0b)]
    fn reference_d8fc1416fbf1ab0b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d8fc1416fbf1ab0b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bc44555a528502b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BC44555A528502B0,
        GROUP_NAME,
        "count_python_s_n_a_b_bc44555a528502b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bc44555a528502b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bc44555a528502b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bc44555a528502b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bc44555a528502b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bc44555a528502b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bc44555a528502b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bc44555a528502b0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bc44555a528502b0)]
    #[bench::space_run(args = (8usize), setup = setup_native_bc44555a528502b0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bc44555a528502b0)]
    #[bench::alternating(args = (10usize), setup = setup_native_bc44555a528502b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bc44555a528502b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bc44555a528502b0)]
    fn native_bc44555a528502b0(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bc44555a528502b0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bc44555a528502b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BC44555A528502B0,
        GROUP_NAME,
        "count_rust_s_n_a_b_bc44555a528502b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bc44555a528502b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bc44555a528502b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bc44555a528502b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bc44555a528502b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bc44555a528502b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bc44555a528502b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bc44555a528502b0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bc44555a528502b0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bc44555a528502b0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bc44555a528502b0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bc44555a528502b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bc44555a528502b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bc44555a528502b0)]
    fn rust_bc44555a528502b0(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bc44555a528502b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bc44555a528502b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BC44555A528502B0,
        GROUP_NAME,
        "count_rust_s_n_a_b_bc44555a528502b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bc44555a528502b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bc44555a528502b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bc44555a528502b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bc44555a528502b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bc44555a528502b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bc44555a528502b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bc44555a528502b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bc44555a528502b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bc44555a528502b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bc44555a528502b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bc44555a528502b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bc44555a528502b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bc44555a528502b0)]
    fn reference_bc44555a528502b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bc44555a528502b0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d908c878c3ca45eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D908C878C3CA45EB,
        GROUP_NAME,
        "count_python_pattern_d908c878c3ca45eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d908c878c3ca45eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d908c878c3ca45eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d908c878c3ca45eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d908c878c3ca45eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d908c878c3ca45eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d908c878c3ca45eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d908c878c3ca45eb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d908c878c3ca45eb)]
    #[bench::space_run(args = (8usize), setup = setup_native_d908c878c3ca45eb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d908c878c3ca45eb)]
    #[bench::alternating(args = (10usize), setup = setup_native_d908c878c3ca45eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d908c878c3ca45eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d908c878c3ca45eb)]
    fn native_d908c878c3ca45eb(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d908c878c3ca45eb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d908c878c3ca45eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D908C878C3CA45EB,
        GROUP_NAME,
        "count_rust_pattern_d908c878c3ca45eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d908c878c3ca45eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d908c878c3ca45eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d908c878c3ca45eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d908c878c3ca45eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d908c878c3ca45eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d908c878c3ca45eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d908c878c3ca45eb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d908c878c3ca45eb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d908c878c3ca45eb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d908c878c3ca45eb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d908c878c3ca45eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d908c878c3ca45eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d908c878c3ca45eb)]
    fn rust_d908c878c3ca45eb(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d908c878c3ca45eb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d908c878c3ca45eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D908C878C3CA45EB,
        GROUP_NAME,
        "count_rust_pattern_d908c878c3ca45eb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d908c878c3ca45eb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d908c878c3ca45eb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d908c878c3ca45eb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d908c878c3ca45eb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d908c878c3ca45eb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d908c878c3ca45eb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d908c878c3ca45eb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d908c878c3ca45eb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d908c878c3ca45eb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d908c878c3ca45eb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d908c878c3ca45eb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d908c878c3ca45eb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d908c878c3ca45eb)]
    fn reference_d908c878c3ca45eb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d908c878c3ca45eb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_372439153264316d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_372439153264316D,
        GROUP_NAME,
        "count_python_s_d_372439153264316d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_372439153264316d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_372439153264316d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_372439153264316d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_372439153264316d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_372439153264316d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_372439153264316d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_372439153264316d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_372439153264316d)]
    #[bench::space_run(args = (8usize), setup = setup_native_372439153264316d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_372439153264316d)]
    #[bench::alternating(args = (10usize), setup = setup_native_372439153264316d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_372439153264316d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_372439153264316d)]
    fn native_372439153264316d(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_372439153264316d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_372439153264316d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_372439153264316D, GROUP_NAME, "count_rust_s_d_372439153264316d")]
    #[bench::empty(args = (0usize), setup = setup_rust_372439153264316d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_372439153264316d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_372439153264316d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_372439153264316d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_372439153264316d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_372439153264316d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_372439153264316d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_372439153264316d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_372439153264316d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_372439153264316d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_372439153264316d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_372439153264316d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_372439153264316d)]
    fn rust_372439153264316d(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_372439153264316d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_372439153264316d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_372439153264316D,
        GROUP_NAME,
        "count_rust_s_d_372439153264316d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_372439153264316d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_372439153264316d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_372439153264316d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_372439153264316d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_372439153264316d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_372439153264316d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_372439153264316d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_372439153264316d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_372439153264316d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_372439153264316d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_372439153264316d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_372439153264316d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_372439153264316d)]
    fn reference_372439153264316d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_372439153264316d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0355071863c8a6d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0355071863C8A6D5,
        GROUP_NAME,
        "count_python_s_s_s_s_0355071863c8a6d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0355071863c8a6d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0355071863c8a6d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0355071863c8a6d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0355071863c8a6d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0355071863c8a6d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0355071863c8a6d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0355071863c8a6d5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0355071863c8a6d5)]
    #[bench::space_run(args = (8usize), setup = setup_native_0355071863c8a6d5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0355071863c8a6d5)]
    #[bench::alternating(args = (10usize), setup = setup_native_0355071863c8a6d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0355071863c8a6d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0355071863c8a6d5)]
    fn native_0355071863c8a6d5(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0355071863c8a6d5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0355071863c8a6d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0355071863C8A6D5,
        GROUP_NAME,
        "count_rust_s_s_s_s_0355071863c8a6d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0355071863c8a6d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0355071863c8a6d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0355071863c8a6d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0355071863c8a6d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0355071863c8a6d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0355071863c8a6d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0355071863c8a6d5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0355071863c8a6d5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0355071863c8a6d5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0355071863c8a6d5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0355071863c8a6d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0355071863c8a6d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0355071863c8a6d5)]
    fn rust_0355071863c8a6d5(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0355071863c8a6d5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0355071863c8a6d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0355071863C8A6D5,
        GROUP_NAME,
        "count_rust_s_s_s_s_0355071863c8a6d5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0355071863c8a6d5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0355071863c8a6d5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0355071863c8a6d5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0355071863c8a6d5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0355071863c8a6d5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0355071863c8a6d5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0355071863c8a6d5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0355071863c8a6d5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0355071863c8a6d5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0355071863c8a6d5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0355071863c8a6d5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0355071863c8a6d5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0355071863c8a6d5)]
    fn reference_0355071863c8a6d5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0355071863c8a6d5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_68b9f90174708baf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_68B9F90174708BAF,
        GROUP_NAME,
        "count_python_pattern_68b9f90174708baf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_68b9f90174708baf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_68b9f90174708baf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_68b9f90174708baf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_68b9f90174708baf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_68b9f90174708baf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_68b9f90174708baf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_68b9f90174708baf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_68b9f90174708baf)]
    #[bench::space_run(args = (8usize), setup = setup_native_68b9f90174708baf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_68b9f90174708baf)]
    #[bench::alternating(args = (10usize), setup = setup_native_68b9f90174708baf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_68b9f90174708baf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_68b9f90174708baf)]
    fn native_68b9f90174708baf(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_68b9f90174708baf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_68b9f90174708baf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_68B9F90174708BAF,
        GROUP_NAME,
        "count_rust_pattern_68b9f90174708baf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_68b9f90174708baf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_68b9f90174708baf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_68b9f90174708baf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_68b9f90174708baf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_68b9f90174708baf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_68b9f90174708baf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_68b9f90174708baf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_68b9f90174708baf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_68b9f90174708baf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_68b9f90174708baf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_68b9f90174708baf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_68b9f90174708baf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_68b9f90174708baf)]
    fn rust_68b9f90174708baf(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_68b9f90174708baf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_68b9f90174708baf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_68B9F90174708BAF,
        GROUP_NAME,
        "count_rust_pattern_68b9f90174708baf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_68b9f90174708baf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_68b9f90174708baf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_68b9f90174708baf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_68b9f90174708baf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_68b9f90174708baf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_68b9f90174708baf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_68b9f90174708baf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_68b9f90174708baf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_68b9f90174708baf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_68b9f90174708baf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_68b9f90174708baf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_68b9f90174708baf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_68b9f90174708baf)]
    fn reference_68b9f90174708baf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_68b9f90174708baf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_81541c24e24e9f3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_81541C24E24E9F3D,
        GROUP_NAME,
        "count_python_d_w_w_81541c24e24e9f3d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_81541c24e24e9f3d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_81541c24e24e9f3d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_81541c24e24e9f3d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_81541c24e24e9f3d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_81541c24e24e9f3d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_81541c24e24e9f3d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_81541c24e24e9f3d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_81541c24e24e9f3d)]
    #[bench::space_run(args = (8usize), setup = setup_native_81541c24e24e9f3d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_81541c24e24e9f3d)]
    #[bench::alternating(args = (10usize), setup = setup_native_81541c24e24e9f3d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_81541c24e24e9f3d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_81541c24e24e9f3d)]
    fn native_81541c24e24e9f3d(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_81541c24e24e9f3d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_81541c24e24e9f3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_81541C24E24E9F3D, GROUP_NAME, "count_rust_d_w_w_81541c24e24e9f3d")]
    #[bench::empty(args = (0usize), setup = setup_rust_81541c24e24e9f3d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_81541c24e24e9f3d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_81541c24e24e9f3d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_81541c24e24e9f3d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_81541c24e24e9f3d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_81541c24e24e9f3d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_81541c24e24e9f3d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_81541c24e24e9f3d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_81541c24e24e9f3d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_81541c24e24e9f3d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_81541c24e24e9f3d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_81541c24e24e9f3d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_81541c24e24e9f3d)]
    fn rust_81541c24e24e9f3d(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_81541c24e24e9f3d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_81541c24e24e9f3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_81541C24E24E9F3D,
        GROUP_NAME,
        "count_rust_d_w_w_81541c24e24e9f3d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_81541c24e24e9f3d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_81541c24e24e9f3d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_81541c24e24e9f3d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_81541c24e24e9f3d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_81541c24e24e9f3d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_81541c24e24e9f3d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_81541c24e24e9f3d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_81541c24e24e9f3d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_81541c24e24e9f3d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_81541c24e24e9f3d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_81541c24e24e9f3d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_81541c24e24e9f3d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_81541c24e24e9f3d)]
    fn reference_81541c24e24e9f3d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_81541c24e24e9f3d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9c48e2fa15dff9af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9C48E2FA15DFF9AF,
        GROUP_NAME,
        "count_python_0_9a_f_6_9c48e2fa15dff9af"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9c48e2fa15dff9af)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9c48e2fa15dff9af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9c48e2fa15dff9af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9c48e2fa15dff9af)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9c48e2fa15dff9af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9c48e2fa15dff9af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9c48e2fa15dff9af)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9c48e2fa15dff9af)]
    #[bench::space_run(args = (8usize), setup = setup_native_9c48e2fa15dff9af)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9c48e2fa15dff9af)]
    #[bench::alternating(args = (10usize), setup = setup_native_9c48e2fa15dff9af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9c48e2fa15dff9af)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9c48e2fa15dff9af)]
    fn native_9c48e2fa15dff9af(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9c48e2fa15dff9af"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9c48e2fa15dff9af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9C48E2FA15DFF9AF,
        GROUP_NAME,
        "count_rust_0_9a_f_6_9c48e2fa15dff9af"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9c48e2fa15dff9af)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9c48e2fa15dff9af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9c48e2fa15dff9af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9c48e2fa15dff9af)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9c48e2fa15dff9af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9c48e2fa15dff9af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9c48e2fa15dff9af)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9c48e2fa15dff9af)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9c48e2fa15dff9af)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9c48e2fa15dff9af)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9c48e2fa15dff9af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9c48e2fa15dff9af)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9c48e2fa15dff9af)]
    fn rust_9c48e2fa15dff9af(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9c48e2fa15dff9af"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9c48e2fa15dff9af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9C48E2FA15DFF9AF,
        GROUP_NAME,
        "count_rust_0_9a_f_6_9c48e2fa15dff9af"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9c48e2fa15dff9af)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9c48e2fa15dff9af)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9c48e2fa15dff9af)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9c48e2fa15dff9af)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9c48e2fa15dff9af)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9c48e2fa15dff9af)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9c48e2fa15dff9af)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9c48e2fa15dff9af)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9c48e2fa15dff9af)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9c48e2fa15dff9af)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9c48e2fa15dff9af)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9c48e2fa15dff9af)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9c48e2fa15dff9af)]
    fn reference_9c48e2fa15dff9af(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9c48e2fa15dff9af"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b0e8734e95fb6a5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B0E8734E95FB6A5B,
        GROUP_NAME,
        "count_python_p_whitespaces_t_spaces_b0e8734e95fb6a5b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b0e8734e95fb6a5b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b0e8734e95fb6a5b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b0e8734e95fb6a5b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b0e8734e95fb6a5b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b0e8734e95fb6a5b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b0e8734e95fb6a5b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b0e8734e95fb6a5b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b0e8734e95fb6a5b)]
    #[bench::space_run(args = (8usize), setup = setup_native_b0e8734e95fb6a5b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b0e8734e95fb6a5b)]
    #[bench::alternating(args = (10usize), setup = setup_native_b0e8734e95fb6a5b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b0e8734e95fb6a5b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b0e8734e95fb6a5b)]
    fn native_b0e8734e95fb6a5b(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b0e8734e95fb6a5b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b0e8734e95fb6a5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B0E8734E95FB6A5B,
        GROUP_NAME,
        "count_rust_p_whitespaces_t_spaces_b0e8734e95fb6a5b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b0e8734e95fb6a5b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b0e8734e95fb6a5b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b0e8734e95fb6a5b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b0e8734e95fb6a5b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b0e8734e95fb6a5b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b0e8734e95fb6a5b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b0e8734e95fb6a5b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b0e8734e95fb6a5b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b0e8734e95fb6a5b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b0e8734e95fb6a5b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b0e8734e95fb6a5b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b0e8734e95fb6a5b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b0e8734e95fb6a5b)]
    fn rust_b0e8734e95fb6a5b(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b0e8734e95fb6a5b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b0e8734e95fb6a5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B0E8734E95FB6A5B,
        GROUP_NAME,
        "count_rust_p_whitespaces_t_spaces_b0e8734e95fb6a5b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b0e8734e95fb6a5b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b0e8734e95fb6a5b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b0e8734e95fb6a5b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b0e8734e95fb6a5b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b0e8734e95fb6a5b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b0e8734e95fb6a5b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b0e8734e95fb6a5b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b0e8734e95fb6a5b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b0e8734e95fb6a5b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b0e8734e95fb6a5b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b0e8734e95fb6a5b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b0e8734e95fb6a5b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b0e8734e95fb6a5b)]
    fn reference_b0e8734e95fb6a5b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b0e8734e95fb6a5b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8d254083a00c4e11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8D254083A00C4E11,
        GROUP_NAME,
        "count_python_manufacturer_s_p_system_8d254083a00c4e11"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8d254083a00c4e11)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8d254083a00c4e11)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8d254083a00c4e11)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8d254083a00c4e11)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8d254083a00c4e11)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8d254083a00c4e11)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8d254083a00c4e11)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8d254083a00c4e11)]
    #[bench::space_run(args = (8usize), setup = setup_native_8d254083a00c4e11)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8d254083a00c4e11)]
    #[bench::alternating(args = (10usize), setup = setup_native_8d254083a00c4e11)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8d254083a00c4e11)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8d254083a00c4e11)]
    fn native_8d254083a00c4e11(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8d254083a00c4e11"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8d254083a00c4e11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8D254083A00C4E11,
        GROUP_NAME,
        "count_rust_manufacturer_s_p_system_8d254083a00c4e11"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8d254083a00c4e11)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8d254083a00c4e11)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8d254083a00c4e11)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8d254083a00c4e11)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8d254083a00c4e11)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8d254083a00c4e11)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8d254083a00c4e11)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8d254083a00c4e11)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8d254083a00c4e11)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8d254083a00c4e11)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8d254083a00c4e11)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8d254083a00c4e11)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8d254083a00c4e11)]
    fn rust_8d254083a00c4e11(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8d254083a00c4e11"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8d254083a00c4e11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8D254083A00C4E11,
        GROUP_NAME,
        "count_rust_manufacturer_s_p_system_8d254083a00c4e11"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8d254083a00c4e11)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8d254083a00c4e11)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8d254083a00c4e11)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8d254083a00c4e11)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8d254083a00c4e11)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8d254083a00c4e11)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8d254083a00c4e11)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8d254083a00c4e11)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8d254083a00c4e11)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8d254083a00c4e11)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8d254083a00c4e11)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8d254083a00c4e11)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8d254083a00c4e11)]
    fn reference_8d254083a00c4e11(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8d254083a00c4e11"
        );
        std::hint::black_box(result)
    }
    fn setup_native_53986ebfd71f8fe9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_53986EBFD71F8FE9,
        GROUP_NAME,
        "count_python_s_s_b_and_53986ebfd71f8fe9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_53986ebfd71f8fe9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_53986ebfd71f8fe9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_53986ebfd71f8fe9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_53986ebfd71f8fe9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_53986ebfd71f8fe9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_53986ebfd71f8fe9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_53986ebfd71f8fe9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_53986ebfd71f8fe9)]
    #[bench::space_run(args = (8usize), setup = setup_native_53986ebfd71f8fe9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_53986ebfd71f8fe9)]
    #[bench::alternating(args = (10usize), setup = setup_native_53986ebfd71f8fe9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_53986ebfd71f8fe9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_53986ebfd71f8fe9)]
    fn native_53986ebfd71f8fe9(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_53986ebfd71f8fe9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_53986ebfd71f8fe9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_53986EBFD71F8FE9,
        GROUP_NAME,
        "count_rust_s_s_b_and_53986ebfd71f8fe9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_53986ebfd71f8fe9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_53986ebfd71f8fe9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_53986ebfd71f8fe9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_53986ebfd71f8fe9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_53986ebfd71f8fe9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_53986ebfd71f8fe9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_53986ebfd71f8fe9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_53986ebfd71f8fe9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_53986ebfd71f8fe9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_53986ebfd71f8fe9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_53986ebfd71f8fe9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_53986ebfd71f8fe9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_53986ebfd71f8fe9)]
    fn rust_53986ebfd71f8fe9(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_53986ebfd71f8fe9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_53986ebfd71f8fe9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_53986EBFD71F8FE9,
        GROUP_NAME,
        "count_rust_s_s_b_and_53986ebfd71f8fe9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_53986ebfd71f8fe9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_53986ebfd71f8fe9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_53986ebfd71f8fe9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_53986ebfd71f8fe9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_53986ebfd71f8fe9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_53986ebfd71f8fe9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_53986ebfd71f8fe9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_53986ebfd71f8fe9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_53986ebfd71f8fe9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_53986ebfd71f8fe9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_53986ebfd71f8fe9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_53986ebfd71f8fe9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_53986ebfd71f8fe9)]
    fn reference_53986ebfd71f8fe9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_53986ebfd71f8fe9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_15fe55a2bccf6483(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_15FE55A2BCCF6483,
        GROUP_NAME,
        "count_python_double_quoted_string_that_15fe55a2bccf6483"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_15fe55a2bccf6483)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_15fe55a2bccf6483)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_15fe55a2bccf6483)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_15fe55a2bccf6483)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_15fe55a2bccf6483)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_15fe55a2bccf6483)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_15fe55a2bccf6483)]
    #[bench::zero_run(args = (7usize), setup = setup_native_15fe55a2bccf6483)]
    #[bench::space_run(args = (8usize), setup = setup_native_15fe55a2bccf6483)]
    #[bench::newline_run(args = (9usize), setup = setup_native_15fe55a2bccf6483)]
    #[bench::alternating(args = (10usize), setup = setup_native_15fe55a2bccf6483)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_15fe55a2bccf6483)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_15fe55a2bccf6483)]
    fn native_15fe55a2bccf6483(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_15fe55a2bccf6483"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_15fe55a2bccf6483(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_15FE55A2BCCF6483,
        GROUP_NAME,
        "count_rust_double_quoted_string_that_15fe55a2bccf6483"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_15fe55a2bccf6483)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_15fe55a2bccf6483)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_15fe55a2bccf6483)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_15fe55a2bccf6483)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_15fe55a2bccf6483)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_15fe55a2bccf6483)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_15fe55a2bccf6483)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_15fe55a2bccf6483)]
    #[bench::space_run(args = (8usize), setup = setup_rust_15fe55a2bccf6483)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_15fe55a2bccf6483)]
    #[bench::alternating(args = (10usize), setup = setup_rust_15fe55a2bccf6483)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_15fe55a2bccf6483)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_15fe55a2bccf6483)]
    fn rust_15fe55a2bccf6483(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_15fe55a2bccf6483"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_15fe55a2bccf6483(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_15FE55A2BCCF6483,
        GROUP_NAME,
        "count_rust_double_quoted_string_that_15fe55a2bccf6483"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_15fe55a2bccf6483)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_15fe55a2bccf6483)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_15fe55a2bccf6483)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_15fe55a2bccf6483)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_15fe55a2bccf6483)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_15fe55a2bccf6483)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_15fe55a2bccf6483)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_15fe55a2bccf6483)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_15fe55a2bccf6483)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_15fe55a2bccf6483)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_15fe55a2bccf6483)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_15fe55a2bccf6483)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_15fe55a2bccf6483)]
    fn reference_15fe55a2bccf6483(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_15fe55a2bccf6483"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0da81f193c216db5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0DA81F193C216DB5,
        GROUP_NAME,
        "count_python_xxx_mbedtls_config_file_0da81f193c216db5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0da81f193c216db5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0da81f193c216db5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0da81f193c216db5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0da81f193c216db5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0da81f193c216db5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0da81f193c216db5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0da81f193c216db5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0da81f193c216db5)]
    #[bench::space_run(args = (8usize), setup = setup_native_0da81f193c216db5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0da81f193c216db5)]
    #[bench::alternating(args = (10usize), setup = setup_native_0da81f193c216db5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0da81f193c216db5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0da81f193c216db5)]
    fn native_0da81f193c216db5(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0da81f193c216db5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0da81f193c216db5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0DA81F193C216DB5,
        GROUP_NAME,
        "count_rust_xxx_mbedtls_config_file_0da81f193c216db5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0da81f193c216db5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0da81f193c216db5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0da81f193c216db5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0da81f193c216db5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0da81f193c216db5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0da81f193c216db5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0da81f193c216db5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0da81f193c216db5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0da81f193c216db5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0da81f193c216db5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0da81f193c216db5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0da81f193c216db5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0da81f193c216db5)]
    fn rust_0da81f193c216db5(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0da81f193c216db5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0da81f193c216db5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0DA81F193C216DB5,
        GROUP_NAME,
        "count_rust_xxx_mbedtls_config_file_0da81f193c216db5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0da81f193c216db5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0da81f193c216db5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0da81f193c216db5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0da81f193c216db5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0da81f193c216db5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0da81f193c216db5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0da81f193c216db5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0da81f193c216db5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0da81f193c216db5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0da81f193c216db5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0da81f193c216db5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0da81f193c216db5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0da81f193c216db5)]
    fn reference_0da81f193c216db5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0da81f193c216db5"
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
                criterion::BenchmarkId::new(NATIVE_6E4BC1C66C317A3E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6e4bc1c66c317a3e(regime);
                    bencher.iter(|| native_6e4bc1c66c317a3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6E4BC1C66C317A3E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6e4bc1c66c317a3e(regime);
                    bencher.iter(|| rust_6e4bc1c66c317a3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6E4BC1C66C317A3E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6e4bc1c66c317a3e(regime);
                    bencher.iter(|| reference_6e4bc1c66c317a3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_08713D607616B8E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_08713d607616b8e5(regime);
                    bencher.iter(|| native_08713d607616b8e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_08713D607616B8E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_08713d607616b8e5(regime);
                    bencher.iter(|| rust_08713d607616b8e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08713D607616B8E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08713d607616b8e5(regime);
                    bencher.iter(|| reference_08713d607616b8e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9F27350E2FC4D6AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9f27350e2fc4d6ad(regime);
                    bencher.iter(|| native_9f27350e2fc4d6ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9F27350E2FC4D6AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9f27350e2fc4d6ad(regime);
                    bencher.iter(|| rust_9f27350e2fc4d6ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9F27350E2FC4D6AD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9f27350e2fc4d6ad(regime);
                    bencher.iter(|| reference_9f27350e2fc4d6ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1E74EA43269AA8D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1e74ea43269aa8d2(regime);
                    bencher.iter(|| native_1e74ea43269aa8d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1E74EA43269AA8D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1e74ea43269aa8d2(regime);
                    bencher.iter(|| rust_1e74ea43269aa8d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1E74EA43269AA8D2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1e74ea43269aa8d2(regime);
                    bencher.iter(|| reference_1e74ea43269aa8d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_344394AD06043609.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_344394ad06043609(regime);
                    bencher.iter(|| native_344394ad06043609(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_344394AD06043609.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_344394ad06043609(regime);
                    bencher.iter(|| rust_344394ad06043609(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_344394AD06043609.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_344394ad06043609(regime);
                    bencher.iter(|| reference_344394ad06043609(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B074B3FE71423D49.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b074b3fe71423d49(regime);
                    bencher.iter(|| native_b074b3fe71423d49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B074B3FE71423D49.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b074b3fe71423d49(regime);
                    bencher.iter(|| rust_b074b3fe71423d49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B074B3FE71423D49.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b074b3fe71423d49(regime);
                    bencher.iter(|| reference_b074b3fe71423d49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E1706FC56086972B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e1706fc56086972b(regime);
                    bencher.iter(|| native_e1706fc56086972b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E1706FC56086972B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e1706fc56086972b(regime);
                    bencher.iter(|| rust_e1706fc56086972b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E1706FC56086972B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e1706fc56086972b(regime);
                    bencher.iter(|| reference_e1706fc56086972b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D048930D3B1E027E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d048930d3b1e027e(regime);
                    bencher.iter(|| native_d048930d3b1e027e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D048930D3B1E027E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d048930d3b1e027e(regime);
                    bencher.iter(|| rust_d048930d3b1e027e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D048930D3B1E027E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d048930d3b1e027e(regime);
                    bencher.iter(|| reference_d048930d3b1e027e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2632B6CBD30D12DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2632b6cbd30d12db(regime);
                    bencher.iter(|| native_2632b6cbd30d12db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2632B6CBD30D12DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2632b6cbd30d12db(regime);
                    bencher.iter(|| rust_2632b6cbd30d12db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2632B6CBD30D12DB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2632b6cbd30d12db(regime);
                    bencher.iter(|| reference_2632b6cbd30d12db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_993EE034E158239C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_993ee034e158239c(regime);
                    bencher.iter(|| native_993ee034e158239c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_993EE034E158239C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_993ee034e158239c(regime);
                    bencher.iter(|| rust_993ee034e158239c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_993EE034E158239C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_993ee034e158239c(regime);
                    bencher.iter(|| reference_993ee034e158239c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_43B85CB1207B7741.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_43b85cb1207b7741(regime);
                    bencher.iter(|| native_43b85cb1207b7741(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_43B85CB1207B7741.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_43b85cb1207b7741(regime);
                    bencher.iter(|| rust_43b85cb1207b7741(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_43B85CB1207B7741.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_43b85cb1207b7741(regime);
                    bencher.iter(|| reference_43b85cb1207b7741(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D8FC1416FBF1AB0B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d8fc1416fbf1ab0b(regime);
                    bencher.iter(|| native_d8fc1416fbf1ab0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D8FC1416FBF1AB0B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d8fc1416fbf1ab0b(regime);
                    bencher.iter(|| rust_d8fc1416fbf1ab0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D8FC1416FBF1AB0B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d8fc1416fbf1ab0b(regime);
                    bencher.iter(|| reference_d8fc1416fbf1ab0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BC44555A528502B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bc44555a528502b0(regime);
                    bencher.iter(|| native_bc44555a528502b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BC44555A528502B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bc44555a528502b0(regime);
                    bencher.iter(|| rust_bc44555a528502b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BC44555A528502B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bc44555a528502b0(regime);
                    bencher.iter(|| reference_bc44555a528502b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D908C878C3CA45EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d908c878c3ca45eb(regime);
                    bencher.iter(|| native_d908c878c3ca45eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D908C878C3CA45EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d908c878c3ca45eb(regime);
                    bencher.iter(|| rust_d908c878c3ca45eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D908C878C3CA45EB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d908c878c3ca45eb(regime);
                    bencher.iter(|| reference_d908c878c3ca45eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_372439153264316D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_372439153264316d(regime);
                    bencher.iter(|| native_372439153264316d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_372439153264316D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_372439153264316d(regime);
                    bencher.iter(|| rust_372439153264316d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_372439153264316D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_372439153264316d(regime);
                    bencher.iter(|| reference_372439153264316d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0355071863C8A6D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0355071863c8a6d5(regime);
                    bencher.iter(|| native_0355071863c8a6d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0355071863C8A6D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0355071863c8a6d5(regime);
                    bencher.iter(|| rust_0355071863c8a6d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0355071863C8A6D5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0355071863c8a6d5(regime);
                    bencher.iter(|| reference_0355071863c8a6d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_68B9F90174708BAF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_68b9f90174708baf(regime);
                    bencher.iter(|| native_68b9f90174708baf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_68B9F90174708BAF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_68b9f90174708baf(regime);
                    bencher.iter(|| rust_68b9f90174708baf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_68B9F90174708BAF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_68b9f90174708baf(regime);
                    bencher.iter(|| reference_68b9f90174708baf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_81541C24E24E9F3D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_81541c24e24e9f3d(regime);
                    bencher.iter(|| native_81541c24e24e9f3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_81541C24E24E9F3D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_81541c24e24e9f3d(regime);
                    bencher.iter(|| rust_81541c24e24e9f3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_81541C24E24E9F3D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_81541c24e24e9f3d(regime);
                    bencher.iter(|| reference_81541c24e24e9f3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9C48E2FA15DFF9AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9c48e2fa15dff9af(regime);
                    bencher.iter(|| native_9c48e2fa15dff9af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9C48E2FA15DFF9AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9c48e2fa15dff9af(regime);
                    bencher.iter(|| rust_9c48e2fa15dff9af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9C48E2FA15DFF9AF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9c48e2fa15dff9af(regime);
                    bencher.iter(|| reference_9c48e2fa15dff9af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B0E8734E95FB6A5B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b0e8734e95fb6a5b(regime);
                    bencher.iter(|| native_b0e8734e95fb6a5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B0E8734E95FB6A5B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b0e8734e95fb6a5b(regime);
                    bencher.iter(|| rust_b0e8734e95fb6a5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B0E8734E95FB6A5B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b0e8734e95fb6a5b(regime);
                    bencher.iter(|| reference_b0e8734e95fb6a5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8D254083A00C4E11.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8d254083a00c4e11(regime);
                    bencher.iter(|| native_8d254083a00c4e11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8D254083A00C4E11.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8d254083a00c4e11(regime);
                    bencher.iter(|| rust_8d254083a00c4e11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8D254083A00C4E11.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8d254083a00c4e11(regime);
                    bencher.iter(|| reference_8d254083a00c4e11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_53986EBFD71F8FE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_53986ebfd71f8fe9(regime);
                    bencher.iter(|| native_53986ebfd71f8fe9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_53986EBFD71F8FE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_53986ebfd71f8fe9(regime);
                    bencher.iter(|| rust_53986ebfd71f8fe9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_53986EBFD71F8FE9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_53986ebfd71f8fe9(regime);
                    bencher.iter(|| reference_53986ebfd71f8fe9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_15FE55A2BCCF6483.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_15fe55a2bccf6483(regime);
                    bencher.iter(|| native_15fe55a2bccf6483(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_15FE55A2BCCF6483.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_15fe55a2bccf6483(regime);
                    bencher.iter(|| rust_15fe55a2bccf6483(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_15FE55A2BCCF6483.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_15fe55a2bccf6483(regime);
                    bencher.iter(|| reference_15fe55a2bccf6483(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0DA81F193C216DB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0da81f193c216db5(regime);
                    bencher.iter(|| native_0da81f193c216db5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0DA81F193C216DB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0da81f193c216db5(regime);
                    bencher.iter(|| rust_0da81f193c216db5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0DA81F193C216DB5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0da81f193c216db5(regime);
                    bencher.iter(|| reference_0da81f193c216db5(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_6E4BC1C66C317A3E , RUST_6E4BC1C66C317A3E , REFERENCE_6E4BC1C66C317A3E , NATIVE_08713D607616B8E5 , RUST_08713D607616B8E5 , REFERENCE_08713D607616B8E5 , NATIVE_9F27350E2FC4D6AD , RUST_9F27350E2FC4D6AD , REFERENCE_9F27350E2FC4D6AD , NATIVE_1E74EA43269AA8D2 , RUST_1E74EA43269AA8D2 , REFERENCE_1E74EA43269AA8D2 , NATIVE_344394AD06043609 , RUST_344394AD06043609 , REFERENCE_344394AD06043609 , NATIVE_B074B3FE71423D49 , RUST_B074B3FE71423D49 , REFERENCE_B074B3FE71423D49 , NATIVE_E1706FC56086972B , RUST_E1706FC56086972B , REFERENCE_E1706FC56086972B , NATIVE_D048930D3B1E027E , RUST_D048930D3B1E027E , REFERENCE_D048930D3B1E027E , NATIVE_2632B6CBD30D12DB , RUST_2632B6CBD30D12DB , REFERENCE_2632B6CBD30D12DB , NATIVE_993EE034E158239C , RUST_993EE034E158239C , REFERENCE_993EE034E158239C , NATIVE_43B85CB1207B7741 , RUST_43B85CB1207B7741 , REFERENCE_43B85CB1207B7741 , NATIVE_D8FC1416FBF1AB0B , RUST_D8FC1416FBF1AB0B , REFERENCE_D8FC1416FBF1AB0B , NATIVE_BC44555A528502B0 , RUST_BC44555A528502B0 , REFERENCE_BC44555A528502B0 , NATIVE_D908C878C3CA45EB , RUST_D908C878C3CA45EB , REFERENCE_D908C878C3CA45EB , NATIVE_372439153264316D , RUST_372439153264316D , REFERENCE_372439153264316D , NATIVE_0355071863C8A6D5 , RUST_0355071863C8A6D5 , REFERENCE_0355071863C8A6D5 , NATIVE_68B9F90174708BAF , RUST_68B9F90174708BAF , REFERENCE_68B9F90174708BAF , NATIVE_81541C24E24E9F3D , RUST_81541C24E24E9F3D , REFERENCE_81541C24E24E9F3D , NATIVE_9C48E2FA15DFF9AF , RUST_9C48E2FA15DFF9AF , REFERENCE_9C48E2FA15DFF9AF , NATIVE_B0E8734E95FB6A5B , RUST_B0E8734E95FB6A5B , REFERENCE_B0E8734E95FB6A5B , NATIVE_8D254083A00C4E11 , RUST_8D254083A00C4E11 , REFERENCE_8D254083A00C4E11 , NATIVE_53986EBFD71F8FE9 , RUST_53986EBFD71F8FE9 , REFERENCE_53986EBFD71F8FE9 , NATIVE_15FE55A2BCCF6483 , RUST_15FE55A2BCCF6483 , REFERENCE_15FE55A2BCCF6483 , NATIVE_0DA81F193C216DB5 , RUST_0DA81F193C216DB5 , REFERENCE_0DA81F193C216DB5] , } , } ,);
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
