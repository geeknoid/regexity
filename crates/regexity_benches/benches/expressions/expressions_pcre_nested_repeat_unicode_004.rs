//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_nested_repeat_unicode_004";
regexity::regex!(
    Native0,
    "ssh:\\/\\/(?:[^@\\s]+@)?(?:[\\w\\:\\.\\-\\[\\]\\@]+[^\\w\\:\\.\\-\\[\\]\\@\\/\\ ]|[^\\w\\:\\.\\-\\[\\]\\@\\/\\ ][\\w\\:\\.\\-\\[\\]\\@])",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "ssh:\\/\\/(?:[^@\\s]+@)?(?:[\\w\\:\\.\\-\\[\\]\\@]+[^\\w\\:\\.\\-\\[\\]\\@\\/\\ ]|[^\\w\\:\\.\\-\\[\\]\\@\\/\\ ][\\w\\:\\.\\-\\[\\]\\@])",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "href=[\"']?v?(\\d+(?:\\.\\d+)+)/", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "href=[\"']?v?(\\d+(?:\\.\\d+)+)/", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "\\[/?([^<>&/\\[\\]\\x00-\\x20=]++)",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\[/?([^<>&/\\[\\]\\x00-\\x20=]++)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "https?://replit\\.com/(?<address>@\\w{2,15}/[a-zA-Z0-9-]{0,60})(?:#[\\w.]+)?",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "https?://replit\\.com/(?<address>@\\w{2,15}/[a-zA-Z0-9-]{0,60})(?:#[\\w.]+)?",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "Release\\s(\\d+(?:\\.\\d+)+)", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "Release\\s(\\d+(?:\\.\\d+)+)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "((::){0,1}[A-Z]\\w*)+", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "((::){0,1}[A-Z]\\w*)+", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "((::){0,1}[A-Z][-\\w]*)+", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "((::){0,1}[A-Z][-\\w]*)+", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "((?:::){0,1}(?:[a-z_](?:[\\w-]*\\w)?))+",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "((?:::){0,1}(?:[a-z_](?:[\\w-]*\\w)?))+",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "( -Xclang \\S+)+", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "( -Xclang \\S+)+", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "(?:[^\\x06]+\\x06\\x08\\x2B\\x06\\x01\\x05\\x05\\x07\\x30\\x02\\x86){10,}",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "(?:[^\\x06]+\\x06\\x08\\x2B\\x06\\x01\\x05\\x05\\x07\\x30\\x02\\x86){10,}",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "[\\p{Cc}\\x7F]++", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "[\\p{Cc}\\x7F]++", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "[^a-zA-Z0-9\\x7f-\\xff]++", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "[^a-zA-Z0-9\\x7f-\\xff]++", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "(?:\\|\\||[^\\|])++", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "(?:\\|\\||[^\\|])++", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "(?:(\\\\[|])|[^|`]|`[^`]+`|`)+", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "(?:(\\\\[|])|[^|`]|`[^`]+`|`)+", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "(?:\\w=\"[^\"]*\"|\\w=\\w|\\w)+", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "(?:\\w=\"[^\"]*\"|\\w=\\w|\\w)+", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "(?:[^\",]++|\"[^\"]++\")+", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "(?:[^\",]++|\"[^\"]++\")+", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "(?:[^\\s()\"']|\\((?:[^\\s()]*|\\([^\\s()]*\\))*\\))+",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "(?:[^\\s()\"']|\\((?:[^\\s()]*|\\([^\\s()]*\\))*\\))+",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "(Chrw\\(\\d{1,3}\\)\\s&\\s){7}", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "(Chrw\\(\\d{1,3}\\)\\s&\\s){7}", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "(\\xC7\\x45.{5}){20}", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "(\\xC7\\x45.{5}){20}", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "(\\xC6\\x45.{2}){25}", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "(\\xC6\\x45.{2}){25}", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "(\\xC6\\x85.{5}){25}", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "(\\xC6\\x85.{5}){25}", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "(\\xC6\\x84\\x24.{5}){25}", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "(\\xC6\\x84\\x24.{5}){25}", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "(\\xC6\\x44\\x24.{2}){25}", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "(\\xC6\\x44\\x24.{2}){25}", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "(?:[\\\\-_.!~*'()a-zA-Z\\d;:&=+$,{}]|%[a-fA-F\\d]{2})*",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "(?:[\\\\-_.!~*'()a-zA-Z\\d;:&=+$,{}]|%[a-fA-F\\d]{2})*",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "(?:\\s+\\#.*)?", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "(?:\\s+\\#.*)?", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "0(?:\\.\\d+)?|\\.\\d+|1(?:\\.0+)?",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "0(?:\\.\\d+)?|\\.\\d+|1(?:\\.0+)?", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
static ENTRIES: [support::Entry; 26usize] = [
    support::Entry {
        local: 0usize,
        index: 13768usize,
        id: "4137f5a254fa8ddd",
        pattern: "ssh:\\/\\/(?:[^@\\s]+@)?(?:[\\w\\:\\.\\-\\[\\]\\@]+[^\\w\\:\\.\\-\\[\\]\\@\\/\\ ]|[^\\w\\:\\.\\-\\[\\]\\@\\/\\ ][\\w\\:\\.\\-\\[\\]\\@])",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/scm_tools_rce/scm_tools_rce.rules",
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
        index: 13366usize,
        id: "456f9361ad392e51",
        pattern: "href=[\"']?v?(\\d+(?:\\.\\d+)+)/",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/livecheck/strategy/apache.rb",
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
        index: 7375usize,
        id: "8695e05ca95ed914",
        pattern: "\\[/?([^<>&/\\[\\]\\x00-\\x20=]++)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
        index: 13438usize,
        id: "682dd89a7e1e62b4",
        pattern: "https?://replit\\.com/(?<address>@\\w{2,15}/[a-zA-Z0-9-]{0,60})(?:#[\\w.]+)?",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/replit_tag.rb",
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
        index: 5118usize,
        id: "19104a1020189751",
        pattern: "Release\\s(\\d+(?:\\.\\d+)+)",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/database/drivers/oci8/oci8_driver.php",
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
        index: 540usize,
        id: "7128cfb58b7bd96c",
        pattern: "((::){0,1}[A-Z]\\w*)+",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/pops/parser/lexer2.rb",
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
        index: 539usize,
        id: "b124e5386b99efb5",
        pattern: "((::){0,1}[A-Z][-\\w]*)+",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/pops/parser/lexer2.rb",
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
        index: 549usize,
        id: "d0948d779fc4c89f",
        pattern: "((?:::){0,1}(?:[a-z_](?:[\\w-]*\\w)?))+",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/pops/parser/lexer2.rb",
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
        index: 494usize,
        id: "1a6a99847c7b00ff",
        pattern: "( -Xclang \\S+)+",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/extend/ENV/std.rb",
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
        index: 949usize,
        id: "1704cda31dfca8c6",
        pattern: "(?:[^\\x06]+\\x06\\x08\\x2B\\x06\\x01\\x05\\x05\\x07\\x30\\x02\\x86){10,}",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/CVE-2016-7636/CVE-2016-7636.rules",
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
        index: 5697usize,
        id: "ca99a1d832d48dae",
        pattern: "[\\p{Cc}\\x7F]++",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Console/Helper/Helper.php",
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
        index: 6093usize,
        id: "e0a044cd4d2debdb",
        pattern: "[^a-zA-Z0-9\\x7f-\\xff]++",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/String/ByteString.php",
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
        index: 1028usize,
        id: "9ad4e7a11ab8f557",
        pattern: "(?:\\|\\||[^\\|])++",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Contracts/Translation/TranslatorTrait.php",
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
        index: 865usize,
        id: "d2720e1f9bdaff02",
        pattern: "(?:(\\\\[|])|[^|`]|`[^`]+`|`)+",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Markdown/ParsedownGravTrait.php",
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
        index: 1022usize,
        id: "4d349cde220e006a",
        pattern: "(?:\\w=\"[^\"]*\"|\\w=\\w|\\w)+",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/lib/jekyll/tags/highlight.rb",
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
        index: 941usize,
        id: "6e144af9e3829ba0",
        pattern: "(?:[^\",]++|\"[^\"]++\")+",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/web/Request.php",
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
        index: 948usize,
        id: "c46dcf3092ead08b",
        pattern: "(?:[^\\s()\"']|\\((?:[^\\s()]*|\\([^\\s()]*\\))*\\))+",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/app/services/inline_uploads.rb",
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
        index: 1894usize,
        id: "231756373b247842",
        pattern: "(Chrw\\(\\d{1,3}\\)\\s&\\s){7}",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_APT19_CVE-2017-0199.yar",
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
        index: 2877usize,
        id: "0ca6300f3bf1a208",
        pattern: "(\\xC7\\x45.{5}){20}",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_triton_mal_sshdoor.yar",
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
        index: 2874usize,
        id: "263e953dd01d472d",
        pattern: "(\\xC6\\x45.{2}){25}",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_triton_mal_sshdoor.yar",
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
        index: 2876usize,
        id: "7410c82356536828",
        pattern: "(\\xC6\\x85.{5}){25}",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_triton_mal_sshdoor.yar",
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
        index: 2875usize,
        id: "accd21675f4dfe9f",
        pattern: "(\\xC6\\x84\\x24.{5}){25}",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_triton_mal_sshdoor.yar",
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
        index: 2873usize,
        id: "e70e243e928d811e",
        pattern: "(\\xC6\\x44\\x24.{2}){25}",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_triton_mal_sshdoor.yar",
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
        index: 938usize,
        id: "78440d55af05b842",
        pattern: "(?:[\\\\-_.!~*'()a-zA-Z\\d;:&=+$,{}]|%[a-fA-F\\d]{2})*",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/url_sanitizer.rb",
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
        index: 1011usize,
        id: "fd5159eaa0336361",
        pattern: "(?:\\s+\\#.*)?",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/CPAN/Meta/YAML.pm",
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
        index: 3681usize,
        id: "4def7ca5ffd2b30b",
        pattern: "0(?:\\.\\d+)?|\\.\\d+|1(?:\\.0+)?",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/banzai/color_parser.rb",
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
];
mod measurements {
    use super::*;
    fn setup_rust_4137f5a254fa8ddd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4137F5A254FA8DDD,
        GROUP_NAME,
        "count_rust_ssh_s_w_w_4137f5a254fa8ddd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4137f5a254fa8ddd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4137f5a254fa8ddd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4137f5a254fa8ddd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4137f5a254fa8ddd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4137f5a254fa8ddd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4137f5a254fa8ddd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4137f5a254fa8ddd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4137f5a254fa8ddd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4137f5a254fa8ddd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4137f5a254fa8ddd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4137f5a254fa8ddd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4137f5a254fa8ddd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4137f5a254fa8ddd)]
    fn rust_4137f5a254fa8ddd(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4137f5a254fa8ddd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4137f5a254fa8ddd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4137F5A254FA8DDD,
        GROUP_NAME,
        "count_rust_ssh_s_w_w_4137f5a254fa8ddd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4137f5a254fa8ddd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4137f5a254fa8ddd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4137f5a254fa8ddd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4137f5a254fa8ddd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4137f5a254fa8ddd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4137f5a254fa8ddd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4137f5a254fa8ddd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4137f5a254fa8ddd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4137f5a254fa8ddd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4137f5a254fa8ddd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4137f5a254fa8ddd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4137f5a254fa8ddd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4137f5a254fa8ddd)]
    fn reference_4137f5a254fa8ddd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4137f5a254fa8ddd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_456f9361ad392e51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_456F9361AD392E51,
        GROUP_NAME,
        "count_rust_href_v_d_d_456f9361ad392e51"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_456f9361ad392e51)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_456f9361ad392e51)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_456f9361ad392e51)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_456f9361ad392e51)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_456f9361ad392e51)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_456f9361ad392e51)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_456f9361ad392e51)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_456f9361ad392e51)]
    #[bench::space_run(args = (8usize), setup = setup_rust_456f9361ad392e51)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_456f9361ad392e51)]
    #[bench::alternating(args = (10usize), setup = setup_rust_456f9361ad392e51)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_456f9361ad392e51)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_456f9361ad392e51)]
    fn rust_456f9361ad392e51(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_456f9361ad392e51"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_456f9361ad392e51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_456F9361AD392E51,
        GROUP_NAME,
        "count_rust_href_v_d_d_456f9361ad392e51"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_456f9361ad392e51)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_456f9361ad392e51)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_456f9361ad392e51)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_456f9361ad392e51)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_456f9361ad392e51)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_456f9361ad392e51)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_456f9361ad392e51)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_456f9361ad392e51)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_456f9361ad392e51)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_456f9361ad392e51)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_456f9361ad392e51)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_456f9361ad392e51)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_456f9361ad392e51)]
    fn reference_456f9361ad392e51(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_456f9361ad392e51"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8695e05ca95ed914(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8695E05CA95ED914,
        GROUP_NAME,
        "count_pcre_x00_x20_8695e05ca95ed914"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8695e05ca95ed914)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8695e05ca95ed914)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8695e05ca95ed914)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8695e05ca95ed914)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8695e05ca95ed914)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8695e05ca95ed914)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8695e05ca95ed914)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8695e05ca95ed914)]
    #[bench::space_run(args = (8usize), setup = setup_native_8695e05ca95ed914)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8695e05ca95ed914)]
    #[bench::alternating(args = (10usize), setup = setup_native_8695e05ca95ed914)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8695e05ca95ed914)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8695e05ca95ed914)]
    fn native_8695e05ca95ed914(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8695e05ca95ed914"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8695e05ca95ed914(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8695E05CA95ED914,
        GROUP_NAME,
        "count_rust_x00_x20_8695e05ca95ed914"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8695e05ca95ed914)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8695e05ca95ed914)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8695e05ca95ed914)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8695e05ca95ed914)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8695e05ca95ed914)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8695e05ca95ed914)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8695e05ca95ed914)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8695e05ca95ed914)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8695e05ca95ed914)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8695e05ca95ed914)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8695e05ca95ed914)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8695e05ca95ed914)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8695e05ca95ed914)]
    fn rust_8695e05ca95ed914(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8695e05ca95ed914"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8695e05ca95ed914(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8695E05CA95ED914,
        GROUP_NAME,
        "count_rust_x00_x20_8695e05ca95ed914"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8695e05ca95ed914)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8695e05ca95ed914)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8695e05ca95ed914)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8695e05ca95ed914)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8695e05ca95ed914)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8695e05ca95ed914)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8695e05ca95ed914)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8695e05ca95ed914)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8695e05ca95ed914)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8695e05ca95ed914)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8695e05ca95ed914)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8695e05ca95ed914)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8695e05ca95ed914)]
    fn reference_8695e05ca95ed914(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8695e05ca95ed914"
        );
        std::hint::black_box(result)
    }
    fn setup_native_682dd89a7e1e62b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_682DD89A7E1E62B4,
        GROUP_NAME,
        "count_pcre_https_replit_com_address_682dd89a7e1e62b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_682dd89a7e1e62b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_682dd89a7e1e62b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_682dd89a7e1e62b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_682dd89a7e1e62b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_682dd89a7e1e62b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_682dd89a7e1e62b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_682dd89a7e1e62b4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_682dd89a7e1e62b4)]
    #[bench::space_run(args = (8usize), setup = setup_native_682dd89a7e1e62b4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_682dd89a7e1e62b4)]
    #[bench::alternating(args = (10usize), setup = setup_native_682dd89a7e1e62b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_682dd89a7e1e62b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_682dd89a7e1e62b4)]
    fn native_682dd89a7e1e62b4(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_682dd89a7e1e62b4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_682dd89a7e1e62b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_682DD89A7E1E62B4,
        GROUP_NAME,
        "count_rust_https_replit_com_address_682dd89a7e1e62b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_682dd89a7e1e62b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_682dd89a7e1e62b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_682dd89a7e1e62b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_682dd89a7e1e62b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_682dd89a7e1e62b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_682dd89a7e1e62b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_682dd89a7e1e62b4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_682dd89a7e1e62b4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_682dd89a7e1e62b4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_682dd89a7e1e62b4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_682dd89a7e1e62b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_682dd89a7e1e62b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_682dd89a7e1e62b4)]
    fn rust_682dd89a7e1e62b4(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_682dd89a7e1e62b4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_682dd89a7e1e62b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_682DD89A7E1E62B4,
        GROUP_NAME,
        "count_rust_https_replit_com_address_682dd89a7e1e62b4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_682dd89a7e1e62b4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_682dd89a7e1e62b4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_682dd89a7e1e62b4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_682dd89a7e1e62b4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_682dd89a7e1e62b4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_682dd89a7e1e62b4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_682dd89a7e1e62b4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_682dd89a7e1e62b4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_682dd89a7e1e62b4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_682dd89a7e1e62b4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_682dd89a7e1e62b4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_682dd89a7e1e62b4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_682dd89a7e1e62b4)]
    fn reference_682dd89a7e1e62b4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_682dd89a7e1e62b4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_19104a1020189751(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_19104A1020189751,
        GROUP_NAME,
        "count_rust_release_s_d_d_19104a1020189751"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_19104a1020189751)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_19104a1020189751)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_19104a1020189751)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_19104a1020189751)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_19104a1020189751)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_19104a1020189751)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_19104a1020189751)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_19104a1020189751)]
    #[bench::space_run(args = (8usize), setup = setup_rust_19104a1020189751)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_19104a1020189751)]
    #[bench::alternating(args = (10usize), setup = setup_rust_19104a1020189751)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_19104a1020189751)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_19104a1020189751)]
    fn rust_19104a1020189751(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_19104a1020189751"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_19104a1020189751(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_19104A1020189751,
        GROUP_NAME,
        "count_rust_release_s_d_d_19104a1020189751"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_19104a1020189751)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_19104a1020189751)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_19104a1020189751)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_19104a1020189751)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_19104a1020189751)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_19104a1020189751)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_19104a1020189751)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_19104a1020189751)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_19104a1020189751)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_19104a1020189751)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_19104a1020189751)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_19104a1020189751)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_19104a1020189751)]
    fn reference_19104a1020189751(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_19104a1020189751"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7128cfb58b7bd96c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7128CFB58B7BD96C,
        GROUP_NAME,
        "count_pcre_0_1_a_z_7128cfb58b7bd96c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7128cfb58b7bd96c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7128cfb58b7bd96c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7128cfb58b7bd96c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7128cfb58b7bd96c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7128cfb58b7bd96c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7128cfb58b7bd96c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7128cfb58b7bd96c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7128cfb58b7bd96c)]
    #[bench::space_run(args = (8usize), setup = setup_native_7128cfb58b7bd96c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7128cfb58b7bd96c)]
    #[bench::alternating(args = (10usize), setup = setup_native_7128cfb58b7bd96c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7128cfb58b7bd96c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7128cfb58b7bd96c)]
    fn native_7128cfb58b7bd96c(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7128cfb58b7bd96c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7128cfb58b7bd96c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7128CFB58B7BD96C,
        GROUP_NAME,
        "count_rust_0_1_a_z_7128cfb58b7bd96c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7128cfb58b7bd96c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7128cfb58b7bd96c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7128cfb58b7bd96c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7128cfb58b7bd96c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7128cfb58b7bd96c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7128cfb58b7bd96c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7128cfb58b7bd96c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7128cfb58b7bd96c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7128cfb58b7bd96c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7128cfb58b7bd96c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7128cfb58b7bd96c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7128cfb58b7bd96c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7128cfb58b7bd96c)]
    fn rust_7128cfb58b7bd96c(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7128cfb58b7bd96c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7128cfb58b7bd96c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7128CFB58B7BD96C,
        GROUP_NAME,
        "count_rust_0_1_a_z_7128cfb58b7bd96c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7128cfb58b7bd96c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7128cfb58b7bd96c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7128cfb58b7bd96c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7128cfb58b7bd96c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7128cfb58b7bd96c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7128cfb58b7bd96c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7128cfb58b7bd96c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7128cfb58b7bd96c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7128cfb58b7bd96c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7128cfb58b7bd96c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7128cfb58b7bd96c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7128cfb58b7bd96c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7128cfb58b7bd96c)]
    fn reference_7128cfb58b7bd96c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7128cfb58b7bd96c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b124e5386b99efb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B124E5386B99EFB5,
        GROUP_NAME,
        "count_pcre_0_1_a_z_b124e5386b99efb5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b124e5386b99efb5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b124e5386b99efb5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b124e5386b99efb5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b124e5386b99efb5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b124e5386b99efb5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b124e5386b99efb5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b124e5386b99efb5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b124e5386b99efb5)]
    #[bench::space_run(args = (8usize), setup = setup_native_b124e5386b99efb5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b124e5386b99efb5)]
    #[bench::alternating(args = (10usize), setup = setup_native_b124e5386b99efb5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b124e5386b99efb5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b124e5386b99efb5)]
    fn native_b124e5386b99efb5(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b124e5386b99efb5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b124e5386b99efb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B124E5386B99EFB5,
        GROUP_NAME,
        "count_rust_0_1_a_z_b124e5386b99efb5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b124e5386b99efb5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b124e5386b99efb5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b124e5386b99efb5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b124e5386b99efb5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b124e5386b99efb5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b124e5386b99efb5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b124e5386b99efb5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b124e5386b99efb5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b124e5386b99efb5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b124e5386b99efb5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b124e5386b99efb5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b124e5386b99efb5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b124e5386b99efb5)]
    fn rust_b124e5386b99efb5(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b124e5386b99efb5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b124e5386b99efb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B124E5386B99EFB5,
        GROUP_NAME,
        "count_rust_0_1_a_z_b124e5386b99efb5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b124e5386b99efb5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b124e5386b99efb5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b124e5386b99efb5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b124e5386b99efb5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b124e5386b99efb5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b124e5386b99efb5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b124e5386b99efb5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b124e5386b99efb5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b124e5386b99efb5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b124e5386b99efb5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b124e5386b99efb5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b124e5386b99efb5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b124e5386b99efb5)]
    fn reference_b124e5386b99efb5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b124e5386b99efb5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d0948d779fc4c89f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D0948D779FC4C89F,
        GROUP_NAME,
        "count_pcre_0_1_a_z_d0948d779fc4c89f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d0948d779fc4c89f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d0948d779fc4c89f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d0948d779fc4c89f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d0948d779fc4c89f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d0948d779fc4c89f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d0948d779fc4c89f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d0948d779fc4c89f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d0948d779fc4c89f)]
    #[bench::space_run(args = (8usize), setup = setup_native_d0948d779fc4c89f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d0948d779fc4c89f)]
    #[bench::alternating(args = (10usize), setup = setup_native_d0948d779fc4c89f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d0948d779fc4c89f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d0948d779fc4c89f)]
    fn native_d0948d779fc4c89f(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d0948d779fc4c89f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d0948d779fc4c89f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D0948D779FC4C89F,
        GROUP_NAME,
        "count_rust_0_1_a_z_d0948d779fc4c89f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d0948d779fc4c89f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d0948d779fc4c89f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d0948d779fc4c89f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d0948d779fc4c89f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d0948d779fc4c89f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d0948d779fc4c89f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d0948d779fc4c89f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d0948d779fc4c89f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d0948d779fc4c89f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d0948d779fc4c89f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d0948d779fc4c89f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d0948d779fc4c89f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d0948d779fc4c89f)]
    fn rust_d0948d779fc4c89f(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d0948d779fc4c89f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d0948d779fc4c89f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D0948D779FC4C89F,
        GROUP_NAME,
        "count_rust_0_1_a_z_d0948d779fc4c89f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d0948d779fc4c89f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d0948d779fc4c89f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d0948d779fc4c89f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d0948d779fc4c89f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d0948d779fc4c89f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d0948d779fc4c89f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d0948d779fc4c89f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d0948d779fc4c89f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d0948d779fc4c89f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d0948d779fc4c89f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d0948d779fc4c89f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d0948d779fc4c89f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d0948d779fc4c89f)]
    fn reference_d0948d779fc4c89f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d0948d779fc4c89f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1a6a99847c7b00ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1A6A99847C7B00FF,
        GROUP_NAME,
        "count_pcre_xclang_s_1a6a99847c7b00ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1a6a99847c7b00ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1a6a99847c7b00ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1a6a99847c7b00ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1a6a99847c7b00ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1a6a99847c7b00ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1a6a99847c7b00ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1a6a99847c7b00ff)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1a6a99847c7b00ff)]
    #[bench::space_run(args = (8usize), setup = setup_native_1a6a99847c7b00ff)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1a6a99847c7b00ff)]
    #[bench::alternating(args = (10usize), setup = setup_native_1a6a99847c7b00ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1a6a99847c7b00ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1a6a99847c7b00ff)]
    fn native_1a6a99847c7b00ff(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1a6a99847c7b00ff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1a6a99847c7b00ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1A6A99847C7B00FF,
        GROUP_NAME,
        "count_rust_xclang_s_1a6a99847c7b00ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1a6a99847c7b00ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1a6a99847c7b00ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1a6a99847c7b00ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1a6a99847c7b00ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1a6a99847c7b00ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1a6a99847c7b00ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1a6a99847c7b00ff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1a6a99847c7b00ff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1a6a99847c7b00ff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1a6a99847c7b00ff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1a6a99847c7b00ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1a6a99847c7b00ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1a6a99847c7b00ff)]
    fn rust_1a6a99847c7b00ff(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1a6a99847c7b00ff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1a6a99847c7b00ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1A6A99847C7B00FF,
        GROUP_NAME,
        "count_rust_xclang_s_1a6a99847c7b00ff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1a6a99847c7b00ff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1a6a99847c7b00ff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1a6a99847c7b00ff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1a6a99847c7b00ff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1a6a99847c7b00ff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1a6a99847c7b00ff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1a6a99847c7b00ff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1a6a99847c7b00ff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1a6a99847c7b00ff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1a6a99847c7b00ff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1a6a99847c7b00ff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1a6a99847c7b00ff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1a6a99847c7b00ff)]
    fn reference_1a6a99847c7b00ff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1a6a99847c7b00ff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1704cda31dfca8c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1704CDA31DFCA8C6,
        GROUP_NAME,
        "count_rust_x06_x06_x08_x2b_1704cda31dfca8c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1704cda31dfca8c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1704cda31dfca8c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1704cda31dfca8c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1704cda31dfca8c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1704cda31dfca8c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1704cda31dfca8c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1704cda31dfca8c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1704cda31dfca8c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1704cda31dfca8c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1704cda31dfca8c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1704cda31dfca8c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1704cda31dfca8c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1704cda31dfca8c6)]
    fn rust_1704cda31dfca8c6(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1704cda31dfca8c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1704cda31dfca8c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1704CDA31DFCA8C6,
        GROUP_NAME,
        "count_rust_x06_x06_x08_x2b_1704cda31dfca8c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1704cda31dfca8c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1704cda31dfca8c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1704cda31dfca8c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1704cda31dfca8c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1704cda31dfca8c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1704cda31dfca8c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1704cda31dfca8c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1704cda31dfca8c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1704cda31dfca8c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1704cda31dfca8c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1704cda31dfca8c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1704cda31dfca8c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1704cda31dfca8c6)]
    fn reference_1704cda31dfca8c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1704cda31dfca8c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ca99a1d832d48dae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CA99A1D832D48DAE,
        GROUP_NAME,
        "count_rust_p_cc_x7f_ca99a1d832d48dae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ca99a1d832d48dae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ca99a1d832d48dae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ca99a1d832d48dae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ca99a1d832d48dae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ca99a1d832d48dae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ca99a1d832d48dae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ca99a1d832d48dae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ca99a1d832d48dae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ca99a1d832d48dae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ca99a1d832d48dae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ca99a1d832d48dae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ca99a1d832d48dae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ca99a1d832d48dae)]
    fn rust_ca99a1d832d48dae(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ca99a1d832d48dae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca99a1d832d48dae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA99A1D832D48DAE,
        GROUP_NAME,
        "count_rust_p_cc_x7f_ca99a1d832d48dae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca99a1d832d48dae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca99a1d832d48dae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca99a1d832d48dae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca99a1d832d48dae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca99a1d832d48dae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca99a1d832d48dae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca99a1d832d48dae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca99a1d832d48dae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca99a1d832d48dae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca99a1d832d48dae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca99a1d832d48dae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca99a1d832d48dae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca99a1d832d48dae)]
    fn reference_ca99a1d832d48dae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca99a1d832d48dae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e0a044cd4d2debdb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E0A044CD4D2DEBDB,
        GROUP_NAME,
        "count_rust_a_za_z0_9_e0a044cd4d2debdb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e0a044cd4d2debdb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e0a044cd4d2debdb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e0a044cd4d2debdb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e0a044cd4d2debdb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e0a044cd4d2debdb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e0a044cd4d2debdb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e0a044cd4d2debdb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e0a044cd4d2debdb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e0a044cd4d2debdb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e0a044cd4d2debdb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e0a044cd4d2debdb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e0a044cd4d2debdb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e0a044cd4d2debdb)]
    fn rust_e0a044cd4d2debdb(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e0a044cd4d2debdb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0a044cd4d2debdb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0A044CD4D2DEBDB,
        GROUP_NAME,
        "count_rust_a_za_z0_9_e0a044cd4d2debdb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0a044cd4d2debdb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0a044cd4d2debdb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0a044cd4d2debdb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0a044cd4d2debdb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0a044cd4d2debdb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0a044cd4d2debdb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0a044cd4d2debdb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0a044cd4d2debdb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0a044cd4d2debdb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0a044cd4d2debdb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0a044cd4d2debdb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0a044cd4d2debdb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0a044cd4d2debdb)]
    fn reference_e0a044cd4d2debdb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0a044cd4d2debdb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9ad4e7a11ab8f557(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9AD4E7A11AB8F557,
        GROUP_NAME,
        "count_pcre_pattern_9ad4e7a11ab8f557"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9ad4e7a11ab8f557)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9ad4e7a11ab8f557)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9ad4e7a11ab8f557)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9ad4e7a11ab8f557)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9ad4e7a11ab8f557)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9ad4e7a11ab8f557)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9ad4e7a11ab8f557)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9ad4e7a11ab8f557)]
    #[bench::space_run(args = (8usize), setup = setup_native_9ad4e7a11ab8f557)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9ad4e7a11ab8f557)]
    #[bench::alternating(args = (10usize), setup = setup_native_9ad4e7a11ab8f557)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9ad4e7a11ab8f557)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9ad4e7a11ab8f557)]
    fn native_9ad4e7a11ab8f557(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9ad4e7a11ab8f557"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9ad4e7a11ab8f557(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9AD4E7A11AB8F557,
        GROUP_NAME,
        "count_rust_pattern_9ad4e7a11ab8f557"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9ad4e7a11ab8f557)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9ad4e7a11ab8f557)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9ad4e7a11ab8f557)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9ad4e7a11ab8f557)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9ad4e7a11ab8f557)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9ad4e7a11ab8f557)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9ad4e7a11ab8f557)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9ad4e7a11ab8f557)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9ad4e7a11ab8f557)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9ad4e7a11ab8f557)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9ad4e7a11ab8f557)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9ad4e7a11ab8f557)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9ad4e7a11ab8f557)]
    fn rust_9ad4e7a11ab8f557(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9ad4e7a11ab8f557"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9ad4e7a11ab8f557(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9AD4E7A11AB8F557,
        GROUP_NAME,
        "count_rust_pattern_9ad4e7a11ab8f557"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9ad4e7a11ab8f557)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9ad4e7a11ab8f557)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9ad4e7a11ab8f557)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9ad4e7a11ab8f557)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9ad4e7a11ab8f557)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9ad4e7a11ab8f557)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9ad4e7a11ab8f557)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9ad4e7a11ab8f557)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9ad4e7a11ab8f557)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9ad4e7a11ab8f557)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9ad4e7a11ab8f557)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9ad4e7a11ab8f557)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9ad4e7a11ab8f557)]
    fn reference_9ad4e7a11ab8f557(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9ad4e7a11ab8f557"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d2720e1f9bdaff02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D2720E1F9BDAFF02,
        GROUP_NAME,
        "count_rust_pattern_d2720e1f9bdaff02"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d2720e1f9bdaff02)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d2720e1f9bdaff02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d2720e1f9bdaff02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d2720e1f9bdaff02)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d2720e1f9bdaff02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d2720e1f9bdaff02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d2720e1f9bdaff02)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d2720e1f9bdaff02)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d2720e1f9bdaff02)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d2720e1f9bdaff02)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d2720e1f9bdaff02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d2720e1f9bdaff02)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d2720e1f9bdaff02)]
    fn rust_d2720e1f9bdaff02(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d2720e1f9bdaff02"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d2720e1f9bdaff02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D2720E1F9BDAFF02,
        GROUP_NAME,
        "count_rust_pattern_d2720e1f9bdaff02"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d2720e1f9bdaff02)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d2720e1f9bdaff02)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d2720e1f9bdaff02)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d2720e1f9bdaff02)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d2720e1f9bdaff02)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d2720e1f9bdaff02)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d2720e1f9bdaff02)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d2720e1f9bdaff02)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d2720e1f9bdaff02)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d2720e1f9bdaff02)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d2720e1f9bdaff02)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d2720e1f9bdaff02)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d2720e1f9bdaff02)]
    fn reference_d2720e1f9bdaff02(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d2720e1f9bdaff02"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4d349cde220e006a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4D349CDE220E006A,
        GROUP_NAME,
        "count_rust_w_w_w_w_4d349cde220e006a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4d349cde220e006a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4d349cde220e006a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4d349cde220e006a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4d349cde220e006a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4d349cde220e006a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4d349cde220e006a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4d349cde220e006a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4d349cde220e006a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4d349cde220e006a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4d349cde220e006a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4d349cde220e006a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4d349cde220e006a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4d349cde220e006a)]
    fn rust_4d349cde220e006a(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4d349cde220e006a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4d349cde220e006a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4D349CDE220E006A,
        GROUP_NAME,
        "count_rust_w_w_w_w_4d349cde220e006a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4d349cde220e006a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4d349cde220e006a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4d349cde220e006a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4d349cde220e006a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4d349cde220e006a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4d349cde220e006a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4d349cde220e006a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4d349cde220e006a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4d349cde220e006a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4d349cde220e006a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4d349cde220e006a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4d349cde220e006a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4d349cde220e006a)]
    fn reference_4d349cde220e006a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4d349cde220e006a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6e144af9e3829ba0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6E144AF9E3829BA0,
        GROUP_NAME,
        "count_pcre_pattern_6e144af9e3829ba0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6e144af9e3829ba0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6e144af9e3829ba0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6e144af9e3829ba0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6e144af9e3829ba0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6e144af9e3829ba0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6e144af9e3829ba0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6e144af9e3829ba0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6e144af9e3829ba0)]
    #[bench::space_run(args = (8usize), setup = setup_native_6e144af9e3829ba0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6e144af9e3829ba0)]
    #[bench::alternating(args = (10usize), setup = setup_native_6e144af9e3829ba0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6e144af9e3829ba0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6e144af9e3829ba0)]
    fn native_6e144af9e3829ba0(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6e144af9e3829ba0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6e144af9e3829ba0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6E144AF9E3829BA0,
        GROUP_NAME,
        "count_rust_pattern_6e144af9e3829ba0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6e144af9e3829ba0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6e144af9e3829ba0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6e144af9e3829ba0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6e144af9e3829ba0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6e144af9e3829ba0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6e144af9e3829ba0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6e144af9e3829ba0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6e144af9e3829ba0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6e144af9e3829ba0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6e144af9e3829ba0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6e144af9e3829ba0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6e144af9e3829ba0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6e144af9e3829ba0)]
    fn rust_6e144af9e3829ba0(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6e144af9e3829ba0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6e144af9e3829ba0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6E144AF9E3829BA0,
        GROUP_NAME,
        "count_rust_pattern_6e144af9e3829ba0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6e144af9e3829ba0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6e144af9e3829ba0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6e144af9e3829ba0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6e144af9e3829ba0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6e144af9e3829ba0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6e144af9e3829ba0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6e144af9e3829ba0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6e144af9e3829ba0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6e144af9e3829ba0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6e144af9e3829ba0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6e144af9e3829ba0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6e144af9e3829ba0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6e144af9e3829ba0)]
    fn reference_6e144af9e3829ba0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6e144af9e3829ba0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c46dcf3092ead08b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C46DCF3092EAD08B, GROUP_NAME, "count_rust_s_s_s_c46dcf3092ead08b")]
    #[bench::empty(args = (0usize), setup = setup_rust_c46dcf3092ead08b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c46dcf3092ead08b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c46dcf3092ead08b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c46dcf3092ead08b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c46dcf3092ead08b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c46dcf3092ead08b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c46dcf3092ead08b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c46dcf3092ead08b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c46dcf3092ead08b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c46dcf3092ead08b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c46dcf3092ead08b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c46dcf3092ead08b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c46dcf3092ead08b)]
    fn rust_c46dcf3092ead08b(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c46dcf3092ead08b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c46dcf3092ead08b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C46DCF3092EAD08B,
        GROUP_NAME,
        "count_rust_s_s_s_c46dcf3092ead08b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c46dcf3092ead08b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c46dcf3092ead08b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c46dcf3092ead08b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c46dcf3092ead08b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c46dcf3092ead08b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c46dcf3092ead08b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c46dcf3092ead08b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c46dcf3092ead08b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c46dcf3092ead08b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c46dcf3092ead08b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c46dcf3092ead08b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c46dcf3092ead08b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c46dcf3092ead08b)]
    fn reference_c46dcf3092ead08b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c46dcf3092ead08b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_231756373b247842(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_231756373B247842,
        GROUP_NAME,
        "count_pcre_chrw_d_1_3_231756373b247842"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_231756373b247842)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_231756373b247842)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_231756373b247842)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_231756373b247842)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_231756373b247842)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_231756373b247842)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_231756373b247842)]
    #[bench::zero_run(args = (7usize), setup = setup_native_231756373b247842)]
    #[bench::space_run(args = (8usize), setup = setup_native_231756373b247842)]
    #[bench::newline_run(args = (9usize), setup = setup_native_231756373b247842)]
    #[bench::alternating(args = (10usize), setup = setup_native_231756373b247842)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_231756373b247842)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_231756373b247842)]
    fn native_231756373b247842(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_231756373b247842"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_231756373b247842(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_231756373B247842,
        GROUP_NAME,
        "count_rust_chrw_d_1_3_231756373b247842"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_231756373b247842)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_231756373b247842)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_231756373b247842)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_231756373b247842)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_231756373b247842)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_231756373b247842)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_231756373b247842)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_231756373b247842)]
    #[bench::space_run(args = (8usize), setup = setup_rust_231756373b247842)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_231756373b247842)]
    #[bench::alternating(args = (10usize), setup = setup_rust_231756373b247842)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_231756373b247842)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_231756373b247842)]
    fn rust_231756373b247842(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_231756373b247842"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_231756373b247842(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_231756373B247842,
        GROUP_NAME,
        "count_rust_chrw_d_1_3_231756373b247842"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_231756373b247842)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_231756373b247842)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_231756373b247842)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_231756373b247842)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_231756373b247842)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_231756373b247842)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_231756373b247842)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_231756373b247842)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_231756373b247842)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_231756373b247842)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_231756373b247842)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_231756373b247842)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_231756373b247842)]
    fn reference_231756373b247842(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_231756373b247842"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0ca6300f3bf1a208(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0CA6300F3BF1A208,
        GROUP_NAME,
        "count_rust_xc7_x45_5_20_0ca6300f3bf1a208"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0ca6300f3bf1a208)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0ca6300f3bf1a208)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0ca6300f3bf1a208)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0ca6300f3bf1a208)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0ca6300f3bf1a208)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0ca6300f3bf1a208)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0ca6300f3bf1a208)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0ca6300f3bf1a208)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0ca6300f3bf1a208)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0ca6300f3bf1a208)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0ca6300f3bf1a208)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0ca6300f3bf1a208)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0ca6300f3bf1a208)]
    fn rust_0ca6300f3bf1a208(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0ca6300f3bf1a208"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0ca6300f3bf1a208(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0CA6300F3BF1A208,
        GROUP_NAME,
        "count_rust_xc7_x45_5_20_0ca6300f3bf1a208"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0ca6300f3bf1a208)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0ca6300f3bf1a208)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0ca6300f3bf1a208)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0ca6300f3bf1a208)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0ca6300f3bf1a208)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0ca6300f3bf1a208)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0ca6300f3bf1a208)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0ca6300f3bf1a208)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0ca6300f3bf1a208)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0ca6300f3bf1a208)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0ca6300f3bf1a208)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0ca6300f3bf1a208)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0ca6300f3bf1a208)]
    fn reference_0ca6300f3bf1a208(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0ca6300f3bf1a208"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_263e953dd01d472d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_263E953DD01D472D,
        GROUP_NAME,
        "count_rust_xc6_x45_2_25_263e953dd01d472d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_263e953dd01d472d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_263e953dd01d472d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_263e953dd01d472d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_263e953dd01d472d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_263e953dd01d472d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_263e953dd01d472d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_263e953dd01d472d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_263e953dd01d472d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_263e953dd01d472d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_263e953dd01d472d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_263e953dd01d472d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_263e953dd01d472d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_263e953dd01d472d)]
    fn rust_263e953dd01d472d(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_263e953dd01d472d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_263e953dd01d472d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_263E953DD01D472D,
        GROUP_NAME,
        "count_rust_xc6_x45_2_25_263e953dd01d472d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_263e953dd01d472d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_263e953dd01d472d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_263e953dd01d472d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_263e953dd01d472d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_263e953dd01d472d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_263e953dd01d472d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_263e953dd01d472d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_263e953dd01d472d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_263e953dd01d472d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_263e953dd01d472d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_263e953dd01d472d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_263e953dd01d472d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_263e953dd01d472d)]
    fn reference_263e953dd01d472d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_263e953dd01d472d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7410c82356536828(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7410C82356536828,
        GROUP_NAME,
        "count_rust_xc6_x85_5_25_7410c82356536828"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7410c82356536828)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7410c82356536828)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7410c82356536828)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7410c82356536828)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7410c82356536828)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7410c82356536828)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7410c82356536828)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7410c82356536828)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7410c82356536828)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7410c82356536828)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7410c82356536828)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7410c82356536828)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7410c82356536828)]
    fn rust_7410c82356536828(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7410c82356536828"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7410c82356536828(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7410C82356536828,
        GROUP_NAME,
        "count_rust_xc6_x85_5_25_7410c82356536828"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7410c82356536828)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7410c82356536828)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7410c82356536828)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7410c82356536828)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7410c82356536828)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7410c82356536828)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7410c82356536828)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7410c82356536828)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7410c82356536828)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7410c82356536828)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7410c82356536828)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7410c82356536828)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7410c82356536828)]
    fn reference_7410c82356536828(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7410c82356536828"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_accd21675f4dfe9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ACCD21675F4DFE9F,
        GROUP_NAME,
        "count_rust_xc6_x84_x24_5_accd21675f4dfe9f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_accd21675f4dfe9f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_accd21675f4dfe9f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_accd21675f4dfe9f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_accd21675f4dfe9f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_accd21675f4dfe9f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_accd21675f4dfe9f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_accd21675f4dfe9f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_accd21675f4dfe9f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_accd21675f4dfe9f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_accd21675f4dfe9f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_accd21675f4dfe9f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_accd21675f4dfe9f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_accd21675f4dfe9f)]
    fn rust_accd21675f4dfe9f(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_accd21675f4dfe9f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_accd21675f4dfe9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ACCD21675F4DFE9F,
        GROUP_NAME,
        "count_rust_xc6_x84_x24_5_accd21675f4dfe9f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_accd21675f4dfe9f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_accd21675f4dfe9f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_accd21675f4dfe9f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_accd21675f4dfe9f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_accd21675f4dfe9f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_accd21675f4dfe9f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_accd21675f4dfe9f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_accd21675f4dfe9f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_accd21675f4dfe9f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_accd21675f4dfe9f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_accd21675f4dfe9f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_accd21675f4dfe9f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_accd21675f4dfe9f)]
    fn reference_accd21675f4dfe9f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_accd21675f4dfe9f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e70e243e928d811e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E70E243E928D811E,
        GROUP_NAME,
        "count_rust_xc6_x44_x24_2_e70e243e928d811e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e70e243e928d811e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e70e243e928d811e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e70e243e928d811e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e70e243e928d811e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e70e243e928d811e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e70e243e928d811e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e70e243e928d811e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e70e243e928d811e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e70e243e928d811e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e70e243e928d811e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e70e243e928d811e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e70e243e928d811e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e70e243e928d811e)]
    fn rust_e70e243e928d811e(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e70e243e928d811e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e70e243e928d811e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E70E243E928D811E,
        GROUP_NAME,
        "count_rust_xc6_x44_x24_2_e70e243e928d811e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e70e243e928d811e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e70e243e928d811e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e70e243e928d811e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e70e243e928d811e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e70e243e928d811e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e70e243e928d811e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e70e243e928d811e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e70e243e928d811e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e70e243e928d811e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e70e243e928d811e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e70e243e928d811e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e70e243e928d811e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e70e243e928d811e)]
    fn reference_e70e243e928d811e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e70e243e928d811e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_78440d55af05b842(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_78440D55AF05B842,
        GROUP_NAME,
        "count_rust_a_za_z_d_78440d55af05b842"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_78440d55af05b842)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_78440d55af05b842)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_78440d55af05b842)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_78440d55af05b842)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_78440d55af05b842)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_78440d55af05b842)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_78440d55af05b842)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_78440d55af05b842)]
    #[bench::space_run(args = (8usize), setup = setup_rust_78440d55af05b842)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_78440d55af05b842)]
    #[bench::alternating(args = (10usize), setup = setup_rust_78440d55af05b842)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_78440d55af05b842)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_78440d55af05b842)]
    fn rust_78440d55af05b842(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_78440d55af05b842"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_78440d55af05b842(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_78440D55AF05B842,
        GROUP_NAME,
        "count_rust_a_za_z_d_78440d55af05b842"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_78440d55af05b842)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_78440d55af05b842)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_78440d55af05b842)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_78440d55af05b842)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_78440d55af05b842)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_78440d55af05b842)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_78440d55af05b842)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_78440d55af05b842)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_78440d55af05b842)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_78440d55af05b842)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_78440d55af05b842)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_78440d55af05b842)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_78440d55af05b842)]
    fn reference_78440d55af05b842(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_78440d55af05b842"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fd5159eaa0336361(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FD5159EAA0336361, GROUP_NAME, "count_rust_s_fd5159eaa0336361")]
    #[bench::empty(args = (0usize), setup = setup_rust_fd5159eaa0336361)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fd5159eaa0336361)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fd5159eaa0336361)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fd5159eaa0336361)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fd5159eaa0336361)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fd5159eaa0336361)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fd5159eaa0336361)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fd5159eaa0336361)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fd5159eaa0336361)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fd5159eaa0336361)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fd5159eaa0336361)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fd5159eaa0336361)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fd5159eaa0336361)]
    fn rust_fd5159eaa0336361(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fd5159eaa0336361"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fd5159eaa0336361(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FD5159EAA0336361,
        GROUP_NAME,
        "count_rust_s_fd5159eaa0336361"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fd5159eaa0336361)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fd5159eaa0336361)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fd5159eaa0336361)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fd5159eaa0336361)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fd5159eaa0336361)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fd5159eaa0336361)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fd5159eaa0336361)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fd5159eaa0336361)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fd5159eaa0336361)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fd5159eaa0336361)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fd5159eaa0336361)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fd5159eaa0336361)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fd5159eaa0336361)]
    fn reference_fd5159eaa0336361(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fd5159eaa0336361"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4def7ca5ffd2b30b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4DEF7CA5FFD2B30B,
        GROUP_NAME,
        "count_rust_0_d_d_1_4def7ca5ffd2b30b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4def7ca5ffd2b30b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4def7ca5ffd2b30b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4def7ca5ffd2b30b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4def7ca5ffd2b30b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4def7ca5ffd2b30b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4def7ca5ffd2b30b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4def7ca5ffd2b30b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4def7ca5ffd2b30b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4def7ca5ffd2b30b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4def7ca5ffd2b30b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4def7ca5ffd2b30b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4def7ca5ffd2b30b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4def7ca5ffd2b30b)]
    fn rust_4def7ca5ffd2b30b(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4def7ca5ffd2b30b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4def7ca5ffd2b30b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4DEF7CA5FFD2B30B,
        GROUP_NAME,
        "count_rust_0_d_d_1_4def7ca5ffd2b30b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4def7ca5ffd2b30b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4def7ca5ffd2b30b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4def7ca5ffd2b30b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4def7ca5ffd2b30b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4def7ca5ffd2b30b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4def7ca5ffd2b30b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4def7ca5ffd2b30b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4def7ca5ffd2b30b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4def7ca5ffd2b30b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4def7ca5ffd2b30b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4def7ca5ffd2b30b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4def7ca5ffd2b30b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4def7ca5ffd2b30b)]
    fn reference_4def7ca5ffd2b30b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4def7ca5ffd2b30b"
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
                criterion::BenchmarkId::new(RUST_4137F5A254FA8DDD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4137f5a254fa8ddd(regime);
                    bencher.iter(|| rust_4137f5a254fa8ddd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4137F5A254FA8DDD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4137f5a254fa8ddd(regime);
                    bencher.iter(|| reference_4137f5a254fa8ddd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_456F9361AD392E51.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_456f9361ad392e51(regime);
                    bencher.iter(|| rust_456f9361ad392e51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_456F9361AD392E51.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_456f9361ad392e51(regime);
                    bencher.iter(|| reference_456f9361ad392e51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8695E05CA95ED914.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8695e05ca95ed914(regime);
                    bencher.iter(|| native_8695e05ca95ed914(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8695E05CA95ED914.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8695e05ca95ed914(regime);
                    bencher.iter(|| rust_8695e05ca95ed914(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8695E05CA95ED914.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8695e05ca95ed914(regime);
                    bencher.iter(|| reference_8695e05ca95ed914(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_682DD89A7E1E62B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_682dd89a7e1e62b4(regime);
                    bencher.iter(|| native_682dd89a7e1e62b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_682DD89A7E1E62B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_682dd89a7e1e62b4(regime);
                    bencher.iter(|| rust_682dd89a7e1e62b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_682DD89A7E1E62B4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_682dd89a7e1e62b4(regime);
                    bencher.iter(|| reference_682dd89a7e1e62b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_19104A1020189751.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_19104a1020189751(regime);
                    bencher.iter(|| rust_19104a1020189751(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_19104A1020189751.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_19104a1020189751(regime);
                    bencher.iter(|| reference_19104a1020189751(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7128CFB58B7BD96C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7128cfb58b7bd96c(regime);
                    bencher.iter(|| native_7128cfb58b7bd96c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7128CFB58B7BD96C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7128cfb58b7bd96c(regime);
                    bencher.iter(|| rust_7128cfb58b7bd96c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7128CFB58B7BD96C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7128cfb58b7bd96c(regime);
                    bencher.iter(|| reference_7128cfb58b7bd96c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B124E5386B99EFB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b124e5386b99efb5(regime);
                    bencher.iter(|| native_b124e5386b99efb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B124E5386B99EFB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b124e5386b99efb5(regime);
                    bencher.iter(|| rust_b124e5386b99efb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B124E5386B99EFB5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b124e5386b99efb5(regime);
                    bencher.iter(|| reference_b124e5386b99efb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D0948D779FC4C89F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d0948d779fc4c89f(regime);
                    bencher.iter(|| native_d0948d779fc4c89f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D0948D779FC4C89F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d0948d779fc4c89f(regime);
                    bencher.iter(|| rust_d0948d779fc4c89f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D0948D779FC4C89F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d0948d779fc4c89f(regime);
                    bencher.iter(|| reference_d0948d779fc4c89f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1A6A99847C7B00FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1a6a99847c7b00ff(regime);
                    bencher.iter(|| native_1a6a99847c7b00ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1A6A99847C7B00FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1a6a99847c7b00ff(regime);
                    bencher.iter(|| rust_1a6a99847c7b00ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1A6A99847C7B00FF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1a6a99847c7b00ff(regime);
                    bencher.iter(|| reference_1a6a99847c7b00ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1704CDA31DFCA8C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1704cda31dfca8c6(regime);
                    bencher.iter(|| rust_1704cda31dfca8c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1704CDA31DFCA8C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1704cda31dfca8c6(regime);
                    bencher.iter(|| reference_1704cda31dfca8c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CA99A1D832D48DAE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ca99a1d832d48dae(regime);
                    bencher.iter(|| rust_ca99a1d832d48dae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA99A1D832D48DAE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca99a1d832d48dae(regime);
                    bencher.iter(|| reference_ca99a1d832d48dae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E0A044CD4D2DEBDB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e0a044cd4d2debdb(regime);
                    bencher.iter(|| rust_e0a044cd4d2debdb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0A044CD4D2DEBDB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0a044cd4d2debdb(regime);
                    bencher.iter(|| reference_e0a044cd4d2debdb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9AD4E7A11AB8F557.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9ad4e7a11ab8f557(regime);
                    bencher.iter(|| native_9ad4e7a11ab8f557(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9AD4E7A11AB8F557.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9ad4e7a11ab8f557(regime);
                    bencher.iter(|| rust_9ad4e7a11ab8f557(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9AD4E7A11AB8F557.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9ad4e7a11ab8f557(regime);
                    bencher.iter(|| reference_9ad4e7a11ab8f557(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D2720E1F9BDAFF02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d2720e1f9bdaff02(regime);
                    bencher.iter(|| rust_d2720e1f9bdaff02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D2720E1F9BDAFF02.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d2720e1f9bdaff02(regime);
                    bencher.iter(|| reference_d2720e1f9bdaff02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4D349CDE220E006A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4d349cde220e006a(regime);
                    bencher.iter(|| rust_4d349cde220e006a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4D349CDE220E006A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4d349cde220e006a(regime);
                    bencher.iter(|| reference_4d349cde220e006a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6E144AF9E3829BA0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6e144af9e3829ba0(regime);
                    bencher.iter(|| native_6e144af9e3829ba0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6E144AF9E3829BA0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6e144af9e3829ba0(regime);
                    bencher.iter(|| rust_6e144af9e3829ba0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6E144AF9E3829BA0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6e144af9e3829ba0(regime);
                    bencher.iter(|| reference_6e144af9e3829ba0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C46DCF3092EAD08B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c46dcf3092ead08b(regime);
                    bencher.iter(|| rust_c46dcf3092ead08b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C46DCF3092EAD08B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c46dcf3092ead08b(regime);
                    bencher.iter(|| reference_c46dcf3092ead08b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_231756373B247842.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_231756373b247842(regime);
                    bencher.iter(|| native_231756373b247842(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_231756373B247842.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_231756373b247842(regime);
                    bencher.iter(|| rust_231756373b247842(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_231756373B247842.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_231756373b247842(regime);
                    bencher.iter(|| reference_231756373b247842(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0CA6300F3BF1A208.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0ca6300f3bf1a208(regime);
                    bencher.iter(|| rust_0ca6300f3bf1a208(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0CA6300F3BF1A208.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0ca6300f3bf1a208(regime);
                    bencher.iter(|| reference_0ca6300f3bf1a208(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_263E953DD01D472D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_263e953dd01d472d(regime);
                    bencher.iter(|| rust_263e953dd01d472d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_263E953DD01D472D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_263e953dd01d472d(regime);
                    bencher.iter(|| reference_263e953dd01d472d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7410C82356536828.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7410c82356536828(regime);
                    bencher.iter(|| rust_7410c82356536828(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7410C82356536828.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7410c82356536828(regime);
                    bencher.iter(|| reference_7410c82356536828(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ACCD21675F4DFE9F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_accd21675f4dfe9f(regime);
                    bencher.iter(|| rust_accd21675f4dfe9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ACCD21675F4DFE9F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_accd21675f4dfe9f(regime);
                    bencher.iter(|| reference_accd21675f4dfe9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E70E243E928D811E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e70e243e928d811e(regime);
                    bencher.iter(|| rust_e70e243e928d811e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E70E243E928D811E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e70e243e928d811e(regime);
                    bencher.iter(|| reference_e70e243e928d811e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_78440D55AF05B842.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_78440d55af05b842(regime);
                    bencher.iter(|| rust_78440d55af05b842(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_78440D55AF05B842.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_78440d55af05b842(regime);
                    bencher.iter(|| reference_78440d55af05b842(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FD5159EAA0336361.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fd5159eaa0336361(regime);
                    bencher.iter(|| rust_fd5159eaa0336361(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FD5159EAA0336361.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fd5159eaa0336361(regime);
                    bencher.iter(|| reference_fd5159eaa0336361(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4DEF7CA5FFD2B30B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4def7ca5ffd2b30b(regime);
                    bencher.iter(|| rust_4def7ca5ffd2b30b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4DEF7CA5FFD2B30B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4def7ca5ffd2b30b(regime);
                    bencher.iter(|| reference_4def7ca5ffd2b30b(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_4137F5A254FA8DDD , REFERENCE_4137F5A254FA8DDD , RUST_456F9361AD392E51 , REFERENCE_456F9361AD392E51 , NATIVE_8695E05CA95ED914 , RUST_8695E05CA95ED914 , REFERENCE_8695E05CA95ED914 , NATIVE_682DD89A7E1E62B4 , RUST_682DD89A7E1E62B4 , REFERENCE_682DD89A7E1E62B4 , RUST_19104A1020189751 , REFERENCE_19104A1020189751 , NATIVE_7128CFB58B7BD96C , RUST_7128CFB58B7BD96C , REFERENCE_7128CFB58B7BD96C , NATIVE_B124E5386B99EFB5 , RUST_B124E5386B99EFB5 , REFERENCE_B124E5386B99EFB5 , NATIVE_D0948D779FC4C89F , RUST_D0948D779FC4C89F , REFERENCE_D0948D779FC4C89F , NATIVE_1A6A99847C7B00FF , RUST_1A6A99847C7B00FF , REFERENCE_1A6A99847C7B00FF , RUST_1704CDA31DFCA8C6 , REFERENCE_1704CDA31DFCA8C6 , RUST_CA99A1D832D48DAE , REFERENCE_CA99A1D832D48DAE , RUST_E0A044CD4D2DEBDB , REFERENCE_E0A044CD4D2DEBDB , NATIVE_9AD4E7A11AB8F557 , RUST_9AD4E7A11AB8F557 , REFERENCE_9AD4E7A11AB8F557 , RUST_D2720E1F9BDAFF02 , REFERENCE_D2720E1F9BDAFF02 , RUST_4D349CDE220E006A , REFERENCE_4D349CDE220E006A , NATIVE_6E144AF9E3829BA0 , RUST_6E144AF9E3829BA0 , REFERENCE_6E144AF9E3829BA0 , RUST_C46DCF3092EAD08B , REFERENCE_C46DCF3092EAD08B , NATIVE_231756373B247842 , RUST_231756373B247842 , REFERENCE_231756373B247842 , RUST_0CA6300F3BF1A208 , REFERENCE_0CA6300F3BF1A208 , RUST_263E953DD01D472D , REFERENCE_263E953DD01D472D , RUST_7410C82356536828 , REFERENCE_7410C82356536828 , RUST_ACCD21675F4DFE9F , REFERENCE_ACCD21675F4DFE9F , RUST_E70E243E928D811E , REFERENCE_E70E243E928D811E , RUST_78440D55AF05B842 , REFERENCE_78440D55AF05B842 , RUST_FD5159EAA0336361 , REFERENCE_FD5159EAA0336361 , RUST_4DEF7CA5FFD2B30B , REFERENCE_4DEF7CA5FFD2B30B] , } , } ,);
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
