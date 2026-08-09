//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_010";
regexity::regex!(
    Native0,
    "[\\x22\\x27]\\\\\\\\x[\\x22\\x27]\\.join\\(\\[\\w{1,64}\\[\\w{1,64}:\\w{1,64}[\\x09\\x20]{0,32}\\+[\\x09\\x20]{0,32}2\\]",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "[\\x22\\x27]\\\\\\\\x[\\x22\\x27]\\.join\\(\\[\\w{1,64}\\[\\w{1,64}:\\w{1,64}[\\x09\\x20]{0,32}\\+[\\x09\\x20]{0,32}2\\]",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "[\\x0a\\x0d]IconFile=[^\\x0d]*\\.dl\\x0d",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "[\\x0a\\x0d]IconFile=[^\\x0d]*\\.dl\\x0d",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "[Uu]nqualified atom .*match.* multiple",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "[Uu]nqualified atom .*match.* multiple",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "['\"]\\\\x?[0-9a-f]{2,3}[\\\\\\w]{2,20}\\\\\\d{1,3}[\\\\\\w]{2,20}\\\\x[0-9a-f]{2}\\\\",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "['\"]\\\\x?[0-9a-f]{2,3}[\\\\\\w]{2,20}\\\\\\d{1,3}[\\\\\\w]{2,20}\\\\x[0-9a-f]{2}\\\\",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\s+?[^a-zA-Z0-9\\s]\\s+", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\s+?[^a-zA-Z0-9\\s]\\s+", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "\\s+((?:\\:|\\+|\\-|\\*|/|\\%|\\&|\\||\\^)?=)\\s+",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "\\s+((?:\\:|\\+|\\-|\\*|/|\\%|\\&|\\||\\^)?=)\\s+",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "\\s+(\\d\\S+) sequences; (\\d\\S+) total letters.*",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "\\s+(\\d\\S+) sequences; (\\d\\S+) total letters.*",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\s+(\\S+):\\s+(\\S+)\\n?", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\s+(\\S+):\\s+(\\S+)\\n?", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "\\d+\\s+\\S+\\s+[\\d\\.,]+\\s+\\S+\\s",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "\\d+\\s+\\S+\\s+[\\d\\.,]+\\s+\\S+\\s",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "[^/]+/+\\.\\./", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "[^/]+/+\\.\\./", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\d+.?\\d*e[-+]?\\d+", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\d+.?\\d*e[-+]?\\d+", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "[\\w+.-]+:?\\w+", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "[\\w+.-]+:?\\w+", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\s+SESSIONID=([^=\\s]+)", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\s+SESSIONID=([^=\\s]+)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "[^/]+\\.gemspec\\.rz", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "[^/]+\\.gemspec\\.rz", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\w+\\.gif", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\w+\\.gif", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\s+AUTO_INCREMENT=[0-9]+", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\s+AUTO_INCREMENT=[0-9]+", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "\\s+DEFAULT\\s+([\"']?\\w*[\"']?)",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\s+DEFAULT\\s+([\"']?\\w*[\"']?)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\s+extends\\s+(?<class>\\w+)", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\s+extends\\s+(?<class>\\w+)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\s+translate\\s+([^;]+);", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\s+translate\\s+([^;]+);", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "[^.]+\\.[^.]+", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "[^.]+\\.[^.]+", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "[\\s\\t]+for[\\s\\t]+<([^>]+)>", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "[\\s\\t]+for[\\s\\t]+<([^>]+)>", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\s+CHECK\\s+\\((.+)\\)", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\s+CHECK\\s+\\((.+)\\)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\s+NOT\\s+NULL", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\s+NOT\\s+NULL", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "[^/]+/[^/]+/issue/\\d+", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "[^/]+/[^/]+/issue/\\d+", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "[^@]+@[^\\.]+\\..+", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "[^@]+@[^\\.]+\\..+", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, ".+/authors/id/\\w/\\w\\w/", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, ".+/authors/id/\\w/\\w\\w/", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "(?s)-{3,}\\s*(.*?)\\s*-{3,}\\s*(.*)",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "(?s)-{3,}\\s*(.*?)\\s*-{3,}\\s*(.*)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    " + Unicode.wrap(text_value[1...-1]) + ",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    " + Unicode.wrap(text_value[1...-1]) + ",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "[\\x20-\\x7F]{16}([\\x20-\\x7F\\x00]+)\\x00.{1,32}\\xE9.{3}\\xFF\\x00+[\\x20-\\x7F][\\x20-\\x7F\\x00]{16}",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "[\\x20-\\x7F]{16}([\\x20-\\x7F\\x00]+)\\x00.{1,32}\\xE9.{3}\\xFF\\x00+[\\x20-\\x7F][\\x20-\\x7F\\x00]{16}",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "[\\\\/]{2}[^\\\\/]+[\\\\/][^\\\\/]+",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "[\\\\/]{2}[^\\\\/]+[\\\\/][^\\\\/]+",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "[a-z0-9]{40}-(.*)", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "[a-z0-9]{40}-(.*)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "[a-z]{20}\\/[a-z]{20}\\/[a-z]{20}\\/[a-z]{20}.go",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "[a-z]{20}\\/[a-z]{20}\\/[a-z]{20}\\/[a-z]{20}.go",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 5837usize,
        id: "e4a2e9a399129f33",
        pattern: "[\\x22\\x27]\\\\\\\\x[\\x22\\x27]\\.join\\(\\[\\w{1,64}\\[\\w{1,64}:\\w{1,64}[\\x09\\x20]{0,32}\\+[\\x09\\x20]{0,32}2\\]",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_fireeye_redteam_tools.yar",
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
        index: 5830usize,
        id: "4f3cb63c7e56f212",
        pattern: "[\\x0a\\x0d]IconFile=[^\\x0d]*\\.dl\\x0d",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_url_persitence.yar",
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
        index: 5608usize,
        id: "a69b96b5ddb7af23",
        pattern: "[Uu]nqualified atom .*match.* multiple",
        engine: "Ruby Onigmo",
        url: "https://github.com/chef/chef/blob/7660208e142a6c48eaee90b27a19e4f88624bee0/lib/chef/provider/package/portage.rb",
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
        index: 5381usize,
        id: "be22328243e249b0",
        pattern: "['\"]\\\\x?[0-9a-f]{2,3}[\\\\\\w]{2,20}\\\\\\d{1,3}[\\\\\\w]{2,20}\\\\x[0-9a-f]{2}\\\\",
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
        index: 8308usize,
        id: "0ceab34d7531c2dd",
        pattern: "\\s+?[^a-zA-Z0-9\\s]\\s+",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/script/import_scripts/socialcast/create_title.rb",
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
        index: 8295usize,
        id: "a0afb2d8a6090c5c",
        pattern: "\\s+((?:\\:|\\+|\\-|\\*|/|\\%|\\&|\\||\\^)?=)\\s+",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/vlang/vscode-vlang/blob/cd91c608ea6852ec2f258a3552d27d65f665f470/syntaxes/v.tmLanguage.json",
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
        index: 8303usize,
        id: "67f9645f8aeb581b",
        pattern: "\\s+(\\d\\S+) sequences; (\\d\\S+) total letters.*",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/SearchIO/blast_pull.pm",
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
        index: 8300usize,
        id: "40915ad2bf8332d2",
        pattern: "\\s+(\\S+):\\s+(\\S+)\\n?",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/SeqIO/kegg.pm",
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
        index: 8037usize,
        id: "4b68bf13083cd45c",
        pattern: "\\d+\\s+\\S+\\s+[\\d\\.,]+\\s+\\S+\\s",
        engine: "Perl Regexp",
        url: "https://github.com/oetiker/SmokePing/blob/54e23d2e48841e1579853dd45d0ed934965ef80a/lib/Smokeping/probes/TraceroutePing.pm",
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
        index: 5899usize,
        id: "34e894afb52a9360",
        pattern: "[^/]+/+\\.\\./",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/perl/Git/SVN/Utils.pm",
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
        index: 8026usize,
        id: "e2a679c99c8a4306",
        pattern: "\\d+.?\\d*e[-+]?\\d+",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/version/vpp.pm",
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
        index: 5791usize,
        id: "0e69188d7ece30f8",
        pattern: "[\\w+.-]+:?\\w+",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/path_regex.rb",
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
        index: 8315usize,
        id: "2c989fe6575f68bf",
        pattern: "\\s+SESSIONID=([^=\\s]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_imap.php",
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
        index: 5901usize,
        id: "5b8879fb2faba95b",
        pattern: "[^/]+\\.gemspec\\.rz",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/regex.rb",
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
        index: 8392usize,
        id: "ae0f417e68c4ed77",
        pattern: "\\w+\\.gif",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/APT_APT1.yar",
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
        index: 8309usize,
        id: "b2bc51ad801dd152",
        pattern: "\\s+AUTO_INCREMENT=[0-9]+",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Database/Schema/MySqlSchemaState.php",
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
        index: 8311usize,
        id: "58de9a26edb44612",
        pattern: "\\s+DEFAULT\\s+([\"']?\\w*[\"']?)",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/db/pgsql/QueryBuilder.php",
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
        index: 8325usize,
        id: "5835576462024fd0",
        pattern: "\\s+extends\\s+(?<class>\\w+)",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/DevOps/StaticAnalyze/Danger/Rules/MissingUnitTests.php",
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
        index: 8328usize,
        id: "63c616cb51b9249b",
        pattern: "\\s+translate\\s+([^;]+);",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/TreeIO/nexus.pm",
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
        index: 5890usize,
        id: "098af985140694bd",
        pattern: "[^.]+\\.[^.]+",
        engine: "W3C XML Schema regex",
        url: "https://github.com/magento/data-migration-tool/blob/06126f33b1972f138aef2464f9e15f193a3df730/etc/map.xsd",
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
        index: 5743usize,
        id: "40f5d813a6133a58",
        pattern: "[\\s\\t]+for[\\s\\t]+<([^>]+)>",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/plugins/identity_select/identity_select.php",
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
        index: 8310usize,
        id: "e2f1e155e8f3edce",
        pattern: "\\s+CHECK\\s+\\((.+)\\)",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/db/pgsql/QueryBuilder.php",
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
        index: 8313usize,
        id: "c94bb1d705e71a69",
        pattern: "\\s+NOT\\s+NULL",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/db/pgsql/QueryBuilder.php",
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
        index: 5900usize,
        id: "8929ab51905653c2",
        pattern: "[^/]+/[^/]+/issue/\\d+",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/extensions/MoreBugUrl/lib/BitBucket.pm",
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
        index: 5928usize,
        id: "af36bf00b51d49fe",
        pattern: "[^@]+@[^\\.]+\\..+",
        engine: "W3C XML Schema regex",
        url: "https://github.com/buildingSMART/IDS/blob/dba4549e57a3a98e725e086991e19800a76850b8/Schema/ids.xsd",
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
        index: 3530usize,
        id: "652b6690436d7653",
        pattern: ".+/authors/id/\\w/\\w\\w/",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/Menlo/lib/Menlo/Index/MetaCPAN.pm",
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
        index: 1714usize,
        id: "9afdd40c7f4c761a",
        pattern: "(?s)-{3,}\\s*(.*?)\\s*-{3,}\\s*(.*)",
        engine: "Rust fancy-regex",
        url: "https://github.com/sigoden/aichat/blob/82976d349ad97ac9aae0655ad631dace5e2a6385/src/config/role.rs#L24",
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
        index: 136usize,
        id: "59d7c1389480bf49",
        pattern: " + Unicode.wrap(text_value[1...-1]) + ",
        engine: "Ruby Onigmo",
        url: "https://github.com/elastic/logstash/blob/dd88bfb8cc09443833c68c9bb59a8e420b00489c/logstash-core/lib/logstash/config/config_ast.rb",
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
        index: 5834usize,
        id: "8159f206e403744f",
        pattern: "[\\x20-\\x7F]{16}([\\x20-\\x7F\\x00]+)\\x00.{1,32}\\xE9.{3}\\xFF\\x00+[\\x20-\\x7F][\\x20-\\x7F\\x00]{16}",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_pulsesecure.yar",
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
        index: 5665usize,
        id: "27e1a59e494146a5",
        pattern: "[\\\\/]{2}[^\\\\/]+[\\\\/][^\\\\/]+",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/local/lib.pm",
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
        index: 6141usize,
        id: "bd100d153101f739",
        pattern: "[a-z0-9]{40}-(.*)",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Media/Traits/ImageMediaTrait.php",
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
        index: 6204usize,
        id: "0c61a6f394fd6c50",
        pattern: "[a-z]{20}\\/[a-z]{20}\\/[a-z]{20}\\/[a-z]{20}.go",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_cn_brickstorm_sep25.yar",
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
    fn setup_rust_e4a2e9a399129f33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E4A2E9A399129F33,
        GROUP_NAME,
        "count_rust_x22_x27_x_x22_e4a2e9a399129f33"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e4a2e9a399129f33)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e4a2e9a399129f33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e4a2e9a399129f33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e4a2e9a399129f33)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e4a2e9a399129f33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e4a2e9a399129f33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e4a2e9a399129f33)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e4a2e9a399129f33)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e4a2e9a399129f33)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e4a2e9a399129f33)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e4a2e9a399129f33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e4a2e9a399129f33)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e4a2e9a399129f33)]
    fn rust_e4a2e9a399129f33(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e4a2e9a399129f33"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e4a2e9a399129f33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E4A2E9A399129F33,
        GROUP_NAME,
        "count_rust_x22_x27_x_x22_e4a2e9a399129f33"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e4a2e9a399129f33)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e4a2e9a399129f33)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e4a2e9a399129f33)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e4a2e9a399129f33)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e4a2e9a399129f33)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e4a2e9a399129f33)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e4a2e9a399129f33)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e4a2e9a399129f33)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e4a2e9a399129f33)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e4a2e9a399129f33)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e4a2e9a399129f33)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e4a2e9a399129f33)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e4a2e9a399129f33)]
    fn reference_e4a2e9a399129f33(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e4a2e9a399129f33"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4f3cb63c7e56f212(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4F3CB63C7E56F212,
        GROUP_NAME,
        "count_rust_x0a_x0d_iconfile_x0d_4f3cb63c7e56f212"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4f3cb63c7e56f212)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4f3cb63c7e56f212)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4f3cb63c7e56f212)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4f3cb63c7e56f212)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4f3cb63c7e56f212)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4f3cb63c7e56f212)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4f3cb63c7e56f212)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4f3cb63c7e56f212)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4f3cb63c7e56f212)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4f3cb63c7e56f212)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4f3cb63c7e56f212)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4f3cb63c7e56f212)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4f3cb63c7e56f212)]
    fn rust_4f3cb63c7e56f212(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4f3cb63c7e56f212"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4f3cb63c7e56f212(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4F3CB63C7E56F212,
        GROUP_NAME,
        "count_rust_x0a_x0d_iconfile_x0d_4f3cb63c7e56f212"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4f3cb63c7e56f212)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4f3cb63c7e56f212)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4f3cb63c7e56f212)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4f3cb63c7e56f212)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4f3cb63c7e56f212)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4f3cb63c7e56f212)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4f3cb63c7e56f212)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4f3cb63c7e56f212)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4f3cb63c7e56f212)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4f3cb63c7e56f212)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4f3cb63c7e56f212)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4f3cb63c7e56f212)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4f3cb63c7e56f212)]
    fn reference_4f3cb63c7e56f212(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4f3cb63c7e56f212"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a69b96b5ddb7af23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A69B96B5DDB7AF23,
        GROUP_NAME,
        "count_rust_uu_nqualified_atom_match_a69b96b5ddb7af23"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a69b96b5ddb7af23)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a69b96b5ddb7af23)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a69b96b5ddb7af23)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a69b96b5ddb7af23)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a69b96b5ddb7af23)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a69b96b5ddb7af23)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a69b96b5ddb7af23)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a69b96b5ddb7af23)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a69b96b5ddb7af23)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a69b96b5ddb7af23)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a69b96b5ddb7af23)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a69b96b5ddb7af23)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a69b96b5ddb7af23)]
    fn rust_a69b96b5ddb7af23(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a69b96b5ddb7af23"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a69b96b5ddb7af23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A69B96B5DDB7AF23,
        GROUP_NAME,
        "count_rust_uu_nqualified_atom_match_a69b96b5ddb7af23"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a69b96b5ddb7af23)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a69b96b5ddb7af23)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a69b96b5ddb7af23)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a69b96b5ddb7af23)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a69b96b5ddb7af23)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a69b96b5ddb7af23)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a69b96b5ddb7af23)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a69b96b5ddb7af23)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a69b96b5ddb7af23)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a69b96b5ddb7af23)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a69b96b5ddb7af23)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a69b96b5ddb7af23)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a69b96b5ddb7af23)]
    fn reference_a69b96b5ddb7af23(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a69b96b5ddb7af23"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_be22328243e249b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BE22328243E249B0,
        GROUP_NAME,
        "count_rust_x_0_9a_f_be22328243e249b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_be22328243e249b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_be22328243e249b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_be22328243e249b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_be22328243e249b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_be22328243e249b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_be22328243e249b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_be22328243e249b0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_be22328243e249b0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_be22328243e249b0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_be22328243e249b0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_be22328243e249b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_be22328243e249b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_be22328243e249b0)]
    fn rust_be22328243e249b0(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_be22328243e249b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be22328243e249b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE22328243E249B0,
        GROUP_NAME,
        "count_rust_x_0_9a_f_be22328243e249b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be22328243e249b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be22328243e249b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be22328243e249b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be22328243e249b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be22328243e249b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be22328243e249b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be22328243e249b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be22328243e249b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be22328243e249b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be22328243e249b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be22328243e249b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be22328243e249b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be22328243e249b0)]
    fn reference_be22328243e249b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be22328243e249b0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0ceab34d7531c2dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0CEAB34D7531C2DD,
        GROUP_NAME,
        "count_rust_s_a_za_z0_0ceab34d7531c2dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0ceab34d7531c2dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0ceab34d7531c2dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0ceab34d7531c2dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0ceab34d7531c2dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0ceab34d7531c2dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0ceab34d7531c2dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0ceab34d7531c2dd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0ceab34d7531c2dd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0ceab34d7531c2dd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0ceab34d7531c2dd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0ceab34d7531c2dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0ceab34d7531c2dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0ceab34d7531c2dd)]
    fn rust_0ceab34d7531c2dd(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0ceab34d7531c2dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0ceab34d7531c2dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0CEAB34D7531C2DD,
        GROUP_NAME,
        "count_rust_s_a_za_z0_0ceab34d7531c2dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0ceab34d7531c2dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0ceab34d7531c2dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0ceab34d7531c2dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0ceab34d7531c2dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0ceab34d7531c2dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0ceab34d7531c2dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0ceab34d7531c2dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0ceab34d7531c2dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0ceab34d7531c2dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0ceab34d7531c2dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0ceab34d7531c2dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0ceab34d7531c2dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0ceab34d7531c2dd)]
    fn reference_0ceab34d7531c2dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0ceab34d7531c2dd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a0afb2d8a6090c5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_A0AFB2D8A6090C5C, GROUP_NAME, "count_pcre_s_s_a0afb2d8a6090c5c")]
    #[bench::empty(args = (0usize), setup = setup_native_a0afb2d8a6090c5c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a0afb2d8a6090c5c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a0afb2d8a6090c5c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a0afb2d8a6090c5c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a0afb2d8a6090c5c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a0afb2d8a6090c5c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a0afb2d8a6090c5c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a0afb2d8a6090c5c)]
    #[bench::space_run(args = (8usize), setup = setup_native_a0afb2d8a6090c5c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a0afb2d8a6090c5c)]
    #[bench::alternating(args = (10usize), setup = setup_native_a0afb2d8a6090c5c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a0afb2d8a6090c5c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a0afb2d8a6090c5c)]
    fn native_a0afb2d8a6090c5c(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a0afb2d8a6090c5c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a0afb2d8a6090c5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A0AFB2D8A6090C5C, GROUP_NAME, "count_rust_s_s_a0afb2d8a6090c5c")]
    #[bench::empty(args = (0usize), setup = setup_rust_a0afb2d8a6090c5c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a0afb2d8a6090c5c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a0afb2d8a6090c5c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a0afb2d8a6090c5c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a0afb2d8a6090c5c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a0afb2d8a6090c5c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a0afb2d8a6090c5c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a0afb2d8a6090c5c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a0afb2d8a6090c5c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a0afb2d8a6090c5c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a0afb2d8a6090c5c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a0afb2d8a6090c5c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a0afb2d8a6090c5c)]
    fn rust_a0afb2d8a6090c5c(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a0afb2d8a6090c5c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a0afb2d8a6090c5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A0AFB2D8A6090C5C,
        GROUP_NAME,
        "count_rust_s_s_a0afb2d8a6090c5c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a0afb2d8a6090c5c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a0afb2d8a6090c5c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a0afb2d8a6090c5c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a0afb2d8a6090c5c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a0afb2d8a6090c5c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a0afb2d8a6090c5c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a0afb2d8a6090c5c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a0afb2d8a6090c5c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a0afb2d8a6090c5c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a0afb2d8a6090c5c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a0afb2d8a6090c5c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a0afb2d8a6090c5c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a0afb2d8a6090c5c)]
    fn reference_a0afb2d8a6090c5c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a0afb2d8a6090c5c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_67f9645f8aeb581b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_67F9645F8AEB581B,
        GROUP_NAME,
        "count_pcre_s_d_s_sequences_67f9645f8aeb581b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_67f9645f8aeb581b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_67f9645f8aeb581b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_67f9645f8aeb581b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_67f9645f8aeb581b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_67f9645f8aeb581b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_67f9645f8aeb581b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_67f9645f8aeb581b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_67f9645f8aeb581b)]
    #[bench::space_run(args = (8usize), setup = setup_native_67f9645f8aeb581b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_67f9645f8aeb581b)]
    #[bench::alternating(args = (10usize), setup = setup_native_67f9645f8aeb581b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_67f9645f8aeb581b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_67f9645f8aeb581b)]
    fn native_67f9645f8aeb581b(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_67f9645f8aeb581b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_67f9645f8aeb581b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_67F9645F8AEB581B,
        GROUP_NAME,
        "count_rust_s_d_s_sequences_67f9645f8aeb581b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_67f9645f8aeb581b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_67f9645f8aeb581b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_67f9645f8aeb581b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_67f9645f8aeb581b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_67f9645f8aeb581b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_67f9645f8aeb581b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_67f9645f8aeb581b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_67f9645f8aeb581b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_67f9645f8aeb581b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_67f9645f8aeb581b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_67f9645f8aeb581b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_67f9645f8aeb581b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_67f9645f8aeb581b)]
    fn rust_67f9645f8aeb581b(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_67f9645f8aeb581b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_67f9645f8aeb581b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_67F9645F8AEB581B,
        GROUP_NAME,
        "count_rust_s_d_s_sequences_67f9645f8aeb581b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_67f9645f8aeb581b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_67f9645f8aeb581b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_67f9645f8aeb581b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_67f9645f8aeb581b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_67f9645f8aeb581b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_67f9645f8aeb581b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_67f9645f8aeb581b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_67f9645f8aeb581b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_67f9645f8aeb581b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_67f9645f8aeb581b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_67f9645f8aeb581b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_67f9645f8aeb581b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_67f9645f8aeb581b)]
    fn reference_67f9645f8aeb581b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_67f9645f8aeb581b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_40915ad2bf8332d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_40915AD2BF8332D2,
        GROUP_NAME,
        "count_pcre_s_s_s_s_40915ad2bf8332d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_40915ad2bf8332d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_40915ad2bf8332d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_40915ad2bf8332d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_40915ad2bf8332d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_40915ad2bf8332d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_40915ad2bf8332d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_40915ad2bf8332d2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_40915ad2bf8332d2)]
    #[bench::space_run(args = (8usize), setup = setup_native_40915ad2bf8332d2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_40915ad2bf8332d2)]
    #[bench::alternating(args = (10usize), setup = setup_native_40915ad2bf8332d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_40915ad2bf8332d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_40915ad2bf8332d2)]
    fn native_40915ad2bf8332d2(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_40915ad2bf8332d2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_40915ad2bf8332d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_40915AD2BF8332D2,
        GROUP_NAME,
        "count_rust_s_s_s_s_40915ad2bf8332d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_40915ad2bf8332d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_40915ad2bf8332d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_40915ad2bf8332d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_40915ad2bf8332d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_40915ad2bf8332d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_40915ad2bf8332d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_40915ad2bf8332d2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_40915ad2bf8332d2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_40915ad2bf8332d2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_40915ad2bf8332d2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_40915ad2bf8332d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_40915ad2bf8332d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_40915ad2bf8332d2)]
    fn rust_40915ad2bf8332d2(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_40915ad2bf8332d2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_40915ad2bf8332d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_40915AD2BF8332D2,
        GROUP_NAME,
        "count_rust_s_s_s_s_40915ad2bf8332d2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_40915ad2bf8332d2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_40915ad2bf8332d2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_40915ad2bf8332d2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_40915ad2bf8332d2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_40915ad2bf8332d2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_40915ad2bf8332d2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_40915ad2bf8332d2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_40915ad2bf8332d2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_40915ad2bf8332d2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_40915ad2bf8332d2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_40915ad2bf8332d2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_40915ad2bf8332d2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_40915ad2bf8332d2)]
    fn reference_40915ad2bf8332d2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_40915ad2bf8332d2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4b68bf13083cd45c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4B68BF13083CD45C,
        GROUP_NAME,
        "count_rust_d_s_s_s_4b68bf13083cd45c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4b68bf13083cd45c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4b68bf13083cd45c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4b68bf13083cd45c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4b68bf13083cd45c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4b68bf13083cd45c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4b68bf13083cd45c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4b68bf13083cd45c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4b68bf13083cd45c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4b68bf13083cd45c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4b68bf13083cd45c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4b68bf13083cd45c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4b68bf13083cd45c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4b68bf13083cd45c)]
    fn rust_4b68bf13083cd45c(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4b68bf13083cd45c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4b68bf13083cd45c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4B68BF13083CD45C,
        GROUP_NAME,
        "count_rust_d_s_s_s_4b68bf13083cd45c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4b68bf13083cd45c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4b68bf13083cd45c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4b68bf13083cd45c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4b68bf13083cd45c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4b68bf13083cd45c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4b68bf13083cd45c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4b68bf13083cd45c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4b68bf13083cd45c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4b68bf13083cd45c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4b68bf13083cd45c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4b68bf13083cd45c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4b68bf13083cd45c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4b68bf13083cd45c)]
    fn reference_4b68bf13083cd45c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4b68bf13083cd45c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_34e894afb52a9360(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_34E894AFB52A9360,
        GROUP_NAME,
        "count_rust_pattern_34e894afb52a9360"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_34e894afb52a9360)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_34e894afb52a9360)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_34e894afb52a9360)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_34e894afb52a9360)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_34e894afb52a9360)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_34e894afb52a9360)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_34e894afb52a9360)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_34e894afb52a9360)]
    #[bench::space_run(args = (8usize), setup = setup_rust_34e894afb52a9360)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_34e894afb52a9360)]
    #[bench::alternating(args = (10usize), setup = setup_rust_34e894afb52a9360)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_34e894afb52a9360)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_34e894afb52a9360)]
    fn rust_34e894afb52a9360(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_34e894afb52a9360"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_34e894afb52a9360(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_34E894AFB52A9360,
        GROUP_NAME,
        "count_rust_pattern_34e894afb52a9360"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_34e894afb52a9360)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_34e894afb52a9360)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_34e894afb52a9360)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_34e894afb52a9360)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_34e894afb52a9360)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_34e894afb52a9360)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_34e894afb52a9360)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_34e894afb52a9360)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_34e894afb52a9360)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_34e894afb52a9360)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_34e894afb52a9360)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_34e894afb52a9360)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_34e894afb52a9360)]
    fn reference_34e894afb52a9360(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_34e894afb52a9360"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e2a679c99c8a4306(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E2A679C99C8A4306,
        GROUP_NAME,
        "count_rust_d_d_e_d_e2a679c99c8a4306"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e2a679c99c8a4306)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e2a679c99c8a4306)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e2a679c99c8a4306)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e2a679c99c8a4306)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e2a679c99c8a4306)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e2a679c99c8a4306)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e2a679c99c8a4306)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e2a679c99c8a4306)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e2a679c99c8a4306)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e2a679c99c8a4306)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e2a679c99c8a4306)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e2a679c99c8a4306)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e2a679c99c8a4306)]
    fn rust_e2a679c99c8a4306(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e2a679c99c8a4306"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e2a679c99c8a4306(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E2A679C99C8A4306,
        GROUP_NAME,
        "count_rust_d_d_e_d_e2a679c99c8a4306"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e2a679c99c8a4306)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e2a679c99c8a4306)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e2a679c99c8a4306)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e2a679c99c8a4306)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e2a679c99c8a4306)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e2a679c99c8a4306)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e2a679c99c8a4306)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e2a679c99c8a4306)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e2a679c99c8a4306)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e2a679c99c8a4306)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e2a679c99c8a4306)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e2a679c99c8a4306)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e2a679c99c8a4306)]
    fn reference_e2a679c99c8a4306(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e2a679c99c8a4306"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0e69188d7ece30f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0E69188D7ECE30F8, GROUP_NAME, "count_rust_w_w_0e69188d7ece30f8")]
    #[bench::empty(args = (0usize), setup = setup_rust_0e69188d7ece30f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0e69188d7ece30f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0e69188d7ece30f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0e69188d7ece30f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0e69188d7ece30f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0e69188d7ece30f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0e69188d7ece30f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0e69188d7ece30f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0e69188d7ece30f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0e69188d7ece30f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0e69188d7ece30f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0e69188d7ece30f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0e69188d7ece30f8)]
    fn rust_0e69188d7ece30f8(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0e69188d7ece30f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0e69188d7ece30f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0E69188D7ECE30F8,
        GROUP_NAME,
        "count_rust_w_w_0e69188d7ece30f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0e69188d7ece30f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0e69188d7ece30f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0e69188d7ece30f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0e69188d7ece30f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0e69188d7ece30f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0e69188d7ece30f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0e69188d7ece30f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0e69188d7ece30f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0e69188d7ece30f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0e69188d7ece30f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0e69188d7ece30f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0e69188d7ece30f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0e69188d7ece30f8)]
    fn reference_0e69188d7ece30f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0e69188d7ece30f8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2c989fe6575f68bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2C989FE6575F68BF,
        GROUP_NAME,
        "count_pcre_s_sessionid_s_2c989fe6575f68bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2c989fe6575f68bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2c989fe6575f68bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2c989fe6575f68bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2c989fe6575f68bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2c989fe6575f68bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2c989fe6575f68bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2c989fe6575f68bf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2c989fe6575f68bf)]
    #[bench::space_run(args = (8usize), setup = setup_native_2c989fe6575f68bf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2c989fe6575f68bf)]
    #[bench::alternating(args = (10usize), setup = setup_native_2c989fe6575f68bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2c989fe6575f68bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2c989fe6575f68bf)]
    fn native_2c989fe6575f68bf(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2c989fe6575f68bf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2c989fe6575f68bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2C989FE6575F68BF,
        GROUP_NAME,
        "count_rust_s_sessionid_s_2c989fe6575f68bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2c989fe6575f68bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2c989fe6575f68bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2c989fe6575f68bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2c989fe6575f68bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2c989fe6575f68bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2c989fe6575f68bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2c989fe6575f68bf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2c989fe6575f68bf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2c989fe6575f68bf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2c989fe6575f68bf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2c989fe6575f68bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2c989fe6575f68bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2c989fe6575f68bf)]
    fn rust_2c989fe6575f68bf(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2c989fe6575f68bf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2c989fe6575f68bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2C989FE6575F68BF,
        GROUP_NAME,
        "count_rust_s_sessionid_s_2c989fe6575f68bf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2c989fe6575f68bf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2c989fe6575f68bf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2c989fe6575f68bf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2c989fe6575f68bf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2c989fe6575f68bf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2c989fe6575f68bf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2c989fe6575f68bf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2c989fe6575f68bf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2c989fe6575f68bf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2c989fe6575f68bf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2c989fe6575f68bf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2c989fe6575f68bf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2c989fe6575f68bf)]
    fn reference_2c989fe6575f68bf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2c989fe6575f68bf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5b8879fb2faba95b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5B8879FB2FABA95B,
        GROUP_NAME,
        "count_rust_gemspec_rz_5b8879fb2faba95b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5b8879fb2faba95b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5b8879fb2faba95b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5b8879fb2faba95b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5b8879fb2faba95b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5b8879fb2faba95b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5b8879fb2faba95b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5b8879fb2faba95b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5b8879fb2faba95b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5b8879fb2faba95b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5b8879fb2faba95b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5b8879fb2faba95b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5b8879fb2faba95b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5b8879fb2faba95b)]
    fn rust_5b8879fb2faba95b(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5b8879fb2faba95b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5b8879fb2faba95b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5B8879FB2FABA95B,
        GROUP_NAME,
        "count_rust_gemspec_rz_5b8879fb2faba95b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5b8879fb2faba95b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5b8879fb2faba95b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5b8879fb2faba95b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5b8879fb2faba95b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5b8879fb2faba95b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5b8879fb2faba95b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5b8879fb2faba95b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5b8879fb2faba95b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5b8879fb2faba95b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5b8879fb2faba95b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5b8879fb2faba95b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5b8879fb2faba95b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5b8879fb2faba95b)]
    fn reference_5b8879fb2faba95b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5b8879fb2faba95b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ae0f417e68c4ed77(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AE0F417E68C4ED77, GROUP_NAME, "count_rust_w_gif_ae0f417e68c4ed77")]
    #[bench::empty(args = (0usize), setup = setup_rust_ae0f417e68c4ed77)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ae0f417e68c4ed77)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ae0f417e68c4ed77)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ae0f417e68c4ed77)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ae0f417e68c4ed77)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ae0f417e68c4ed77)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ae0f417e68c4ed77)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ae0f417e68c4ed77)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ae0f417e68c4ed77)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ae0f417e68c4ed77)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ae0f417e68c4ed77)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ae0f417e68c4ed77)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ae0f417e68c4ed77)]
    fn rust_ae0f417e68c4ed77(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ae0f417e68c4ed77"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ae0f417e68c4ed77(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AE0F417E68C4ED77,
        GROUP_NAME,
        "count_rust_w_gif_ae0f417e68c4ed77"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ae0f417e68c4ed77)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ae0f417e68c4ed77)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ae0f417e68c4ed77)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ae0f417e68c4ed77)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ae0f417e68c4ed77)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ae0f417e68c4ed77)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ae0f417e68c4ed77)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ae0f417e68c4ed77)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ae0f417e68c4ed77)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ae0f417e68c4ed77)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ae0f417e68c4ed77)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ae0f417e68c4ed77)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ae0f417e68c4ed77)]
    fn reference_ae0f417e68c4ed77(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ae0f417e68c4ed77"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b2bc51ad801dd152(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B2BC51AD801DD152,
        GROUP_NAME,
        "count_rust_s_auto_increment_0_b2bc51ad801dd152"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b2bc51ad801dd152)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b2bc51ad801dd152)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b2bc51ad801dd152)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b2bc51ad801dd152)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b2bc51ad801dd152)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b2bc51ad801dd152)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b2bc51ad801dd152)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b2bc51ad801dd152)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b2bc51ad801dd152)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b2bc51ad801dd152)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b2bc51ad801dd152)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b2bc51ad801dd152)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b2bc51ad801dd152)]
    fn rust_b2bc51ad801dd152(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b2bc51ad801dd152"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b2bc51ad801dd152(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B2BC51AD801DD152,
        GROUP_NAME,
        "count_rust_s_auto_increment_0_b2bc51ad801dd152"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b2bc51ad801dd152)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b2bc51ad801dd152)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b2bc51ad801dd152)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b2bc51ad801dd152)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b2bc51ad801dd152)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b2bc51ad801dd152)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b2bc51ad801dd152)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b2bc51ad801dd152)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b2bc51ad801dd152)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b2bc51ad801dd152)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b2bc51ad801dd152)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b2bc51ad801dd152)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b2bc51ad801dd152)]
    fn reference_b2bc51ad801dd152(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b2bc51ad801dd152"
        );
        std::hint::black_box(result)
    }
    fn setup_native_58de9a26edb44612(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_58DE9A26EDB44612,
        GROUP_NAME,
        "count_pcre_s_default_s_w_58de9a26edb44612"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_58de9a26edb44612)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_58de9a26edb44612)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_58de9a26edb44612)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_58de9a26edb44612)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_58de9a26edb44612)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_58de9a26edb44612)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_58de9a26edb44612)]
    #[bench::zero_run(args = (7usize), setup = setup_native_58de9a26edb44612)]
    #[bench::space_run(args = (8usize), setup = setup_native_58de9a26edb44612)]
    #[bench::newline_run(args = (9usize), setup = setup_native_58de9a26edb44612)]
    #[bench::alternating(args = (10usize), setup = setup_native_58de9a26edb44612)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_58de9a26edb44612)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_58de9a26edb44612)]
    fn native_58de9a26edb44612(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_58de9a26edb44612"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_58de9a26edb44612(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_58DE9A26EDB44612,
        GROUP_NAME,
        "count_rust_s_default_s_w_58de9a26edb44612"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_58de9a26edb44612)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_58de9a26edb44612)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_58de9a26edb44612)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_58de9a26edb44612)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_58de9a26edb44612)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_58de9a26edb44612)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_58de9a26edb44612)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_58de9a26edb44612)]
    #[bench::space_run(args = (8usize), setup = setup_rust_58de9a26edb44612)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_58de9a26edb44612)]
    #[bench::alternating(args = (10usize), setup = setup_rust_58de9a26edb44612)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_58de9a26edb44612)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_58de9a26edb44612)]
    fn rust_58de9a26edb44612(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_58de9a26edb44612"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_58de9a26edb44612(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_58DE9A26EDB44612,
        GROUP_NAME,
        "count_rust_s_default_s_w_58de9a26edb44612"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_58de9a26edb44612)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_58de9a26edb44612)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_58de9a26edb44612)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_58de9a26edb44612)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_58de9a26edb44612)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_58de9a26edb44612)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_58de9a26edb44612)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_58de9a26edb44612)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_58de9a26edb44612)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_58de9a26edb44612)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_58de9a26edb44612)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_58de9a26edb44612)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_58de9a26edb44612)]
    fn reference_58de9a26edb44612(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_58de9a26edb44612"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5835576462024fd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5835576462024FD0,
        GROUP_NAME,
        "count_pcre_s_extends_s_class_5835576462024fd0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5835576462024fd0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5835576462024fd0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5835576462024fd0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5835576462024fd0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5835576462024fd0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5835576462024fd0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5835576462024fd0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5835576462024fd0)]
    #[bench::space_run(args = (8usize), setup = setup_native_5835576462024fd0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5835576462024fd0)]
    #[bench::alternating(args = (10usize), setup = setup_native_5835576462024fd0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5835576462024fd0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5835576462024fd0)]
    fn native_5835576462024fd0(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5835576462024fd0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5835576462024fd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5835576462024FD0,
        GROUP_NAME,
        "count_rust_s_extends_s_class_5835576462024fd0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5835576462024fd0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5835576462024fd0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5835576462024fd0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5835576462024fd0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5835576462024fd0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5835576462024fd0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5835576462024fd0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5835576462024fd0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5835576462024fd0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5835576462024fd0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5835576462024fd0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5835576462024fd0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5835576462024fd0)]
    fn rust_5835576462024fd0(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5835576462024fd0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5835576462024fd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5835576462024FD0,
        GROUP_NAME,
        "count_rust_s_extends_s_class_5835576462024fd0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5835576462024fd0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5835576462024fd0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5835576462024fd0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5835576462024fd0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5835576462024fd0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5835576462024fd0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5835576462024fd0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5835576462024fd0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5835576462024fd0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5835576462024fd0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5835576462024fd0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5835576462024fd0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5835576462024fd0)]
    fn reference_5835576462024fd0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5835576462024fd0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_63c616cb51b9249b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_63C616CB51B9249B,
        GROUP_NAME,
        "count_pcre_s_translate_s_63c616cb51b9249b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_63c616cb51b9249b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_63c616cb51b9249b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_63c616cb51b9249b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_63c616cb51b9249b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_63c616cb51b9249b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_63c616cb51b9249b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_63c616cb51b9249b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_63c616cb51b9249b)]
    #[bench::space_run(args = (8usize), setup = setup_native_63c616cb51b9249b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_63c616cb51b9249b)]
    #[bench::alternating(args = (10usize), setup = setup_native_63c616cb51b9249b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_63c616cb51b9249b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_63c616cb51b9249b)]
    fn native_63c616cb51b9249b(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_63c616cb51b9249b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_63c616cb51b9249b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_63C616CB51B9249B,
        GROUP_NAME,
        "count_rust_s_translate_s_63c616cb51b9249b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_63c616cb51b9249b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_63c616cb51b9249b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_63c616cb51b9249b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_63c616cb51b9249b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_63c616cb51b9249b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_63c616cb51b9249b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_63c616cb51b9249b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_63c616cb51b9249b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_63c616cb51b9249b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_63c616cb51b9249b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_63c616cb51b9249b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_63c616cb51b9249b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_63c616cb51b9249b)]
    fn rust_63c616cb51b9249b(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_63c616cb51b9249b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_63c616cb51b9249b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_63C616CB51B9249B,
        GROUP_NAME,
        "count_rust_s_translate_s_63c616cb51b9249b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_63c616cb51b9249b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_63c616cb51b9249b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_63c616cb51b9249b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_63c616cb51b9249b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_63c616cb51b9249b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_63c616cb51b9249b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_63c616cb51b9249b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_63c616cb51b9249b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_63c616cb51b9249b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_63c616cb51b9249b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_63c616cb51b9249b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_63c616cb51b9249b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_63c616cb51b9249b)]
    fn reference_63c616cb51b9249b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_63c616cb51b9249b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_098af985140694bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_098AF985140694BD,
        GROUP_NAME,
        "count_rust_pattern_098af985140694bd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_098af985140694bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_098af985140694bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_098af985140694bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_098af985140694bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_098af985140694bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_098af985140694bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_098af985140694bd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_098af985140694bd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_098af985140694bd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_098af985140694bd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_098af985140694bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_098af985140694bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_098af985140694bd)]
    fn rust_098af985140694bd(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_098af985140694bd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_098af985140694bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_098AF985140694BD,
        GROUP_NAME,
        "count_rust_pattern_098af985140694bd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_098af985140694bd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_098af985140694bd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_098af985140694bd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_098af985140694bd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_098af985140694bd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_098af985140694bd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_098af985140694bd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_098af985140694bd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_098af985140694bd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_098af985140694bd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_098af985140694bd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_098af985140694bd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_098af985140694bd)]
    fn reference_098af985140694bd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_098af985140694bd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_40f5d813a6133a58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_40F5D813A6133A58,
        GROUP_NAME,
        "count_pcre_s_t_for_s_40f5d813a6133a58"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_40f5d813a6133a58)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_40f5d813a6133a58)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_40f5d813a6133a58)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_40f5d813a6133a58)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_40f5d813a6133a58)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_40f5d813a6133a58)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_40f5d813a6133a58)]
    #[bench::zero_run(args = (7usize), setup = setup_native_40f5d813a6133a58)]
    #[bench::space_run(args = (8usize), setup = setup_native_40f5d813a6133a58)]
    #[bench::newline_run(args = (9usize), setup = setup_native_40f5d813a6133a58)]
    #[bench::alternating(args = (10usize), setup = setup_native_40f5d813a6133a58)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_40f5d813a6133a58)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_40f5d813a6133a58)]
    fn native_40f5d813a6133a58(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_40f5d813a6133a58"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_40f5d813a6133a58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_40F5D813A6133A58,
        GROUP_NAME,
        "count_rust_s_t_for_s_40f5d813a6133a58"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_40f5d813a6133a58)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_40f5d813a6133a58)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_40f5d813a6133a58)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_40f5d813a6133a58)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_40f5d813a6133a58)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_40f5d813a6133a58)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_40f5d813a6133a58)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_40f5d813a6133a58)]
    #[bench::space_run(args = (8usize), setup = setup_rust_40f5d813a6133a58)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_40f5d813a6133a58)]
    #[bench::alternating(args = (10usize), setup = setup_rust_40f5d813a6133a58)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_40f5d813a6133a58)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_40f5d813a6133a58)]
    fn rust_40f5d813a6133a58(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_40f5d813a6133a58"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_40f5d813a6133a58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_40F5D813A6133A58,
        GROUP_NAME,
        "count_rust_s_t_for_s_40f5d813a6133a58"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_40f5d813a6133a58)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_40f5d813a6133a58)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_40f5d813a6133a58)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_40f5d813a6133a58)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_40f5d813a6133a58)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_40f5d813a6133a58)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_40f5d813a6133a58)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_40f5d813a6133a58)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_40f5d813a6133a58)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_40f5d813a6133a58)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_40f5d813a6133a58)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_40f5d813a6133a58)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_40f5d813a6133a58)]
    fn reference_40f5d813a6133a58(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_40f5d813a6133a58"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e2f1e155e8f3edce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E2F1E155E8F3EDCE,
        GROUP_NAME,
        "count_pcre_s_check_s_e2f1e155e8f3edce"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e2f1e155e8f3edce)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e2f1e155e8f3edce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e2f1e155e8f3edce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e2f1e155e8f3edce)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e2f1e155e8f3edce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e2f1e155e8f3edce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e2f1e155e8f3edce)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e2f1e155e8f3edce)]
    #[bench::space_run(args = (8usize), setup = setup_native_e2f1e155e8f3edce)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e2f1e155e8f3edce)]
    #[bench::alternating(args = (10usize), setup = setup_native_e2f1e155e8f3edce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e2f1e155e8f3edce)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e2f1e155e8f3edce)]
    fn native_e2f1e155e8f3edce(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e2f1e155e8f3edce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e2f1e155e8f3edce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E2F1E155E8F3EDCE,
        GROUP_NAME,
        "count_rust_s_check_s_e2f1e155e8f3edce"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e2f1e155e8f3edce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e2f1e155e8f3edce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e2f1e155e8f3edce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e2f1e155e8f3edce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e2f1e155e8f3edce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e2f1e155e8f3edce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e2f1e155e8f3edce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e2f1e155e8f3edce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e2f1e155e8f3edce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e2f1e155e8f3edce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e2f1e155e8f3edce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e2f1e155e8f3edce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e2f1e155e8f3edce)]
    fn rust_e2f1e155e8f3edce(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e2f1e155e8f3edce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e2f1e155e8f3edce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E2F1E155E8F3EDCE,
        GROUP_NAME,
        "count_rust_s_check_s_e2f1e155e8f3edce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e2f1e155e8f3edce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e2f1e155e8f3edce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e2f1e155e8f3edce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e2f1e155e8f3edce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e2f1e155e8f3edce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e2f1e155e8f3edce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e2f1e155e8f3edce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e2f1e155e8f3edce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e2f1e155e8f3edce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e2f1e155e8f3edce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e2f1e155e8f3edce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e2f1e155e8f3edce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e2f1e155e8f3edce)]
    fn reference_e2f1e155e8f3edce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e2f1e155e8f3edce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c94bb1d705e71a69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C94BB1D705E71A69,
        GROUP_NAME,
        "count_rust_s_not_s_null_c94bb1d705e71a69"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c94bb1d705e71a69)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c94bb1d705e71a69)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c94bb1d705e71a69)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c94bb1d705e71a69)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c94bb1d705e71a69)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c94bb1d705e71a69)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c94bb1d705e71a69)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c94bb1d705e71a69)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c94bb1d705e71a69)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c94bb1d705e71a69)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c94bb1d705e71a69)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c94bb1d705e71a69)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c94bb1d705e71a69)]
    fn rust_c94bb1d705e71a69(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c94bb1d705e71a69"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c94bb1d705e71a69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C94BB1D705E71A69,
        GROUP_NAME,
        "count_rust_s_not_s_null_c94bb1d705e71a69"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c94bb1d705e71a69)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c94bb1d705e71a69)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c94bb1d705e71a69)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c94bb1d705e71a69)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c94bb1d705e71a69)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c94bb1d705e71a69)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c94bb1d705e71a69)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c94bb1d705e71a69)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c94bb1d705e71a69)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c94bb1d705e71a69)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c94bb1d705e71a69)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c94bb1d705e71a69)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c94bb1d705e71a69)]
    fn reference_c94bb1d705e71a69(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c94bb1d705e71a69"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8929ab51905653c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8929AB51905653C2,
        GROUP_NAME,
        "count_rust_issue_d_8929ab51905653c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8929ab51905653c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8929ab51905653c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8929ab51905653c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8929ab51905653c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8929ab51905653c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8929ab51905653c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8929ab51905653c2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8929ab51905653c2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8929ab51905653c2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8929ab51905653c2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8929ab51905653c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8929ab51905653c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8929ab51905653c2)]
    fn rust_8929ab51905653c2(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8929ab51905653c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8929ab51905653c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8929AB51905653C2,
        GROUP_NAME,
        "count_rust_issue_d_8929ab51905653c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8929ab51905653c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8929ab51905653c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8929ab51905653c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8929ab51905653c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8929ab51905653c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8929ab51905653c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8929ab51905653c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8929ab51905653c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8929ab51905653c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8929ab51905653c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8929ab51905653c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8929ab51905653c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8929ab51905653c2)]
    fn reference_8929ab51905653c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8929ab51905653c2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_af36bf00b51d49fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AF36BF00B51D49FE,
        GROUP_NAME,
        "count_rust_pattern_af36bf00b51d49fe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_af36bf00b51d49fe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_af36bf00b51d49fe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_af36bf00b51d49fe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_af36bf00b51d49fe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_af36bf00b51d49fe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_af36bf00b51d49fe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_af36bf00b51d49fe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_af36bf00b51d49fe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_af36bf00b51d49fe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_af36bf00b51d49fe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_af36bf00b51d49fe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_af36bf00b51d49fe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_af36bf00b51d49fe)]
    fn rust_af36bf00b51d49fe(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_af36bf00b51d49fe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af36bf00b51d49fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF36BF00B51D49FE,
        GROUP_NAME,
        "count_rust_pattern_af36bf00b51d49fe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af36bf00b51d49fe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af36bf00b51d49fe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af36bf00b51d49fe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af36bf00b51d49fe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af36bf00b51d49fe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af36bf00b51d49fe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af36bf00b51d49fe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af36bf00b51d49fe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af36bf00b51d49fe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af36bf00b51d49fe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af36bf00b51d49fe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af36bf00b51d49fe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af36bf00b51d49fe)]
    fn reference_af36bf00b51d49fe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af36bf00b51d49fe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_652b6690436d7653(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_652B6690436D7653,
        GROUP_NAME,
        "count_rust_authors_id_w_w_652b6690436d7653"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_652b6690436d7653)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_652b6690436d7653)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_652b6690436d7653)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_652b6690436d7653)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_652b6690436d7653)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_652b6690436d7653)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_652b6690436d7653)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_652b6690436d7653)]
    #[bench::space_run(args = (8usize), setup = setup_rust_652b6690436d7653)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_652b6690436d7653)]
    #[bench::alternating(args = (10usize), setup = setup_rust_652b6690436d7653)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_652b6690436d7653)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_652b6690436d7653)]
    fn rust_652b6690436d7653(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_652b6690436d7653"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_652b6690436d7653(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_652B6690436D7653,
        GROUP_NAME,
        "count_rust_authors_id_w_w_652b6690436d7653"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_652b6690436d7653)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_652b6690436d7653)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_652b6690436d7653)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_652b6690436d7653)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_652b6690436d7653)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_652b6690436d7653)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_652b6690436d7653)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_652b6690436d7653)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_652b6690436d7653)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_652b6690436d7653)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_652b6690436d7653)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_652b6690436d7653)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_652b6690436d7653)]
    fn reference_652b6690436d7653(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_652b6690436d7653"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9afdd40c7f4c761a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9AFDD40C7F4C761A,
        GROUP_NAME,
        "count_pcre_s_3_s_s_9afdd40c7f4c761a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9afdd40c7f4c761a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9afdd40c7f4c761a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9afdd40c7f4c761a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9afdd40c7f4c761a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9afdd40c7f4c761a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9afdd40c7f4c761a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9afdd40c7f4c761a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9afdd40c7f4c761a)]
    #[bench::space_run(args = (8usize), setup = setup_native_9afdd40c7f4c761a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9afdd40c7f4c761a)]
    #[bench::alternating(args = (10usize), setup = setup_native_9afdd40c7f4c761a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9afdd40c7f4c761a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9afdd40c7f4c761a)]
    fn native_9afdd40c7f4c761a(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9afdd40c7f4c761a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9afdd40c7f4c761a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9AFDD40C7F4C761A,
        GROUP_NAME,
        "count_rust_s_3_s_s_9afdd40c7f4c761a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9afdd40c7f4c761a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9afdd40c7f4c761a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9afdd40c7f4c761a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9afdd40c7f4c761a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9afdd40c7f4c761a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9afdd40c7f4c761a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9afdd40c7f4c761a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9afdd40c7f4c761a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9afdd40c7f4c761a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9afdd40c7f4c761a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9afdd40c7f4c761a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9afdd40c7f4c761a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9afdd40c7f4c761a)]
    fn rust_9afdd40c7f4c761a(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9afdd40c7f4c761a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9afdd40c7f4c761a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9AFDD40C7F4C761A,
        GROUP_NAME,
        "count_rust_s_3_s_s_9afdd40c7f4c761a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9afdd40c7f4c761a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9afdd40c7f4c761a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9afdd40c7f4c761a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9afdd40c7f4c761a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9afdd40c7f4c761a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9afdd40c7f4c761a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9afdd40c7f4c761a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9afdd40c7f4c761a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9afdd40c7f4c761a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9afdd40c7f4c761a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9afdd40c7f4c761a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9afdd40c7f4c761a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9afdd40c7f4c761a)]
    fn reference_9afdd40c7f4c761a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9afdd40c7f4c761a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_59d7c1389480bf49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_59D7C1389480BF49,
        GROUP_NAME,
        "count_pcre_unicode_wrap_text_value_59d7c1389480bf49"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_59d7c1389480bf49)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_59d7c1389480bf49)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_59d7c1389480bf49)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_59d7c1389480bf49)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_59d7c1389480bf49)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_59d7c1389480bf49)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_59d7c1389480bf49)]
    #[bench::zero_run(args = (7usize), setup = setup_native_59d7c1389480bf49)]
    #[bench::space_run(args = (8usize), setup = setup_native_59d7c1389480bf49)]
    #[bench::newline_run(args = (9usize), setup = setup_native_59d7c1389480bf49)]
    #[bench::alternating(args = (10usize), setup = setup_native_59d7c1389480bf49)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_59d7c1389480bf49)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_59d7c1389480bf49)]
    fn native_59d7c1389480bf49(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_59d7c1389480bf49"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_59d7c1389480bf49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_59D7C1389480BF49,
        GROUP_NAME,
        "count_rust_unicode_wrap_text_value_59d7c1389480bf49"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_59d7c1389480bf49)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_59d7c1389480bf49)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_59d7c1389480bf49)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_59d7c1389480bf49)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_59d7c1389480bf49)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_59d7c1389480bf49)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_59d7c1389480bf49)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_59d7c1389480bf49)]
    #[bench::space_run(args = (8usize), setup = setup_rust_59d7c1389480bf49)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_59d7c1389480bf49)]
    #[bench::alternating(args = (10usize), setup = setup_rust_59d7c1389480bf49)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_59d7c1389480bf49)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_59d7c1389480bf49)]
    fn rust_59d7c1389480bf49(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_59d7c1389480bf49"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_59d7c1389480bf49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_59D7C1389480BF49,
        GROUP_NAME,
        "count_rust_unicode_wrap_text_value_59d7c1389480bf49"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_59d7c1389480bf49)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_59d7c1389480bf49)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_59d7c1389480bf49)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_59d7c1389480bf49)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_59d7c1389480bf49)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_59d7c1389480bf49)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_59d7c1389480bf49)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_59d7c1389480bf49)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_59d7c1389480bf49)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_59d7c1389480bf49)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_59d7c1389480bf49)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_59d7c1389480bf49)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_59d7c1389480bf49)]
    fn reference_59d7c1389480bf49(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_59d7c1389480bf49"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8159f206e403744f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8159F206E403744F,
        GROUP_NAME,
        "count_pcre_x20_x7f_16_x20_8159f206e403744f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8159f206e403744f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8159f206e403744f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8159f206e403744f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8159f206e403744f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8159f206e403744f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8159f206e403744f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8159f206e403744f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8159f206e403744f)]
    #[bench::space_run(args = (8usize), setup = setup_native_8159f206e403744f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8159f206e403744f)]
    #[bench::alternating(args = (10usize), setup = setup_native_8159f206e403744f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8159f206e403744f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8159f206e403744f)]
    fn native_8159f206e403744f(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8159f206e403744f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8159f206e403744f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8159F206E403744F,
        GROUP_NAME,
        "count_rust_x20_x7f_16_x20_8159f206e403744f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8159f206e403744f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8159f206e403744f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8159f206e403744f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8159f206e403744f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8159f206e403744f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8159f206e403744f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8159f206e403744f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8159f206e403744f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8159f206e403744f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8159f206e403744f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8159f206e403744f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8159f206e403744f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8159f206e403744f)]
    fn rust_8159f206e403744f(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8159f206e403744f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8159f206e403744f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8159F206E403744F,
        GROUP_NAME,
        "count_rust_x20_x7f_16_x20_8159f206e403744f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8159f206e403744f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8159f206e403744f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8159f206e403744f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8159f206e403744f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8159f206e403744f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8159f206e403744f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8159f206e403744f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8159f206e403744f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8159f206e403744f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8159f206e403744f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8159f206e403744f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8159f206e403744f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8159f206e403744f)]
    fn reference_8159f206e403744f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8159f206e403744f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_27e1a59e494146a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_27E1A59E494146A5, GROUP_NAME, "count_rust_2_27e1a59e494146a5")]
    #[bench::empty(args = (0usize), setup = setup_rust_27e1a59e494146a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_27e1a59e494146a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_27e1a59e494146a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_27e1a59e494146a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_27e1a59e494146a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_27e1a59e494146a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_27e1a59e494146a5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_27e1a59e494146a5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_27e1a59e494146a5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_27e1a59e494146a5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_27e1a59e494146a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_27e1a59e494146a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_27e1a59e494146a5)]
    fn rust_27e1a59e494146a5(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_27e1a59e494146a5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_27e1a59e494146a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_27E1A59E494146A5,
        GROUP_NAME,
        "count_rust_2_27e1a59e494146a5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_27e1a59e494146a5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_27e1a59e494146a5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_27e1a59e494146a5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_27e1a59e494146a5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_27e1a59e494146a5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_27e1a59e494146a5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_27e1a59e494146a5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_27e1a59e494146a5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_27e1a59e494146a5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_27e1a59e494146a5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_27e1a59e494146a5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_27e1a59e494146a5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_27e1a59e494146a5)]
    fn reference_27e1a59e494146a5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_27e1a59e494146a5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bd100d153101f739(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BD100D153101F739,
        GROUP_NAME,
        "count_pcre_a_z0_9_40_bd100d153101f739"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bd100d153101f739)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bd100d153101f739)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bd100d153101f739)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bd100d153101f739)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bd100d153101f739)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bd100d153101f739)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bd100d153101f739)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bd100d153101f739)]
    #[bench::space_run(args = (8usize), setup = setup_native_bd100d153101f739)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bd100d153101f739)]
    #[bench::alternating(args = (10usize), setup = setup_native_bd100d153101f739)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bd100d153101f739)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bd100d153101f739)]
    fn native_bd100d153101f739(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bd100d153101f739"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bd100d153101f739(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BD100D153101F739,
        GROUP_NAME,
        "count_rust_a_z0_9_40_bd100d153101f739"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bd100d153101f739)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bd100d153101f739)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bd100d153101f739)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bd100d153101f739)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bd100d153101f739)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bd100d153101f739)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bd100d153101f739)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bd100d153101f739)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bd100d153101f739)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bd100d153101f739)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bd100d153101f739)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bd100d153101f739)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bd100d153101f739)]
    fn rust_bd100d153101f739(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bd100d153101f739"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd100d153101f739(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD100D153101F739,
        GROUP_NAME,
        "count_rust_a_z0_9_40_bd100d153101f739"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd100d153101f739)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd100d153101f739)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd100d153101f739)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd100d153101f739)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd100d153101f739)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd100d153101f739)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd100d153101f739)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd100d153101f739)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd100d153101f739)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd100d153101f739)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd100d153101f739)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd100d153101f739)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd100d153101f739)]
    fn reference_bd100d153101f739(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd100d153101f739"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0c61a6f394fd6c50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0C61A6F394FD6C50,
        GROUP_NAME,
        "count_rust_a_z_20_a_0c61a6f394fd6c50"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0c61a6f394fd6c50)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0c61a6f394fd6c50)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0c61a6f394fd6c50)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0c61a6f394fd6c50)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0c61a6f394fd6c50)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0c61a6f394fd6c50)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0c61a6f394fd6c50)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0c61a6f394fd6c50)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0c61a6f394fd6c50)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0c61a6f394fd6c50)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0c61a6f394fd6c50)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0c61a6f394fd6c50)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0c61a6f394fd6c50)]
    fn rust_0c61a6f394fd6c50(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0c61a6f394fd6c50"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0c61a6f394fd6c50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0C61A6F394FD6C50,
        GROUP_NAME,
        "count_rust_a_z_20_a_0c61a6f394fd6c50"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0c61a6f394fd6c50)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0c61a6f394fd6c50)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0c61a6f394fd6c50)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0c61a6f394fd6c50)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0c61a6f394fd6c50)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0c61a6f394fd6c50)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0c61a6f394fd6c50)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0c61a6f394fd6c50)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0c61a6f394fd6c50)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0c61a6f394fd6c50)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0c61a6f394fd6c50)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0c61a6f394fd6c50)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0c61a6f394fd6c50)]
    fn reference_0c61a6f394fd6c50(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0c61a6f394fd6c50"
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
                criterion::BenchmarkId::new(RUST_E4A2E9A399129F33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e4a2e9a399129f33(regime);
                    bencher.iter(|| rust_e4a2e9a399129f33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E4A2E9A399129F33.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e4a2e9a399129f33(regime);
                    bencher.iter(|| reference_e4a2e9a399129f33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4F3CB63C7E56F212.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4f3cb63c7e56f212(regime);
                    bencher.iter(|| rust_4f3cb63c7e56f212(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4F3CB63C7E56F212.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4f3cb63c7e56f212(regime);
                    bencher.iter(|| reference_4f3cb63c7e56f212(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A69B96B5DDB7AF23.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a69b96b5ddb7af23(regime);
                    bencher.iter(|| rust_a69b96b5ddb7af23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A69B96B5DDB7AF23.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a69b96b5ddb7af23(regime);
                    bencher.iter(|| reference_a69b96b5ddb7af23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BE22328243E249B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_be22328243e249b0(regime);
                    bencher.iter(|| rust_be22328243e249b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE22328243E249B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be22328243e249b0(regime);
                    bencher.iter(|| reference_be22328243e249b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0CEAB34D7531C2DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0ceab34d7531c2dd(regime);
                    bencher.iter(|| rust_0ceab34d7531c2dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0CEAB34D7531C2DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0ceab34d7531c2dd(regime);
                    bencher.iter(|| reference_0ceab34d7531c2dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A0AFB2D8A6090C5C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a0afb2d8a6090c5c(regime);
                    bencher.iter(|| native_a0afb2d8a6090c5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A0AFB2D8A6090C5C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a0afb2d8a6090c5c(regime);
                    bencher.iter(|| rust_a0afb2d8a6090c5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A0AFB2D8A6090C5C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a0afb2d8a6090c5c(regime);
                    bencher.iter(|| reference_a0afb2d8a6090c5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_67F9645F8AEB581B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_67f9645f8aeb581b(regime);
                    bencher.iter(|| native_67f9645f8aeb581b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_67F9645F8AEB581B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_67f9645f8aeb581b(regime);
                    bencher.iter(|| rust_67f9645f8aeb581b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_67F9645F8AEB581B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_67f9645f8aeb581b(regime);
                    bencher.iter(|| reference_67f9645f8aeb581b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_40915AD2BF8332D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_40915ad2bf8332d2(regime);
                    bencher.iter(|| native_40915ad2bf8332d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_40915AD2BF8332D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_40915ad2bf8332d2(regime);
                    bencher.iter(|| rust_40915ad2bf8332d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_40915AD2BF8332D2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_40915ad2bf8332d2(regime);
                    bencher.iter(|| reference_40915ad2bf8332d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4B68BF13083CD45C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4b68bf13083cd45c(regime);
                    bencher.iter(|| rust_4b68bf13083cd45c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4B68BF13083CD45C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4b68bf13083cd45c(regime);
                    bencher.iter(|| reference_4b68bf13083cd45c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_34E894AFB52A9360.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_34e894afb52a9360(regime);
                    bencher.iter(|| rust_34e894afb52a9360(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_34E894AFB52A9360.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_34e894afb52a9360(regime);
                    bencher.iter(|| reference_34e894afb52a9360(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E2A679C99C8A4306.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e2a679c99c8a4306(regime);
                    bencher.iter(|| rust_e2a679c99c8a4306(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E2A679C99C8A4306.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e2a679c99c8a4306(regime);
                    bencher.iter(|| reference_e2a679c99c8a4306(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0E69188D7ECE30F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0e69188d7ece30f8(regime);
                    bencher.iter(|| rust_0e69188d7ece30f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0E69188D7ECE30F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0e69188d7ece30f8(regime);
                    bencher.iter(|| reference_0e69188d7ece30f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2C989FE6575F68BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2c989fe6575f68bf(regime);
                    bencher.iter(|| native_2c989fe6575f68bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2C989FE6575F68BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2c989fe6575f68bf(regime);
                    bencher.iter(|| rust_2c989fe6575f68bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2C989FE6575F68BF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2c989fe6575f68bf(regime);
                    bencher.iter(|| reference_2c989fe6575f68bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5B8879FB2FABA95B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5b8879fb2faba95b(regime);
                    bencher.iter(|| rust_5b8879fb2faba95b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5B8879FB2FABA95B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5b8879fb2faba95b(regime);
                    bencher.iter(|| reference_5b8879fb2faba95b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AE0F417E68C4ED77.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ae0f417e68c4ed77(regime);
                    bencher.iter(|| rust_ae0f417e68c4ed77(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AE0F417E68C4ED77.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ae0f417e68c4ed77(regime);
                    bencher.iter(|| reference_ae0f417e68c4ed77(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B2BC51AD801DD152.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b2bc51ad801dd152(regime);
                    bencher.iter(|| rust_b2bc51ad801dd152(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B2BC51AD801DD152.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b2bc51ad801dd152(regime);
                    bencher.iter(|| reference_b2bc51ad801dd152(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_58DE9A26EDB44612.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_58de9a26edb44612(regime);
                    bencher.iter(|| native_58de9a26edb44612(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_58DE9A26EDB44612.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_58de9a26edb44612(regime);
                    bencher.iter(|| rust_58de9a26edb44612(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_58DE9A26EDB44612.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_58de9a26edb44612(regime);
                    bencher.iter(|| reference_58de9a26edb44612(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5835576462024FD0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5835576462024fd0(regime);
                    bencher.iter(|| native_5835576462024fd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5835576462024FD0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5835576462024fd0(regime);
                    bencher.iter(|| rust_5835576462024fd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5835576462024FD0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5835576462024fd0(regime);
                    bencher.iter(|| reference_5835576462024fd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_63C616CB51B9249B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_63c616cb51b9249b(regime);
                    bencher.iter(|| native_63c616cb51b9249b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_63C616CB51B9249B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_63c616cb51b9249b(regime);
                    bencher.iter(|| rust_63c616cb51b9249b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_63C616CB51B9249B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_63c616cb51b9249b(regime);
                    bencher.iter(|| reference_63c616cb51b9249b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_098AF985140694BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_098af985140694bd(regime);
                    bencher.iter(|| rust_098af985140694bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_098AF985140694BD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_098af985140694bd(regime);
                    bencher.iter(|| reference_098af985140694bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_40F5D813A6133A58.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_40f5d813a6133a58(regime);
                    bencher.iter(|| native_40f5d813a6133a58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_40F5D813A6133A58.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_40f5d813a6133a58(regime);
                    bencher.iter(|| rust_40f5d813a6133a58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_40F5D813A6133A58.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_40f5d813a6133a58(regime);
                    bencher.iter(|| reference_40f5d813a6133a58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E2F1E155E8F3EDCE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e2f1e155e8f3edce(regime);
                    bencher.iter(|| native_e2f1e155e8f3edce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E2F1E155E8F3EDCE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e2f1e155e8f3edce(regime);
                    bencher.iter(|| rust_e2f1e155e8f3edce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E2F1E155E8F3EDCE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e2f1e155e8f3edce(regime);
                    bencher.iter(|| reference_e2f1e155e8f3edce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C94BB1D705E71A69.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c94bb1d705e71a69(regime);
                    bencher.iter(|| rust_c94bb1d705e71a69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C94BB1D705E71A69.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c94bb1d705e71a69(regime);
                    bencher.iter(|| reference_c94bb1d705e71a69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8929AB51905653C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8929ab51905653c2(regime);
                    bencher.iter(|| rust_8929ab51905653c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8929AB51905653C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8929ab51905653c2(regime);
                    bencher.iter(|| reference_8929ab51905653c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AF36BF00B51D49FE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_af36bf00b51d49fe(regime);
                    bencher.iter(|| rust_af36bf00b51d49fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF36BF00B51D49FE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af36bf00b51d49fe(regime);
                    bencher.iter(|| reference_af36bf00b51d49fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_652B6690436D7653.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_652b6690436d7653(regime);
                    bencher.iter(|| rust_652b6690436d7653(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_652B6690436D7653.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_652b6690436d7653(regime);
                    bencher.iter(|| reference_652b6690436d7653(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9AFDD40C7F4C761A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9afdd40c7f4c761a(regime);
                    bencher.iter(|| native_9afdd40c7f4c761a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9AFDD40C7F4C761A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9afdd40c7f4c761a(regime);
                    bencher.iter(|| rust_9afdd40c7f4c761a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9AFDD40C7F4C761A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9afdd40c7f4c761a(regime);
                    bencher.iter(|| reference_9afdd40c7f4c761a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_59D7C1389480BF49.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_59d7c1389480bf49(regime);
                    bencher.iter(|| native_59d7c1389480bf49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_59D7C1389480BF49.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_59d7c1389480bf49(regime);
                    bencher.iter(|| rust_59d7c1389480bf49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_59D7C1389480BF49.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_59d7c1389480bf49(regime);
                    bencher.iter(|| reference_59d7c1389480bf49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8159F206E403744F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8159f206e403744f(regime);
                    bencher.iter(|| native_8159f206e403744f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8159F206E403744F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8159f206e403744f(regime);
                    bencher.iter(|| rust_8159f206e403744f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8159F206E403744F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8159f206e403744f(regime);
                    bencher.iter(|| reference_8159f206e403744f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_27E1A59E494146A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_27e1a59e494146a5(regime);
                    bencher.iter(|| rust_27e1a59e494146a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_27E1A59E494146A5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_27e1a59e494146a5(regime);
                    bencher.iter(|| reference_27e1a59e494146a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BD100D153101F739.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bd100d153101f739(regime);
                    bencher.iter(|| native_bd100d153101f739(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BD100D153101F739.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bd100d153101f739(regime);
                    bencher.iter(|| rust_bd100d153101f739(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD100D153101F739.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd100d153101f739(regime);
                    bencher.iter(|| reference_bd100d153101f739(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0C61A6F394FD6C50.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0c61a6f394fd6c50(regime);
                    bencher.iter(|| rust_0c61a6f394fd6c50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0C61A6F394FD6C50.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0c61a6f394fd6c50(regime);
                    bencher.iter(|| reference_0c61a6f394fd6c50(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_E4A2E9A399129F33 , REFERENCE_E4A2E9A399129F33 , RUST_4F3CB63C7E56F212 , REFERENCE_4F3CB63C7E56F212 , RUST_A69B96B5DDB7AF23 , REFERENCE_A69B96B5DDB7AF23 , RUST_BE22328243E249B0 , REFERENCE_BE22328243E249B0 , RUST_0CEAB34D7531C2DD , REFERENCE_0CEAB34D7531C2DD , NATIVE_A0AFB2D8A6090C5C , RUST_A0AFB2D8A6090C5C , REFERENCE_A0AFB2D8A6090C5C , NATIVE_67F9645F8AEB581B , RUST_67F9645F8AEB581B , REFERENCE_67F9645F8AEB581B , NATIVE_40915AD2BF8332D2 , RUST_40915AD2BF8332D2 , REFERENCE_40915AD2BF8332D2 , RUST_4B68BF13083CD45C , REFERENCE_4B68BF13083CD45C , RUST_34E894AFB52A9360 , REFERENCE_34E894AFB52A9360 , RUST_E2A679C99C8A4306 , REFERENCE_E2A679C99C8A4306 , RUST_0E69188D7ECE30F8 , REFERENCE_0E69188D7ECE30F8 , NATIVE_2C989FE6575F68BF , RUST_2C989FE6575F68BF , REFERENCE_2C989FE6575F68BF , RUST_5B8879FB2FABA95B , REFERENCE_5B8879FB2FABA95B , RUST_AE0F417E68C4ED77 , REFERENCE_AE0F417E68C4ED77 , RUST_B2BC51AD801DD152 , REFERENCE_B2BC51AD801DD152 , NATIVE_58DE9A26EDB44612 , RUST_58DE9A26EDB44612 , REFERENCE_58DE9A26EDB44612 , NATIVE_5835576462024FD0 , RUST_5835576462024FD0 , REFERENCE_5835576462024FD0 , NATIVE_63C616CB51B9249B , RUST_63C616CB51B9249B , REFERENCE_63C616CB51B9249B , RUST_098AF985140694BD , REFERENCE_098AF985140694BD , NATIVE_40F5D813A6133A58 , RUST_40F5D813A6133A58 , REFERENCE_40F5D813A6133A58 , NATIVE_E2F1E155E8F3EDCE , RUST_E2F1E155E8F3EDCE , REFERENCE_E2F1E155E8F3EDCE , RUST_C94BB1D705E71A69 , REFERENCE_C94BB1D705E71A69 , RUST_8929AB51905653C2 , REFERENCE_8929AB51905653C2 , RUST_AF36BF00B51D49FE , REFERENCE_AF36BF00B51D49FE , RUST_652B6690436D7653 , REFERENCE_652B6690436D7653 , NATIVE_9AFDD40C7F4C761A , RUST_9AFDD40C7F4C761A , REFERENCE_9AFDD40C7F4C761A , NATIVE_59D7C1389480BF49 , RUST_59D7C1389480BF49 , REFERENCE_59D7C1389480BF49 , NATIVE_8159F206E403744F , RUST_8159F206E403744F , REFERENCE_8159F206E403744F , RUST_27E1A59E494146A5 , REFERENCE_27E1A59E494146A5 , NATIVE_BD100D153101F739 , RUST_BD100D153101F739 , REFERENCE_BD100D153101F739 , RUST_0C61A6F394FD6C50 , REFERENCE_0C61A6F394FD6C50] , } , } ,);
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
