//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_anchored_011";
regexity::regex!(
    Native0,
    "^.*error:(.*) in .* on line ([0-9]+)",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "^.*error:(.*) in .* on line ([0-9]+)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^[^%]*%(?:postname)%", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^[^%]*%(?:postname)%", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^\\s*function", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^\\s*function", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^[\\d+\\-.eE\\s]*\\.", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^[\\d+\\-.eE\\s]*\\.", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\A[^\\(]*datetime", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\A[^\\(]*datetime", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\A[^\\(]*timestamp", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\A[^\\(]*timestamp", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\A[^\\(]*time", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\A[^\\(]*time", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\A[^/]*\\.gemspec\\z", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\A[^/]*\\.gemspec\\z", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\A[^/]*\\.podspec\\z", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\A[^/]*\\.podspec\\z", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\A[^/]*requirements\\.txt\\z", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\A[^/]*requirements\\.txt\\z", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\A[^/]*\\.podspec\\.json\\z", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\A[^/]*\\.podspec\\.json\\z", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^\\s*SELECT\\b", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^\\s*SELECT\\b", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^\\s*require [\"'](.*?)[\"']", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^\\s*require [\"'](.*?)[\"']", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^\\s*=head[1-6]", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^\\s*=head[1-6]", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^\\s*=head[1-6]\\s+(.*)", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^\\s*=head[1-6]\\s+(.*)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^\\s*From:.+?Reply-to:[^\\n]+", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^\\s*From:.+?Reply-to:[^\\n]+", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^[\\s]*USE[[:space:]]+([\\S]+)", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^[\\s]*USE[[:space:]]+([\\S]+)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^\\s*-[0-9A-Fa-f]+", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^\\s*-[0-9A-Fa-f]+", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^\\s*@[A-Za-z()\\._-]+\\s*$", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^\\s*@[A-Za-z()\\._-]+\\s*$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^\\s*#\\s+(?<desc>.+)$", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^\\s*#\\s+(?<desc>.+)$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^\\s*explain\\s+", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^\\s*explain\\s+", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^\\s*select\\s+", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^\\s*select\\s+", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^\\s*MEME\\s+version\\s+(\\S+)", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^\\s*MEME\\s+version\\s+(\\S+)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^\\s*DELETE\\s+FROM\\s+(\\S+)\\s*$",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^\\s*DELETE\\s+FROM\\s+(\\S+)\\s*$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^\\s*false\\s+#\\s*", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^\\s*false\\s+#\\s*", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^\\s*<\\s*(\\w+)", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^\\s*<\\s*(\\w+)", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^\\s*-\\s*(\\w+)", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^\\s*-\\s*(\\w+)", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^\\s*-\\s*(.*)", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^\\s*-\\s*(.*)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "(?s)^\\s*:::\\s*(.*)\\s*:::\\s*$", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "(?s)^\\s*:::\\s*(.*)\\s*:::\\s*$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^\\s*eval \"use version::vxs.*", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^\\s*eval \"use version::vxs.*", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^\\s*AUTO_INCREMENT\\s*", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^\\s*AUTO_INCREMENT\\s*", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^\\s*NOTE:\\s*", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^\\s*NOTE:\\s*", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 10397usize,
        id: "0410d86b5390183a",
        pattern: "^.*error:(.*) in .* on line ([0-9]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/squizlabs/PHP_CodeSniffer/blob/c6c65ca0dc8608ba87631523b97b2f8d5351a854/src/Standards/Generic/Sniffs/PHP/SyntaxSniff.php",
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
        index: 11330usize,
        id: "07e56baab98d2ee7",
        pattern: "^[^%]*%(?:postname)%",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-wp-query.php",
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
        index: 12233usize,
        id: "25cadc27d93a5f56",
        pattern: "^\\s*function",
        engine: "PHP PCRE2",
        url: "https://github.com/octobercms/october/blob/22c0725ad6f2de7bcbf01745decdcd0c67338f62/modules/cms/classes/CodeParser.php",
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
        index: 11247usize,
        id: "813779cfcafce92c",
        pattern: "^[\\d+\\-.eE\\s]*\\.",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/JsonPath/Tokenizer/JsonPathTokenizer.php",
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
        index: 7133usize,
        id: "a117b21c99757fd9",
        pattern: "\\A[^\\(]*datetime",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activerecord/lib/active_record/connection_adapters/abstract_adapter.rb",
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
        index: 7135usize,
        id: "a475d858c7e35844",
        pattern: "\\A[^\\(]*timestamp",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activerecord/lib/active_record/connection_adapters/abstract_adapter.rb",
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
        index: 7134usize,
        id: "b6bb8a020ce8e025",
        pattern: "\\A[^\\(]*time",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activerecord/lib/active_record/connection_adapters/abstract_adapter.rb",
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
        index: 7127usize,
        id: "3ea073e472e6016d",
        pattern: "\\A[^/]*\\.gemspec\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/file_detector.rb",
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
        index: 7129usize,
        id: "8b641b482ed47d45",
        pattern: "\\A[^/]*\\.podspec\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/file_detector.rb",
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
        index: 7130usize,
        id: "b0d2cbcf24037c81",
        pattern: "\\A[^/]*requirements\\.txt\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/file_detector.rb",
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
        index: 7128usize,
        id: "fa9a08b4b3e80391",
        pattern: "\\A[^/]*\\.podspec\\.json\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/file_detector.rb",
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
        index: 12165usize,
        id: "cb03b4b84d3fc350",
        pattern: "^\\s*SELECT\\b",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/DB/Oracle.pm",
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
        index: 12244usize,
        id: "9c6c93d222a21463",
        pattern: "^\\s*require [\"'](.*?)[\"']",
        engine: "Ruby Onigmo",
        url: "https://github.com/fastlane/fastlane/blob/75b41e14dca1064b9dd1f626f6ab99f1dfa918a7/fastlane/lib/fastlane/fast_file.rb",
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
        index: 12146usize,
        id: "74b7bc71b3c5510b",
        pattern: "^\\s*=head[1-6]",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/installhtml",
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
        index: 12147usize,
        id: "dc67cee80dead3bc",
        pattern: "^\\s*=head[1-6]\\s+(.*)",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/installhtml",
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
        index: 12157usize,
        id: "aaf92a391cf7b2e3",
        pattern: "^\\s*From:.+?Reply-to:[^\\n]+",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/Migrate/Gnats.pm",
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
        index: 11273usize,
        id: "72590bc8446a553f",
        pattern: "^[\\s]*USE[[:space:]]+([\\S]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Import/Import.php",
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
        index: 12127usize,
        id: "22a73f9633e1551c",
        pattern: "^\\s*-[0-9A-Fa-f]+",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/CVE-2017-13089/cve-2017-13089.rules",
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
        index: 12151usize,
        id: "297dbfaa4a7c372d",
        pattern: "^\\s*@[A-Za-z()\\._-]+\\s*$",
        engine: "PHP PCRE2",
        url: "https://github.com/squizlabs/PHP_CodeSniffer/blob/c6c65ca0dc8608ba87631523b97b2f8d5351a854/src/Standards/Squiz/Sniffs/PHP/CommentedOutCodeSniff.php",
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
        index: 12027usize,
        id: "dd3cc5443ef7fb6d",
        pattern: "^\\s*#\\s+(?<desc>.+)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/bundle/remover.rb",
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
        index: 12228usize,
        id: "95f23ae0cf408925",
        pattern: "^\\s*explain\\s+",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/tools/profiling/Db.php",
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
        index: 12245usize,
        id: "a7837d199dcabd28",
        pattern: "^\\s*select\\s+",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/tools/profiling/Db.php",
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
        index: 12159usize,
        id: "7c5e66cf10bb1287",
        pattern: "^\\s*MEME\\s+version\\s+(\\S+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/AlignIO/meme.pm",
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
        index: 12155usize,
        id: "7223faab81b19165",
        pattern: "^\\s*DELETE\\s+FROM\\s+(\\S+)\\s*$",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/database/drivers/mysql/mysql_driver.php",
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
        index: 12231usize,
        id: "65223efca8e295eb",
        pattern: "^\\s*false\\s+#\\s*",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/plugins/managesieve/lib/Roundcube/rcube_sieve_script.php",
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
        index: 12142usize,
        id: "2cd3bd6deb371130",
        pattern: "^\\s*<\\s*(\\w+)",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Translate.php",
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
        index: 12129usize,
        id: "60c2b2432e9c2947",
        pattern: "^\\s*-\\s*(\\w+)",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/dev_sync.pl",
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
        index: 12128usize,
        id: "4d7e59cf873a5259",
        pattern: "^\\s*-\\s*(.*)",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/dev_sync.pl",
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
        index: 1731usize,
        id: "41b84e21a11ff09d",
        pattern: "(?s)^\\s*:::\\s*(.*)\\s*:::\\s*$",
        engine: "Rust fancy-regex",
        url: "https://github.com/sigoden/aichat/blob/82976d349ad97ac9aae0655ad631dace5e2a6385/src/repl/mod.rs#L191",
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
        index: 12226usize,
        id: "1fbd30964f616e14",
        pattern: "^\\s*eval \"use version::vxs.*",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/maint/upgrade-fatlib.pl",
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
        index: 12153usize,
        id: "b0bed476258afed4",
        pattern: "^\\s*AUTO_INCREMENT\\s*",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Table/Table.php",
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
        index: 12160usize,
        id: "ec469090b69cf999",
        pattern: "^\\s*NOTE:\\s*",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/yard/docstring_parser.rb",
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
    fn setup_native_0410d86b5390183a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0410D86B5390183A,
        GROUP_NAME,
        "count_pcre_error_in_on_line_0410d86b5390183a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0410d86b5390183a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0410d86b5390183a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0410d86b5390183a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0410d86b5390183a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0410d86b5390183a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0410d86b5390183a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0410d86b5390183a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0410d86b5390183a)]
    #[bench::space_run(args = (8usize), setup = setup_native_0410d86b5390183a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0410d86b5390183a)]
    #[bench::alternating(args = (10usize), setup = setup_native_0410d86b5390183a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0410d86b5390183a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0410d86b5390183a)]
    fn native_0410d86b5390183a(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0410d86b5390183a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0410d86b5390183a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0410D86B5390183A,
        GROUP_NAME,
        "count_rust_error_in_on_line_0410d86b5390183a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0410d86b5390183a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0410d86b5390183a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0410d86b5390183a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0410d86b5390183a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0410d86b5390183a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0410d86b5390183a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0410d86b5390183a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0410d86b5390183a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0410d86b5390183a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0410d86b5390183a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0410d86b5390183a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0410d86b5390183a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0410d86b5390183a)]
    fn rust_0410d86b5390183a(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0410d86b5390183a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0410d86b5390183a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0410D86B5390183A,
        GROUP_NAME,
        "count_rust_error_in_on_line_0410d86b5390183a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0410d86b5390183a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0410d86b5390183a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0410d86b5390183a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0410d86b5390183a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0410d86b5390183a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0410d86b5390183a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0410d86b5390183a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0410d86b5390183a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0410d86b5390183a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0410d86b5390183a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0410d86b5390183a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0410d86b5390183a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0410d86b5390183a)]
    fn reference_0410d86b5390183a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0410d86b5390183a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_07e56baab98d2ee7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_07E56BAAB98D2EE7,
        GROUP_NAME,
        "count_rust_postname_07e56baab98d2ee7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_07e56baab98d2ee7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_07e56baab98d2ee7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_07e56baab98d2ee7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_07e56baab98d2ee7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_07e56baab98d2ee7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_07e56baab98d2ee7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_07e56baab98d2ee7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_07e56baab98d2ee7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_07e56baab98d2ee7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_07e56baab98d2ee7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_07e56baab98d2ee7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_07e56baab98d2ee7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_07e56baab98d2ee7)]
    fn rust_07e56baab98d2ee7(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_07e56baab98d2ee7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_07e56baab98d2ee7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_07E56BAAB98D2EE7,
        GROUP_NAME,
        "count_rust_postname_07e56baab98d2ee7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_07e56baab98d2ee7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_07e56baab98d2ee7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_07e56baab98d2ee7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_07e56baab98d2ee7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_07e56baab98d2ee7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_07e56baab98d2ee7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_07e56baab98d2ee7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_07e56baab98d2ee7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_07e56baab98d2ee7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_07e56baab98d2ee7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_07e56baab98d2ee7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_07e56baab98d2ee7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_07e56baab98d2ee7)]
    fn reference_07e56baab98d2ee7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_07e56baab98d2ee7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_25cadc27d93a5f56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_25CADC27D93A5F56,
        GROUP_NAME,
        "count_rust_s_function_25cadc27d93a5f56"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_25cadc27d93a5f56)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_25cadc27d93a5f56)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_25cadc27d93a5f56)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_25cadc27d93a5f56)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_25cadc27d93a5f56)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_25cadc27d93a5f56)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_25cadc27d93a5f56)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_25cadc27d93a5f56)]
    #[bench::space_run(args = (8usize), setup = setup_rust_25cadc27d93a5f56)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_25cadc27d93a5f56)]
    #[bench::alternating(args = (10usize), setup = setup_rust_25cadc27d93a5f56)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_25cadc27d93a5f56)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_25cadc27d93a5f56)]
    fn rust_25cadc27d93a5f56(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_25cadc27d93a5f56"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_25cadc27d93a5f56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_25CADC27D93A5F56,
        GROUP_NAME,
        "count_rust_s_function_25cadc27d93a5f56"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_25cadc27d93a5f56)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_25cadc27d93a5f56)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_25cadc27d93a5f56)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_25cadc27d93a5f56)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_25cadc27d93a5f56)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_25cadc27d93a5f56)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_25cadc27d93a5f56)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_25cadc27d93a5f56)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_25cadc27d93a5f56)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_25cadc27d93a5f56)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_25cadc27d93a5f56)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_25cadc27d93a5f56)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_25cadc27d93a5f56)]
    fn reference_25cadc27d93a5f56(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_25cadc27d93a5f56"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_813779cfcafce92c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_813779CFCAFCE92C,
        GROUP_NAME,
        "count_rust_d_ee_s_813779cfcafce92c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_813779cfcafce92c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_813779cfcafce92c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_813779cfcafce92c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_813779cfcafce92c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_813779cfcafce92c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_813779cfcafce92c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_813779cfcafce92c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_813779cfcafce92c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_813779cfcafce92c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_813779cfcafce92c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_813779cfcafce92c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_813779cfcafce92c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_813779cfcafce92c)]
    fn rust_813779cfcafce92c(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_813779cfcafce92c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_813779cfcafce92c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_813779CFCAFCE92C,
        GROUP_NAME,
        "count_rust_d_ee_s_813779cfcafce92c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_813779cfcafce92c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_813779cfcafce92c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_813779cfcafce92c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_813779cfcafce92c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_813779cfcafce92c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_813779cfcafce92c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_813779cfcafce92c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_813779cfcafce92c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_813779cfcafce92c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_813779cfcafce92c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_813779cfcafce92c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_813779cfcafce92c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_813779cfcafce92c)]
    fn reference_813779cfcafce92c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_813779cfcafce92c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a117b21c99757fd9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A117B21C99757FD9,
        GROUP_NAME,
        "count_rust_a_datetime_a117b21c99757fd9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a117b21c99757fd9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a117b21c99757fd9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a117b21c99757fd9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a117b21c99757fd9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a117b21c99757fd9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a117b21c99757fd9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a117b21c99757fd9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a117b21c99757fd9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a117b21c99757fd9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a117b21c99757fd9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a117b21c99757fd9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a117b21c99757fd9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a117b21c99757fd9)]
    fn rust_a117b21c99757fd9(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a117b21c99757fd9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a117b21c99757fd9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A117B21C99757FD9,
        GROUP_NAME,
        "count_rust_a_datetime_a117b21c99757fd9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a117b21c99757fd9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a117b21c99757fd9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a117b21c99757fd9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a117b21c99757fd9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a117b21c99757fd9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a117b21c99757fd9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a117b21c99757fd9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a117b21c99757fd9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a117b21c99757fd9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a117b21c99757fd9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a117b21c99757fd9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a117b21c99757fd9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a117b21c99757fd9)]
    fn reference_a117b21c99757fd9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a117b21c99757fd9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a475d858c7e35844(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A475D858C7E35844,
        GROUP_NAME,
        "count_rust_a_timestamp_a475d858c7e35844"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a475d858c7e35844)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a475d858c7e35844)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a475d858c7e35844)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a475d858c7e35844)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a475d858c7e35844)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a475d858c7e35844)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a475d858c7e35844)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a475d858c7e35844)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a475d858c7e35844)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a475d858c7e35844)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a475d858c7e35844)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a475d858c7e35844)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a475d858c7e35844)]
    fn rust_a475d858c7e35844(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a475d858c7e35844"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a475d858c7e35844(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A475D858C7E35844,
        GROUP_NAME,
        "count_rust_a_timestamp_a475d858c7e35844"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a475d858c7e35844)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a475d858c7e35844)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a475d858c7e35844)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a475d858c7e35844)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a475d858c7e35844)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a475d858c7e35844)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a475d858c7e35844)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a475d858c7e35844)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a475d858c7e35844)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a475d858c7e35844)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a475d858c7e35844)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a475d858c7e35844)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a475d858c7e35844)]
    fn reference_a475d858c7e35844(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a475d858c7e35844"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b6bb8a020ce8e025(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B6BB8A020CE8E025,
        GROUP_NAME,
        "count_rust_a_time_b6bb8a020ce8e025"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b6bb8a020ce8e025)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b6bb8a020ce8e025)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b6bb8a020ce8e025)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b6bb8a020ce8e025)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b6bb8a020ce8e025)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b6bb8a020ce8e025)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b6bb8a020ce8e025)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b6bb8a020ce8e025)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b6bb8a020ce8e025)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b6bb8a020ce8e025)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b6bb8a020ce8e025)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b6bb8a020ce8e025)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b6bb8a020ce8e025)]
    fn rust_b6bb8a020ce8e025(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b6bb8a020ce8e025"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b6bb8a020ce8e025(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B6BB8A020CE8E025,
        GROUP_NAME,
        "count_rust_a_time_b6bb8a020ce8e025"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b6bb8a020ce8e025)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b6bb8a020ce8e025)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b6bb8a020ce8e025)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b6bb8a020ce8e025)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b6bb8a020ce8e025)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b6bb8a020ce8e025)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b6bb8a020ce8e025)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b6bb8a020ce8e025)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b6bb8a020ce8e025)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b6bb8a020ce8e025)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b6bb8a020ce8e025)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b6bb8a020ce8e025)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b6bb8a020ce8e025)]
    fn reference_b6bb8a020ce8e025(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b6bb8a020ce8e025"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3ea073e472e6016d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3EA073E472E6016D,
        GROUP_NAME,
        "count_rust_a_gemspec_z_3ea073e472e6016d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3ea073e472e6016d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3ea073e472e6016d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3ea073e472e6016d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3ea073e472e6016d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3ea073e472e6016d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3ea073e472e6016d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3ea073e472e6016d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3ea073e472e6016d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3ea073e472e6016d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3ea073e472e6016d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3ea073e472e6016d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3ea073e472e6016d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3ea073e472e6016d)]
    fn rust_3ea073e472e6016d(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3ea073e472e6016d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3ea073e472e6016d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3EA073E472E6016D,
        GROUP_NAME,
        "count_rust_a_gemspec_z_3ea073e472e6016d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3ea073e472e6016d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3ea073e472e6016d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3ea073e472e6016d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3ea073e472e6016d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3ea073e472e6016d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3ea073e472e6016d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3ea073e472e6016d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3ea073e472e6016d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3ea073e472e6016d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3ea073e472e6016d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3ea073e472e6016d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3ea073e472e6016d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3ea073e472e6016d)]
    fn reference_3ea073e472e6016d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3ea073e472e6016d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8b641b482ed47d45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8B641B482ED47D45,
        GROUP_NAME,
        "count_rust_a_podspec_z_8b641b482ed47d45"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8b641b482ed47d45)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8b641b482ed47d45)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8b641b482ed47d45)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8b641b482ed47d45)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8b641b482ed47d45)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8b641b482ed47d45)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8b641b482ed47d45)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8b641b482ed47d45)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8b641b482ed47d45)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8b641b482ed47d45)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8b641b482ed47d45)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8b641b482ed47d45)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8b641b482ed47d45)]
    fn rust_8b641b482ed47d45(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8b641b482ed47d45"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8b641b482ed47d45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8B641B482ED47D45,
        GROUP_NAME,
        "count_rust_a_podspec_z_8b641b482ed47d45"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8b641b482ed47d45)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8b641b482ed47d45)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8b641b482ed47d45)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8b641b482ed47d45)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8b641b482ed47d45)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8b641b482ed47d45)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8b641b482ed47d45)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8b641b482ed47d45)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8b641b482ed47d45)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8b641b482ed47d45)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8b641b482ed47d45)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8b641b482ed47d45)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8b641b482ed47d45)]
    fn reference_8b641b482ed47d45(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8b641b482ed47d45"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b0d2cbcf24037c81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B0D2CBCF24037C81,
        GROUP_NAME,
        "count_rust_a_requirements_txt_z_b0d2cbcf24037c81"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b0d2cbcf24037c81)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b0d2cbcf24037c81)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b0d2cbcf24037c81)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b0d2cbcf24037c81)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b0d2cbcf24037c81)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b0d2cbcf24037c81)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b0d2cbcf24037c81)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b0d2cbcf24037c81)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b0d2cbcf24037c81)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b0d2cbcf24037c81)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b0d2cbcf24037c81)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b0d2cbcf24037c81)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b0d2cbcf24037c81)]
    fn rust_b0d2cbcf24037c81(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b0d2cbcf24037c81"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b0d2cbcf24037c81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B0D2CBCF24037C81,
        GROUP_NAME,
        "count_rust_a_requirements_txt_z_b0d2cbcf24037c81"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b0d2cbcf24037c81)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b0d2cbcf24037c81)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b0d2cbcf24037c81)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b0d2cbcf24037c81)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b0d2cbcf24037c81)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b0d2cbcf24037c81)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b0d2cbcf24037c81)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b0d2cbcf24037c81)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b0d2cbcf24037c81)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b0d2cbcf24037c81)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b0d2cbcf24037c81)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b0d2cbcf24037c81)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b0d2cbcf24037c81)]
    fn reference_b0d2cbcf24037c81(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b0d2cbcf24037c81"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fa9a08b4b3e80391(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FA9A08B4B3E80391,
        GROUP_NAME,
        "count_rust_a_podspec_json_z_fa9a08b4b3e80391"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fa9a08b4b3e80391)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fa9a08b4b3e80391)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fa9a08b4b3e80391)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fa9a08b4b3e80391)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fa9a08b4b3e80391)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fa9a08b4b3e80391)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fa9a08b4b3e80391)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fa9a08b4b3e80391)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fa9a08b4b3e80391)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fa9a08b4b3e80391)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fa9a08b4b3e80391)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fa9a08b4b3e80391)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fa9a08b4b3e80391)]
    fn rust_fa9a08b4b3e80391(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fa9a08b4b3e80391"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa9a08b4b3e80391(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA9A08B4B3E80391,
        GROUP_NAME,
        "count_rust_a_podspec_json_z_fa9a08b4b3e80391"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa9a08b4b3e80391)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa9a08b4b3e80391)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa9a08b4b3e80391)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa9a08b4b3e80391)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa9a08b4b3e80391)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa9a08b4b3e80391)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa9a08b4b3e80391)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa9a08b4b3e80391)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa9a08b4b3e80391)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa9a08b4b3e80391)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa9a08b4b3e80391)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa9a08b4b3e80391)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa9a08b4b3e80391)]
    fn reference_fa9a08b4b3e80391(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa9a08b4b3e80391"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cb03b4b84d3fc350(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CB03B4B84D3FC350,
        GROUP_NAME,
        "count_rust_s_select_b_cb03b4b84d3fc350"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cb03b4b84d3fc350)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cb03b4b84d3fc350)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cb03b4b84d3fc350)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cb03b4b84d3fc350)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cb03b4b84d3fc350)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cb03b4b84d3fc350)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cb03b4b84d3fc350)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cb03b4b84d3fc350)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cb03b4b84d3fc350)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cb03b4b84d3fc350)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cb03b4b84d3fc350)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cb03b4b84d3fc350)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cb03b4b84d3fc350)]
    fn rust_cb03b4b84d3fc350(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cb03b4b84d3fc350"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cb03b4b84d3fc350(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CB03B4B84D3FC350,
        GROUP_NAME,
        "count_rust_s_select_b_cb03b4b84d3fc350"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cb03b4b84d3fc350)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cb03b4b84d3fc350)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cb03b4b84d3fc350)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cb03b4b84d3fc350)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cb03b4b84d3fc350)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cb03b4b84d3fc350)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cb03b4b84d3fc350)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cb03b4b84d3fc350)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cb03b4b84d3fc350)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cb03b4b84d3fc350)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cb03b4b84d3fc350)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cb03b4b84d3fc350)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cb03b4b84d3fc350)]
    fn reference_cb03b4b84d3fc350(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cb03b4b84d3fc350"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9c6c93d222a21463(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9C6C93D222A21463,
        GROUP_NAME,
        "count_pcre_s_require_9c6c93d222a21463"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9c6c93d222a21463)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9c6c93d222a21463)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9c6c93d222a21463)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9c6c93d222a21463)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9c6c93d222a21463)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9c6c93d222a21463)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9c6c93d222a21463)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9c6c93d222a21463)]
    #[bench::space_run(args = (8usize), setup = setup_native_9c6c93d222a21463)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9c6c93d222a21463)]
    #[bench::alternating(args = (10usize), setup = setup_native_9c6c93d222a21463)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9c6c93d222a21463)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9c6c93d222a21463)]
    fn native_9c6c93d222a21463(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9c6c93d222a21463"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9c6c93d222a21463(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9C6C93D222A21463,
        GROUP_NAME,
        "count_rust_s_require_9c6c93d222a21463"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9c6c93d222a21463)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9c6c93d222a21463)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9c6c93d222a21463)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9c6c93d222a21463)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9c6c93d222a21463)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9c6c93d222a21463)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9c6c93d222a21463)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9c6c93d222a21463)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9c6c93d222a21463)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9c6c93d222a21463)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9c6c93d222a21463)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9c6c93d222a21463)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9c6c93d222a21463)]
    fn rust_9c6c93d222a21463(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9c6c93d222a21463"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9c6c93d222a21463(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9C6C93D222A21463,
        GROUP_NAME,
        "count_rust_s_require_9c6c93d222a21463"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9c6c93d222a21463)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9c6c93d222a21463)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9c6c93d222a21463)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9c6c93d222a21463)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9c6c93d222a21463)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9c6c93d222a21463)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9c6c93d222a21463)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9c6c93d222a21463)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9c6c93d222a21463)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9c6c93d222a21463)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9c6c93d222a21463)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9c6c93d222a21463)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9c6c93d222a21463)]
    fn reference_9c6c93d222a21463(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9c6c93d222a21463"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_74b7bc71b3c5510b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_74B7BC71B3C5510B,
        GROUP_NAME,
        "count_rust_s_head_1_6_74b7bc71b3c5510b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_74b7bc71b3c5510b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_74b7bc71b3c5510b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_74b7bc71b3c5510b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_74b7bc71b3c5510b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_74b7bc71b3c5510b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_74b7bc71b3c5510b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_74b7bc71b3c5510b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_74b7bc71b3c5510b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_74b7bc71b3c5510b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_74b7bc71b3c5510b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_74b7bc71b3c5510b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_74b7bc71b3c5510b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_74b7bc71b3c5510b)]
    fn rust_74b7bc71b3c5510b(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_74b7bc71b3c5510b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_74b7bc71b3c5510b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_74B7BC71B3C5510B,
        GROUP_NAME,
        "count_rust_s_head_1_6_74b7bc71b3c5510b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_74b7bc71b3c5510b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_74b7bc71b3c5510b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_74b7bc71b3c5510b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_74b7bc71b3c5510b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_74b7bc71b3c5510b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_74b7bc71b3c5510b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_74b7bc71b3c5510b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_74b7bc71b3c5510b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_74b7bc71b3c5510b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_74b7bc71b3c5510b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_74b7bc71b3c5510b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_74b7bc71b3c5510b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_74b7bc71b3c5510b)]
    fn reference_74b7bc71b3c5510b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_74b7bc71b3c5510b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dc67cee80dead3bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DC67CEE80DEAD3BC,
        GROUP_NAME,
        "count_rust_s_head_1_6_dc67cee80dead3bc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dc67cee80dead3bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dc67cee80dead3bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dc67cee80dead3bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dc67cee80dead3bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dc67cee80dead3bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dc67cee80dead3bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dc67cee80dead3bc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dc67cee80dead3bc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dc67cee80dead3bc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dc67cee80dead3bc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dc67cee80dead3bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dc67cee80dead3bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dc67cee80dead3bc)]
    fn rust_dc67cee80dead3bc(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dc67cee80dead3bc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dc67cee80dead3bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DC67CEE80DEAD3BC,
        GROUP_NAME,
        "count_rust_s_head_1_6_dc67cee80dead3bc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dc67cee80dead3bc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dc67cee80dead3bc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dc67cee80dead3bc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dc67cee80dead3bc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dc67cee80dead3bc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dc67cee80dead3bc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dc67cee80dead3bc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dc67cee80dead3bc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dc67cee80dead3bc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dc67cee80dead3bc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dc67cee80dead3bc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dc67cee80dead3bc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dc67cee80dead3bc)]
    fn reference_dc67cee80dead3bc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dc67cee80dead3bc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aaf92a391cf7b2e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AAF92A391CF7B2E3,
        GROUP_NAME,
        "count_rust_s_from_reply_to_aaf92a391cf7b2e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aaf92a391cf7b2e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aaf92a391cf7b2e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aaf92a391cf7b2e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aaf92a391cf7b2e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aaf92a391cf7b2e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aaf92a391cf7b2e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aaf92a391cf7b2e3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aaf92a391cf7b2e3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aaf92a391cf7b2e3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aaf92a391cf7b2e3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aaf92a391cf7b2e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aaf92a391cf7b2e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aaf92a391cf7b2e3)]
    fn rust_aaf92a391cf7b2e3(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aaf92a391cf7b2e3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aaf92a391cf7b2e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AAF92A391CF7B2E3,
        GROUP_NAME,
        "count_rust_s_from_reply_to_aaf92a391cf7b2e3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aaf92a391cf7b2e3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aaf92a391cf7b2e3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aaf92a391cf7b2e3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aaf92a391cf7b2e3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aaf92a391cf7b2e3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aaf92a391cf7b2e3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aaf92a391cf7b2e3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aaf92a391cf7b2e3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aaf92a391cf7b2e3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aaf92a391cf7b2e3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aaf92a391cf7b2e3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aaf92a391cf7b2e3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aaf92a391cf7b2e3)]
    fn reference_aaf92a391cf7b2e3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aaf92a391cf7b2e3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_72590bc8446a553f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_72590BC8446A553F,
        GROUP_NAME,
        "count_rust_s_use_space_s_72590bc8446a553f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_72590bc8446a553f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_72590bc8446a553f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_72590bc8446a553f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_72590bc8446a553f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_72590bc8446a553f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_72590bc8446a553f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_72590bc8446a553f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_72590bc8446a553f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_72590bc8446a553f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_72590bc8446a553f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_72590bc8446a553f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_72590bc8446a553f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_72590bc8446a553f)]
    fn rust_72590bc8446a553f(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_72590bc8446a553f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_72590bc8446a553f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_72590BC8446A553F,
        GROUP_NAME,
        "count_rust_s_use_space_s_72590bc8446a553f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_72590bc8446a553f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_72590bc8446a553f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_72590bc8446a553f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_72590bc8446a553f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_72590bc8446a553f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_72590bc8446a553f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_72590bc8446a553f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_72590bc8446a553f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_72590bc8446a553f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_72590bc8446a553f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_72590bc8446a553f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_72590bc8446a553f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_72590bc8446a553f)]
    fn reference_72590bc8446a553f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_72590bc8446a553f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_22a73f9633e1551c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_22A73F9633E1551C,
        GROUP_NAME,
        "count_rust_s_0_9a_fa_22a73f9633e1551c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_22a73f9633e1551c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_22a73f9633e1551c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_22a73f9633e1551c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_22a73f9633e1551c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_22a73f9633e1551c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_22a73f9633e1551c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_22a73f9633e1551c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_22a73f9633e1551c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_22a73f9633e1551c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_22a73f9633e1551c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_22a73f9633e1551c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_22a73f9633e1551c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_22a73f9633e1551c)]
    fn rust_22a73f9633e1551c(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_22a73f9633e1551c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_22a73f9633e1551c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_22A73F9633E1551C,
        GROUP_NAME,
        "count_rust_s_0_9a_fa_22a73f9633e1551c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_22a73f9633e1551c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_22a73f9633e1551c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_22a73f9633e1551c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_22a73f9633e1551c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_22a73f9633e1551c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_22a73f9633e1551c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_22a73f9633e1551c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_22a73f9633e1551c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_22a73f9633e1551c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_22a73f9633e1551c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_22a73f9633e1551c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_22a73f9633e1551c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_22a73f9633e1551c)]
    fn reference_22a73f9633e1551c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_22a73f9633e1551c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_297dbfaa4a7c372d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_297DBFAA4A7C372D,
        GROUP_NAME,
        "count_pcre_s_a_za_z_297dbfaa4a7c372d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_297dbfaa4a7c372d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_297dbfaa4a7c372d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_297dbfaa4a7c372d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_297dbfaa4a7c372d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_297dbfaa4a7c372d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_297dbfaa4a7c372d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_297dbfaa4a7c372d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_297dbfaa4a7c372d)]
    #[bench::space_run(args = (8usize), setup = setup_native_297dbfaa4a7c372d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_297dbfaa4a7c372d)]
    #[bench::alternating(args = (10usize), setup = setup_native_297dbfaa4a7c372d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_297dbfaa4a7c372d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_297dbfaa4a7c372d)]
    fn native_297dbfaa4a7c372d(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_297dbfaa4a7c372d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_297dbfaa4a7c372d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_297DBFAA4A7C372D,
        GROUP_NAME,
        "count_rust_s_a_za_z_297dbfaa4a7c372d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_297dbfaa4a7c372d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_297dbfaa4a7c372d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_297dbfaa4a7c372d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_297dbfaa4a7c372d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_297dbfaa4a7c372d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_297dbfaa4a7c372d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_297dbfaa4a7c372d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_297dbfaa4a7c372d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_297dbfaa4a7c372d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_297dbfaa4a7c372d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_297dbfaa4a7c372d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_297dbfaa4a7c372d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_297dbfaa4a7c372d)]
    fn rust_297dbfaa4a7c372d(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_297dbfaa4a7c372d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_297dbfaa4a7c372d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_297DBFAA4A7C372D,
        GROUP_NAME,
        "count_rust_s_a_za_z_297dbfaa4a7c372d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_297dbfaa4a7c372d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_297dbfaa4a7c372d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_297dbfaa4a7c372d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_297dbfaa4a7c372d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_297dbfaa4a7c372d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_297dbfaa4a7c372d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_297dbfaa4a7c372d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_297dbfaa4a7c372d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_297dbfaa4a7c372d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_297dbfaa4a7c372d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_297dbfaa4a7c372d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_297dbfaa4a7c372d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_297dbfaa4a7c372d)]
    fn reference_297dbfaa4a7c372d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_297dbfaa4a7c372d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dd3cc5443ef7fb6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DD3CC5443EF7FB6D,
        GROUP_NAME,
        "count_pcre_s_s_desc_dd3cc5443ef7fb6d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dd3cc5443ef7fb6d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dd3cc5443ef7fb6d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dd3cc5443ef7fb6d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dd3cc5443ef7fb6d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dd3cc5443ef7fb6d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dd3cc5443ef7fb6d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dd3cc5443ef7fb6d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dd3cc5443ef7fb6d)]
    #[bench::space_run(args = (8usize), setup = setup_native_dd3cc5443ef7fb6d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dd3cc5443ef7fb6d)]
    #[bench::alternating(args = (10usize), setup = setup_native_dd3cc5443ef7fb6d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dd3cc5443ef7fb6d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dd3cc5443ef7fb6d)]
    fn native_dd3cc5443ef7fb6d(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dd3cc5443ef7fb6d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dd3cc5443ef7fb6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DD3CC5443EF7FB6D,
        GROUP_NAME,
        "count_rust_s_s_desc_dd3cc5443ef7fb6d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dd3cc5443ef7fb6d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dd3cc5443ef7fb6d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dd3cc5443ef7fb6d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dd3cc5443ef7fb6d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dd3cc5443ef7fb6d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dd3cc5443ef7fb6d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dd3cc5443ef7fb6d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dd3cc5443ef7fb6d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dd3cc5443ef7fb6d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dd3cc5443ef7fb6d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dd3cc5443ef7fb6d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dd3cc5443ef7fb6d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dd3cc5443ef7fb6d)]
    fn rust_dd3cc5443ef7fb6d(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dd3cc5443ef7fb6d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dd3cc5443ef7fb6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DD3CC5443EF7FB6D,
        GROUP_NAME,
        "count_rust_s_s_desc_dd3cc5443ef7fb6d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dd3cc5443ef7fb6d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dd3cc5443ef7fb6d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dd3cc5443ef7fb6d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dd3cc5443ef7fb6d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dd3cc5443ef7fb6d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dd3cc5443ef7fb6d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dd3cc5443ef7fb6d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dd3cc5443ef7fb6d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dd3cc5443ef7fb6d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dd3cc5443ef7fb6d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dd3cc5443ef7fb6d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dd3cc5443ef7fb6d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dd3cc5443ef7fb6d)]
    fn reference_dd3cc5443ef7fb6d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dd3cc5443ef7fb6d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_95f23ae0cf408925(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_95F23AE0CF408925,
        GROUP_NAME,
        "count_rust_s_explain_s_95f23ae0cf408925"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_95f23ae0cf408925)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_95f23ae0cf408925)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_95f23ae0cf408925)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_95f23ae0cf408925)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_95f23ae0cf408925)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_95f23ae0cf408925)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_95f23ae0cf408925)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_95f23ae0cf408925)]
    #[bench::space_run(args = (8usize), setup = setup_rust_95f23ae0cf408925)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_95f23ae0cf408925)]
    #[bench::alternating(args = (10usize), setup = setup_rust_95f23ae0cf408925)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_95f23ae0cf408925)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_95f23ae0cf408925)]
    fn rust_95f23ae0cf408925(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_95f23ae0cf408925"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_95f23ae0cf408925(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_95F23AE0CF408925,
        GROUP_NAME,
        "count_rust_s_explain_s_95f23ae0cf408925"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_95f23ae0cf408925)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_95f23ae0cf408925)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_95f23ae0cf408925)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_95f23ae0cf408925)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_95f23ae0cf408925)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_95f23ae0cf408925)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_95f23ae0cf408925)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_95f23ae0cf408925)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_95f23ae0cf408925)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_95f23ae0cf408925)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_95f23ae0cf408925)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_95f23ae0cf408925)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_95f23ae0cf408925)]
    fn reference_95f23ae0cf408925(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_95f23ae0cf408925"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a7837d199dcabd28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A7837D199DCABD28,
        GROUP_NAME,
        "count_rust_s_select_s_a7837d199dcabd28"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a7837d199dcabd28)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a7837d199dcabd28)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a7837d199dcabd28)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a7837d199dcabd28)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a7837d199dcabd28)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a7837d199dcabd28)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a7837d199dcabd28)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a7837d199dcabd28)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a7837d199dcabd28)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a7837d199dcabd28)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a7837d199dcabd28)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a7837d199dcabd28)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a7837d199dcabd28)]
    fn rust_a7837d199dcabd28(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a7837d199dcabd28"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a7837d199dcabd28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A7837D199DCABD28,
        GROUP_NAME,
        "count_rust_s_select_s_a7837d199dcabd28"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a7837d199dcabd28)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a7837d199dcabd28)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a7837d199dcabd28)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a7837d199dcabd28)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a7837d199dcabd28)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a7837d199dcabd28)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a7837d199dcabd28)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a7837d199dcabd28)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a7837d199dcabd28)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a7837d199dcabd28)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a7837d199dcabd28)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a7837d199dcabd28)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a7837d199dcabd28)]
    fn reference_a7837d199dcabd28(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a7837d199dcabd28"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7c5e66cf10bb1287(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7C5E66CF10BB1287,
        GROUP_NAME,
        "count_pcre_s_meme_s_version_7c5e66cf10bb1287"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7c5e66cf10bb1287)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7c5e66cf10bb1287)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7c5e66cf10bb1287)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7c5e66cf10bb1287)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7c5e66cf10bb1287)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7c5e66cf10bb1287)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7c5e66cf10bb1287)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7c5e66cf10bb1287)]
    #[bench::space_run(args = (8usize), setup = setup_native_7c5e66cf10bb1287)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7c5e66cf10bb1287)]
    #[bench::alternating(args = (10usize), setup = setup_native_7c5e66cf10bb1287)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7c5e66cf10bb1287)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7c5e66cf10bb1287)]
    fn native_7c5e66cf10bb1287(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7c5e66cf10bb1287"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7c5e66cf10bb1287(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7C5E66CF10BB1287,
        GROUP_NAME,
        "count_rust_s_meme_s_version_7c5e66cf10bb1287"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7c5e66cf10bb1287)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7c5e66cf10bb1287)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7c5e66cf10bb1287)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7c5e66cf10bb1287)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7c5e66cf10bb1287)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7c5e66cf10bb1287)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7c5e66cf10bb1287)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7c5e66cf10bb1287)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7c5e66cf10bb1287)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7c5e66cf10bb1287)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7c5e66cf10bb1287)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7c5e66cf10bb1287)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7c5e66cf10bb1287)]
    fn rust_7c5e66cf10bb1287(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7c5e66cf10bb1287"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7c5e66cf10bb1287(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7C5E66CF10BB1287,
        GROUP_NAME,
        "count_rust_s_meme_s_version_7c5e66cf10bb1287"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7c5e66cf10bb1287)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7c5e66cf10bb1287)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7c5e66cf10bb1287)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7c5e66cf10bb1287)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7c5e66cf10bb1287)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7c5e66cf10bb1287)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7c5e66cf10bb1287)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7c5e66cf10bb1287)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7c5e66cf10bb1287)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7c5e66cf10bb1287)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7c5e66cf10bb1287)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7c5e66cf10bb1287)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7c5e66cf10bb1287)]
    fn reference_7c5e66cf10bb1287(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7c5e66cf10bb1287"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7223faab81b19165(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7223FAAB81B19165,
        GROUP_NAME,
        "count_pcre_s_delete_s_from_7223faab81b19165"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7223faab81b19165)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7223faab81b19165)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7223faab81b19165)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7223faab81b19165)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7223faab81b19165)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7223faab81b19165)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7223faab81b19165)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7223faab81b19165)]
    #[bench::space_run(args = (8usize), setup = setup_native_7223faab81b19165)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7223faab81b19165)]
    #[bench::alternating(args = (10usize), setup = setup_native_7223faab81b19165)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7223faab81b19165)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7223faab81b19165)]
    fn native_7223faab81b19165(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7223faab81b19165"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7223faab81b19165(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7223FAAB81B19165,
        GROUP_NAME,
        "count_rust_s_delete_s_from_7223faab81b19165"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7223faab81b19165)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7223faab81b19165)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7223faab81b19165)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7223faab81b19165)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7223faab81b19165)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7223faab81b19165)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7223faab81b19165)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7223faab81b19165)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7223faab81b19165)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7223faab81b19165)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7223faab81b19165)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7223faab81b19165)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7223faab81b19165)]
    fn rust_7223faab81b19165(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7223faab81b19165"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7223faab81b19165(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7223FAAB81B19165,
        GROUP_NAME,
        "count_rust_s_delete_s_from_7223faab81b19165"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7223faab81b19165)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7223faab81b19165)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7223faab81b19165)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7223faab81b19165)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7223faab81b19165)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7223faab81b19165)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7223faab81b19165)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7223faab81b19165)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7223faab81b19165)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7223faab81b19165)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7223faab81b19165)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7223faab81b19165)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7223faab81b19165)]
    fn reference_7223faab81b19165(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7223faab81b19165"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_65223efca8e295eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_65223EFCA8E295EB,
        GROUP_NAME,
        "count_rust_s_false_s_s_65223efca8e295eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_65223efca8e295eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_65223efca8e295eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_65223efca8e295eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_65223efca8e295eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_65223efca8e295eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_65223efca8e295eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_65223efca8e295eb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_65223efca8e295eb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_65223efca8e295eb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_65223efca8e295eb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_65223efca8e295eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_65223efca8e295eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_65223efca8e295eb)]
    fn rust_65223efca8e295eb(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_65223efca8e295eb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_65223efca8e295eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_65223EFCA8E295EB,
        GROUP_NAME,
        "count_rust_s_false_s_s_65223efca8e295eb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_65223efca8e295eb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_65223efca8e295eb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_65223efca8e295eb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_65223efca8e295eb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_65223efca8e295eb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_65223efca8e295eb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_65223efca8e295eb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_65223efca8e295eb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_65223efca8e295eb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_65223efca8e295eb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_65223efca8e295eb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_65223efca8e295eb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_65223efca8e295eb)]
    fn reference_65223efca8e295eb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_65223efca8e295eb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2cd3bd6deb371130(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2CD3BD6DEB371130,
        GROUP_NAME,
        "count_pcre_s_s_w_2cd3bd6deb371130"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2cd3bd6deb371130)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2cd3bd6deb371130)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2cd3bd6deb371130)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2cd3bd6deb371130)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2cd3bd6deb371130)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2cd3bd6deb371130)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2cd3bd6deb371130)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2cd3bd6deb371130)]
    #[bench::space_run(args = (8usize), setup = setup_native_2cd3bd6deb371130)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2cd3bd6deb371130)]
    #[bench::alternating(args = (10usize), setup = setup_native_2cd3bd6deb371130)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2cd3bd6deb371130)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2cd3bd6deb371130)]
    fn native_2cd3bd6deb371130(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2cd3bd6deb371130"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2cd3bd6deb371130(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2CD3BD6DEB371130, GROUP_NAME, "count_rust_s_s_w_2cd3bd6deb371130")]
    #[bench::empty(args = (0usize), setup = setup_rust_2cd3bd6deb371130)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2cd3bd6deb371130)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2cd3bd6deb371130)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2cd3bd6deb371130)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2cd3bd6deb371130)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2cd3bd6deb371130)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2cd3bd6deb371130)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2cd3bd6deb371130)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2cd3bd6deb371130)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2cd3bd6deb371130)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2cd3bd6deb371130)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2cd3bd6deb371130)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2cd3bd6deb371130)]
    fn rust_2cd3bd6deb371130(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2cd3bd6deb371130"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2cd3bd6deb371130(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2CD3BD6DEB371130,
        GROUP_NAME,
        "count_rust_s_s_w_2cd3bd6deb371130"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2cd3bd6deb371130)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2cd3bd6deb371130)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2cd3bd6deb371130)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2cd3bd6deb371130)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2cd3bd6deb371130)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2cd3bd6deb371130)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2cd3bd6deb371130)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2cd3bd6deb371130)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2cd3bd6deb371130)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2cd3bd6deb371130)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2cd3bd6deb371130)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2cd3bd6deb371130)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2cd3bd6deb371130)]
    fn reference_2cd3bd6deb371130(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2cd3bd6deb371130"
        );
        std::hint::black_box(result)
    }
    fn setup_native_60c2b2432e9c2947(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_60C2B2432E9C2947,
        GROUP_NAME,
        "count_pcre_s_s_w_60c2b2432e9c2947"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_60c2b2432e9c2947)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_60c2b2432e9c2947)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_60c2b2432e9c2947)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_60c2b2432e9c2947)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_60c2b2432e9c2947)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_60c2b2432e9c2947)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_60c2b2432e9c2947)]
    #[bench::zero_run(args = (7usize), setup = setup_native_60c2b2432e9c2947)]
    #[bench::space_run(args = (8usize), setup = setup_native_60c2b2432e9c2947)]
    #[bench::newline_run(args = (9usize), setup = setup_native_60c2b2432e9c2947)]
    #[bench::alternating(args = (10usize), setup = setup_native_60c2b2432e9c2947)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_60c2b2432e9c2947)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_60c2b2432e9c2947)]
    fn native_60c2b2432e9c2947(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_60c2b2432e9c2947"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_60c2b2432e9c2947(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_60C2B2432E9C2947, GROUP_NAME, "count_rust_s_s_w_60c2b2432e9c2947")]
    #[bench::empty(args = (0usize), setup = setup_rust_60c2b2432e9c2947)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_60c2b2432e9c2947)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_60c2b2432e9c2947)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_60c2b2432e9c2947)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_60c2b2432e9c2947)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_60c2b2432e9c2947)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_60c2b2432e9c2947)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_60c2b2432e9c2947)]
    #[bench::space_run(args = (8usize), setup = setup_rust_60c2b2432e9c2947)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_60c2b2432e9c2947)]
    #[bench::alternating(args = (10usize), setup = setup_rust_60c2b2432e9c2947)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_60c2b2432e9c2947)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_60c2b2432e9c2947)]
    fn rust_60c2b2432e9c2947(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_60c2b2432e9c2947"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_60c2b2432e9c2947(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_60C2B2432E9C2947,
        GROUP_NAME,
        "count_rust_s_s_w_60c2b2432e9c2947"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_60c2b2432e9c2947)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_60c2b2432e9c2947)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_60c2b2432e9c2947)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_60c2b2432e9c2947)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_60c2b2432e9c2947)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_60c2b2432e9c2947)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_60c2b2432e9c2947)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_60c2b2432e9c2947)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_60c2b2432e9c2947)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_60c2b2432e9c2947)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_60c2b2432e9c2947)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_60c2b2432e9c2947)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_60c2b2432e9c2947)]
    fn reference_60c2b2432e9c2947(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_60c2b2432e9c2947"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4d7e59cf873a5259(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4D7E59CF873A5259, GROUP_NAME, "count_rust_s_s_4d7e59cf873a5259")]
    #[bench::empty(args = (0usize), setup = setup_rust_4d7e59cf873a5259)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4d7e59cf873a5259)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4d7e59cf873a5259)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4d7e59cf873a5259)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4d7e59cf873a5259)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4d7e59cf873a5259)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4d7e59cf873a5259)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4d7e59cf873a5259)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4d7e59cf873a5259)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4d7e59cf873a5259)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4d7e59cf873a5259)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4d7e59cf873a5259)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4d7e59cf873a5259)]
    fn rust_4d7e59cf873a5259(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4d7e59cf873a5259"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4d7e59cf873a5259(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4D7E59CF873A5259,
        GROUP_NAME,
        "count_rust_s_s_4d7e59cf873a5259"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4d7e59cf873a5259)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4d7e59cf873a5259)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4d7e59cf873a5259)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4d7e59cf873a5259)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4d7e59cf873a5259)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4d7e59cf873a5259)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4d7e59cf873a5259)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4d7e59cf873a5259)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4d7e59cf873a5259)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4d7e59cf873a5259)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4d7e59cf873a5259)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4d7e59cf873a5259)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4d7e59cf873a5259)]
    fn reference_4d7e59cf873a5259(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4d7e59cf873a5259"
        );
        std::hint::black_box(result)
    }
    fn setup_native_41b84e21a11ff09d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_41B84E21A11FF09D,
        GROUP_NAME,
        "count_pcre_s_s_s_s_41b84e21a11ff09d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_41b84e21a11ff09d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_41b84e21a11ff09d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_41b84e21a11ff09d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_41b84e21a11ff09d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_41b84e21a11ff09d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_41b84e21a11ff09d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_41b84e21a11ff09d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_41b84e21a11ff09d)]
    #[bench::space_run(args = (8usize), setup = setup_native_41b84e21a11ff09d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_41b84e21a11ff09d)]
    #[bench::alternating(args = (10usize), setup = setup_native_41b84e21a11ff09d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_41b84e21a11ff09d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_41b84e21a11ff09d)]
    fn native_41b84e21a11ff09d(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_41b84e21a11ff09d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_41b84e21a11ff09d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_41B84E21A11FF09D,
        GROUP_NAME,
        "count_rust_s_s_s_s_41b84e21a11ff09d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_41b84e21a11ff09d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_41b84e21a11ff09d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_41b84e21a11ff09d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_41b84e21a11ff09d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_41b84e21a11ff09d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_41b84e21a11ff09d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_41b84e21a11ff09d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_41b84e21a11ff09d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_41b84e21a11ff09d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_41b84e21a11ff09d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_41b84e21a11ff09d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_41b84e21a11ff09d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_41b84e21a11ff09d)]
    fn rust_41b84e21a11ff09d(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_41b84e21a11ff09d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_41b84e21a11ff09d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_41B84E21A11FF09D,
        GROUP_NAME,
        "count_rust_s_s_s_s_41b84e21a11ff09d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_41b84e21a11ff09d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_41b84e21a11ff09d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_41b84e21a11ff09d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_41b84e21a11ff09d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_41b84e21a11ff09d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_41b84e21a11ff09d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_41b84e21a11ff09d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_41b84e21a11ff09d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_41b84e21a11ff09d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_41b84e21a11ff09d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_41b84e21a11ff09d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_41b84e21a11ff09d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_41b84e21a11ff09d)]
    fn reference_41b84e21a11ff09d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_41b84e21a11ff09d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1fbd30964f616e14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1FBD30964F616E14,
        GROUP_NAME,
        "count_rust_s_eval_use_version_1fbd30964f616e14"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1fbd30964f616e14)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1fbd30964f616e14)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1fbd30964f616e14)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1fbd30964f616e14)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1fbd30964f616e14)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1fbd30964f616e14)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1fbd30964f616e14)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1fbd30964f616e14)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1fbd30964f616e14)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1fbd30964f616e14)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1fbd30964f616e14)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1fbd30964f616e14)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1fbd30964f616e14)]
    fn rust_1fbd30964f616e14(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1fbd30964f616e14"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1fbd30964f616e14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1FBD30964F616E14,
        GROUP_NAME,
        "count_rust_s_eval_use_version_1fbd30964f616e14"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1fbd30964f616e14)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1fbd30964f616e14)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1fbd30964f616e14)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1fbd30964f616e14)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1fbd30964f616e14)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1fbd30964f616e14)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1fbd30964f616e14)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1fbd30964f616e14)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1fbd30964f616e14)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1fbd30964f616e14)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1fbd30964f616e14)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1fbd30964f616e14)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1fbd30964f616e14)]
    fn reference_1fbd30964f616e14(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1fbd30964f616e14"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b0bed476258afed4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B0BED476258AFED4,
        GROUP_NAME,
        "count_rust_s_auto_increment_s_b0bed476258afed4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b0bed476258afed4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b0bed476258afed4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b0bed476258afed4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b0bed476258afed4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b0bed476258afed4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b0bed476258afed4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b0bed476258afed4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b0bed476258afed4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b0bed476258afed4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b0bed476258afed4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b0bed476258afed4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b0bed476258afed4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b0bed476258afed4)]
    fn rust_b0bed476258afed4(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b0bed476258afed4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b0bed476258afed4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B0BED476258AFED4,
        GROUP_NAME,
        "count_rust_s_auto_increment_s_b0bed476258afed4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b0bed476258afed4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b0bed476258afed4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b0bed476258afed4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b0bed476258afed4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b0bed476258afed4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b0bed476258afed4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b0bed476258afed4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b0bed476258afed4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b0bed476258afed4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b0bed476258afed4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b0bed476258afed4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b0bed476258afed4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b0bed476258afed4)]
    fn reference_b0bed476258afed4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b0bed476258afed4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec469090b69cf999(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EC469090B69CF999,
        GROUP_NAME,
        "count_rust_s_note_s_ec469090b69cf999"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ec469090b69cf999)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec469090b69cf999)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec469090b69cf999)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec469090b69cf999)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec469090b69cf999)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec469090b69cf999)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec469090b69cf999)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec469090b69cf999)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec469090b69cf999)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec469090b69cf999)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec469090b69cf999)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec469090b69cf999)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec469090b69cf999)]
    fn rust_ec469090b69cf999(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec469090b69cf999"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec469090b69cf999(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC469090B69CF999,
        GROUP_NAME,
        "count_rust_s_note_s_ec469090b69cf999"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec469090b69cf999)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec469090b69cf999)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec469090b69cf999)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec469090b69cf999)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec469090b69cf999)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec469090b69cf999)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec469090b69cf999)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec469090b69cf999)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec469090b69cf999)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec469090b69cf999)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec469090b69cf999)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec469090b69cf999)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec469090b69cf999)]
    fn reference_ec469090b69cf999(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec469090b69cf999"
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
                criterion::BenchmarkId::new(NATIVE_0410D86B5390183A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0410d86b5390183a(regime);
                    bencher.iter(|| native_0410d86b5390183a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0410D86B5390183A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0410d86b5390183a(regime);
                    bencher.iter(|| rust_0410d86b5390183a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0410D86B5390183A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0410d86b5390183a(regime);
                    bencher.iter(|| reference_0410d86b5390183a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_07E56BAAB98D2EE7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_07e56baab98d2ee7(regime);
                    bencher.iter(|| rust_07e56baab98d2ee7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_07E56BAAB98D2EE7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_07e56baab98d2ee7(regime);
                    bencher.iter(|| reference_07e56baab98d2ee7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_25CADC27D93A5F56.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_25cadc27d93a5f56(regime);
                    bencher.iter(|| rust_25cadc27d93a5f56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_25CADC27D93A5F56.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_25cadc27d93a5f56(regime);
                    bencher.iter(|| reference_25cadc27d93a5f56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_813779CFCAFCE92C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_813779cfcafce92c(regime);
                    bencher.iter(|| rust_813779cfcafce92c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_813779CFCAFCE92C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_813779cfcafce92c(regime);
                    bencher.iter(|| reference_813779cfcafce92c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A117B21C99757FD9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a117b21c99757fd9(regime);
                    bencher.iter(|| rust_a117b21c99757fd9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A117B21C99757FD9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a117b21c99757fd9(regime);
                    bencher.iter(|| reference_a117b21c99757fd9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A475D858C7E35844.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a475d858c7e35844(regime);
                    bencher.iter(|| rust_a475d858c7e35844(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A475D858C7E35844.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a475d858c7e35844(regime);
                    bencher.iter(|| reference_a475d858c7e35844(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B6BB8A020CE8E025.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b6bb8a020ce8e025(regime);
                    bencher.iter(|| rust_b6bb8a020ce8e025(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B6BB8A020CE8E025.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b6bb8a020ce8e025(regime);
                    bencher.iter(|| reference_b6bb8a020ce8e025(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3EA073E472E6016D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3ea073e472e6016d(regime);
                    bencher.iter(|| rust_3ea073e472e6016d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3EA073E472E6016D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3ea073e472e6016d(regime);
                    bencher.iter(|| reference_3ea073e472e6016d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8B641B482ED47D45.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8b641b482ed47d45(regime);
                    bencher.iter(|| rust_8b641b482ed47d45(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8B641B482ED47D45.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8b641b482ed47d45(regime);
                    bencher.iter(|| reference_8b641b482ed47d45(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B0D2CBCF24037C81.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b0d2cbcf24037c81(regime);
                    bencher.iter(|| rust_b0d2cbcf24037c81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B0D2CBCF24037C81.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b0d2cbcf24037c81(regime);
                    bencher.iter(|| reference_b0d2cbcf24037c81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FA9A08B4B3E80391.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fa9a08b4b3e80391(regime);
                    bencher.iter(|| rust_fa9a08b4b3e80391(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA9A08B4B3E80391.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa9a08b4b3e80391(regime);
                    bencher.iter(|| reference_fa9a08b4b3e80391(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CB03B4B84D3FC350.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cb03b4b84d3fc350(regime);
                    bencher.iter(|| rust_cb03b4b84d3fc350(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CB03B4B84D3FC350.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cb03b4b84d3fc350(regime);
                    bencher.iter(|| reference_cb03b4b84d3fc350(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9C6C93D222A21463.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9c6c93d222a21463(regime);
                    bencher.iter(|| native_9c6c93d222a21463(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9C6C93D222A21463.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9c6c93d222a21463(regime);
                    bencher.iter(|| rust_9c6c93d222a21463(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9C6C93D222A21463.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9c6c93d222a21463(regime);
                    bencher.iter(|| reference_9c6c93d222a21463(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_74B7BC71B3C5510B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_74b7bc71b3c5510b(regime);
                    bencher.iter(|| rust_74b7bc71b3c5510b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_74B7BC71B3C5510B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_74b7bc71b3c5510b(regime);
                    bencher.iter(|| reference_74b7bc71b3c5510b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DC67CEE80DEAD3BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dc67cee80dead3bc(regime);
                    bencher.iter(|| rust_dc67cee80dead3bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DC67CEE80DEAD3BC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dc67cee80dead3bc(regime);
                    bencher.iter(|| reference_dc67cee80dead3bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AAF92A391CF7B2E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aaf92a391cf7b2e3(regime);
                    bencher.iter(|| rust_aaf92a391cf7b2e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AAF92A391CF7B2E3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aaf92a391cf7b2e3(regime);
                    bencher.iter(|| reference_aaf92a391cf7b2e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_72590BC8446A553F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_72590bc8446a553f(regime);
                    bencher.iter(|| rust_72590bc8446a553f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_72590BC8446A553F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_72590bc8446a553f(regime);
                    bencher.iter(|| reference_72590bc8446a553f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_22A73F9633E1551C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_22a73f9633e1551c(regime);
                    bencher.iter(|| rust_22a73f9633e1551c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_22A73F9633E1551C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_22a73f9633e1551c(regime);
                    bencher.iter(|| reference_22a73f9633e1551c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_297DBFAA4A7C372D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_297dbfaa4a7c372d(regime);
                    bencher.iter(|| native_297dbfaa4a7c372d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_297DBFAA4A7C372D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_297dbfaa4a7c372d(regime);
                    bencher.iter(|| rust_297dbfaa4a7c372d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_297DBFAA4A7C372D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_297dbfaa4a7c372d(regime);
                    bencher.iter(|| reference_297dbfaa4a7c372d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DD3CC5443EF7FB6D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dd3cc5443ef7fb6d(regime);
                    bencher.iter(|| native_dd3cc5443ef7fb6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DD3CC5443EF7FB6D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dd3cc5443ef7fb6d(regime);
                    bencher.iter(|| rust_dd3cc5443ef7fb6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DD3CC5443EF7FB6D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dd3cc5443ef7fb6d(regime);
                    bencher.iter(|| reference_dd3cc5443ef7fb6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_95F23AE0CF408925.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_95f23ae0cf408925(regime);
                    bencher.iter(|| rust_95f23ae0cf408925(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_95F23AE0CF408925.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_95f23ae0cf408925(regime);
                    bencher.iter(|| reference_95f23ae0cf408925(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A7837D199DCABD28.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a7837d199dcabd28(regime);
                    bencher.iter(|| rust_a7837d199dcabd28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A7837D199DCABD28.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a7837d199dcabd28(regime);
                    bencher.iter(|| reference_a7837d199dcabd28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7C5E66CF10BB1287.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7c5e66cf10bb1287(regime);
                    bencher.iter(|| native_7c5e66cf10bb1287(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7C5E66CF10BB1287.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7c5e66cf10bb1287(regime);
                    bencher.iter(|| rust_7c5e66cf10bb1287(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7C5E66CF10BB1287.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7c5e66cf10bb1287(regime);
                    bencher.iter(|| reference_7c5e66cf10bb1287(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7223FAAB81B19165.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7223faab81b19165(regime);
                    bencher.iter(|| native_7223faab81b19165(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7223FAAB81B19165.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7223faab81b19165(regime);
                    bencher.iter(|| rust_7223faab81b19165(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7223FAAB81B19165.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7223faab81b19165(regime);
                    bencher.iter(|| reference_7223faab81b19165(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_65223EFCA8E295EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_65223efca8e295eb(regime);
                    bencher.iter(|| rust_65223efca8e295eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_65223EFCA8E295EB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_65223efca8e295eb(regime);
                    bencher.iter(|| reference_65223efca8e295eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2CD3BD6DEB371130.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2cd3bd6deb371130(regime);
                    bencher.iter(|| native_2cd3bd6deb371130(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2CD3BD6DEB371130.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2cd3bd6deb371130(regime);
                    bencher.iter(|| rust_2cd3bd6deb371130(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2CD3BD6DEB371130.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2cd3bd6deb371130(regime);
                    bencher.iter(|| reference_2cd3bd6deb371130(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_60C2B2432E9C2947.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_60c2b2432e9c2947(regime);
                    bencher.iter(|| native_60c2b2432e9c2947(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_60C2B2432E9C2947.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_60c2b2432e9c2947(regime);
                    bencher.iter(|| rust_60c2b2432e9c2947(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_60C2B2432E9C2947.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_60c2b2432e9c2947(regime);
                    bencher.iter(|| reference_60c2b2432e9c2947(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4D7E59CF873A5259.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4d7e59cf873a5259(regime);
                    bencher.iter(|| rust_4d7e59cf873a5259(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4D7E59CF873A5259.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4d7e59cf873a5259(regime);
                    bencher.iter(|| reference_4d7e59cf873a5259(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_41B84E21A11FF09D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_41b84e21a11ff09d(regime);
                    bencher.iter(|| native_41b84e21a11ff09d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_41B84E21A11FF09D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_41b84e21a11ff09d(regime);
                    bencher.iter(|| rust_41b84e21a11ff09d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_41B84E21A11FF09D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_41b84e21a11ff09d(regime);
                    bencher.iter(|| reference_41b84e21a11ff09d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1FBD30964F616E14.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1fbd30964f616e14(regime);
                    bencher.iter(|| rust_1fbd30964f616e14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1FBD30964F616E14.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1fbd30964f616e14(regime);
                    bencher.iter(|| reference_1fbd30964f616e14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B0BED476258AFED4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b0bed476258afed4(regime);
                    bencher.iter(|| rust_b0bed476258afed4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B0BED476258AFED4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b0bed476258afed4(regime);
                    bencher.iter(|| reference_b0bed476258afed4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC469090B69CF999.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec469090b69cf999(regime);
                    bencher.iter(|| rust_ec469090b69cf999(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC469090B69CF999.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec469090b69cf999(regime);
                    bencher.iter(|| reference_ec469090b69cf999(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_0410D86B5390183A , RUST_0410D86B5390183A , REFERENCE_0410D86B5390183A , RUST_07E56BAAB98D2EE7 , REFERENCE_07E56BAAB98D2EE7 , RUST_25CADC27D93A5F56 , REFERENCE_25CADC27D93A5F56 , RUST_813779CFCAFCE92C , REFERENCE_813779CFCAFCE92C , RUST_A117B21C99757FD9 , REFERENCE_A117B21C99757FD9 , RUST_A475D858C7E35844 , REFERENCE_A475D858C7E35844 , RUST_B6BB8A020CE8E025 , REFERENCE_B6BB8A020CE8E025 , RUST_3EA073E472E6016D , REFERENCE_3EA073E472E6016D , RUST_8B641B482ED47D45 , REFERENCE_8B641B482ED47D45 , RUST_B0D2CBCF24037C81 , REFERENCE_B0D2CBCF24037C81 , RUST_FA9A08B4B3E80391 , REFERENCE_FA9A08B4B3E80391 , RUST_CB03B4B84D3FC350 , REFERENCE_CB03B4B84D3FC350 , NATIVE_9C6C93D222A21463 , RUST_9C6C93D222A21463 , REFERENCE_9C6C93D222A21463 , RUST_74B7BC71B3C5510B , REFERENCE_74B7BC71B3C5510B , RUST_DC67CEE80DEAD3BC , REFERENCE_DC67CEE80DEAD3BC , RUST_AAF92A391CF7B2E3 , REFERENCE_AAF92A391CF7B2E3 , RUST_72590BC8446A553F , REFERENCE_72590BC8446A553F , RUST_22A73F9633E1551C , REFERENCE_22A73F9633E1551C , NATIVE_297DBFAA4A7C372D , RUST_297DBFAA4A7C372D , REFERENCE_297DBFAA4A7C372D , NATIVE_DD3CC5443EF7FB6D , RUST_DD3CC5443EF7FB6D , REFERENCE_DD3CC5443EF7FB6D , RUST_95F23AE0CF408925 , REFERENCE_95F23AE0CF408925 , RUST_A7837D199DCABD28 , REFERENCE_A7837D199DCABD28 , NATIVE_7C5E66CF10BB1287 , RUST_7C5E66CF10BB1287 , REFERENCE_7C5E66CF10BB1287 , NATIVE_7223FAAB81B19165 , RUST_7223FAAB81B19165 , REFERENCE_7223FAAB81B19165 , RUST_65223EFCA8E295EB , REFERENCE_65223EFCA8E295EB , NATIVE_2CD3BD6DEB371130 , RUST_2CD3BD6DEB371130 , REFERENCE_2CD3BD6DEB371130 , NATIVE_60C2B2432E9C2947 , RUST_60C2B2432E9C2947 , REFERENCE_60C2B2432E9C2947 , RUST_4D7E59CF873A5259 , REFERENCE_4D7E59CF873A5259 , NATIVE_41B84E21A11FF09D , RUST_41B84E21A11FF09D , REFERENCE_41B84E21A11FF09D , RUST_1FBD30964F616E14 , REFERENCE_1FBD30964F616E14 , RUST_B0BED476258AFED4 , REFERENCE_B0BED476258AFED4 , RUST_EC469090B69CF999 , REFERENCE_EC469090B69CF999] , } , } ,);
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
