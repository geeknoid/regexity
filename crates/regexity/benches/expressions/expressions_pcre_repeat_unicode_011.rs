//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_011";
regexity::regex!(
    Native0,
    "\\d{4}_(\\d{2})_(\\d{2})_(\\d{6})_",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\d{4}_(\\d{2})_(\\d{2})_(\\d{6})_", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\d{8}T\\d{6}-", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\d{8}T\\d{6}-", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "\\d{4}_\\d{2}_\\d{2}_\\d{6}_create_personal_access_tokens_table.php",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "\\d{4}_\\d{2}_\\d{2}_\\d{6}_create_personal_access_tokens_table.php",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\[{1,2}(\\w+)\\]{1,2}", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\[{1,2}(\\w+)\\]{1,2}", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "\\s*((\\d{1,2})-(\\w{3})-(\\d{2,4})).*",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "\\s*((\\d{1,2})-(\\w{3})-(\\d{2,4})).*",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\s*([a-z]*link): (https?://\\S+)", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\s*([a-z]*link): (https?://\\S+)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\s*(<figcaption[^>]*>)", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\s*(<figcaption[^>]*>)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\s*(\\d+)\\s+(\\d+)", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\s*(\\d+)\\s+(\\d+)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\s*([^\\s]+)\\s+([^\\s]+)", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\s*([^\\s]+)\\s+([^\\s]+)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\s*(.*?)\\s*:\\s*(.+?)\\s*", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\s*(.*?)\\s*:\\s*(.+?)\\s*", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\s*[\\r\\n]\\s*", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\s*[\\r\\n]\\s*", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\s*[\\r\\n]+\\s*", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\s*[\\r\\n]+\\s*", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "[\\s\\t]*\\r?\\n", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "[\\s\\t]*\\r?\\n", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, ".* the SQL query for (\\d+)", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, ".* the SQL query for (\\d+)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, ".*\\\\([^\\\\]+)Definition", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, ".*\\\\([^\\\\]+)Definition", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    ".*\"(\\w+)\".+PRIMARY KEY AUTOINCREMENT",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    ".*\"(\\w+)\".+PRIMARY KEY AUTOINCREMENT",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    ".*\"(\\w+)\".*collate\\s+\"(\\w+)\".*",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    ".*\"(\\w+)\".*collate\\s+\"(\\w+)\".*",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\s*</object>", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\s*</object>", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    ".*FOREIGN KEY\\s+\\(\"([^\"]+)\"\\)\\s+REFERENCES\\s+\"(\\w+)\"\\s+\\(\"(\\w+)\"\\)",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    ".*FOREIGN KEY\\s+\\(\"([^\"]+)\"\\)\\s+REFERENCES\\s+\"(\\w+)\"\\s+\\(\"(\\w+)\"\\)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\s*##.+critic.*", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\s*##.+critic.*", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\s*<script[^>]+><\\/script>\\s*", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\s*<script[^>]+><\\/script>\\s*", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, ".* -> \\(.*\\)", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, ".* -> \\(.*\\)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\s*\\+\\s*\\$\\[", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\s*\\+\\s*\\$\\[", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\s*comment '.*'", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\s*comment '.*'", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "\\s* /\\* \\s* yacc\\.c : \\d+ \\s* \\*/",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "\\s* /\\* \\s* yacc\\.c : \\d+ \\s* \\*/",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    ".*gitlab.*/commit/[a-fA-F0-9]*\\.patch",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    ".*gitlab.*/commit/[a-fA-F0-9]*\\.patch",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, ".*puppet_stack\\.rb.*in.*`stack'", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, ".*puppet_stack\\.rb.*in.*`stack'", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "\\s* /\\* \\s* Line \\s* \\d+ \\s* of \\s* yacc\\.c \\s* \\*/",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "\\s* /\\* \\s* Line \\s* \\d+ \\s* of \\s* yacc\\.c \\s* \\*/",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, ".*\\n.*\\n.*:\\s", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, ".*\\n.*\\n.*:\\s", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    ".{0,200}(Teams)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    ".{0,200}(Teams)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "-?\\d+(?:deg)?", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "-?\\d+(?:deg)?", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "\\x0D?\\x0A\\s+", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\x0D?\\x0A\\s+", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 8055usize,
        id: "41ba10a77de9ed06",
        pattern: "\\d{4}_(\\d{2})_(\\d{2})_(\\d{6})_",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Foundation/Console/VendorPublishCommand.php",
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
        index: 8057usize,
        id: "92d6e2a874aed9ac",
        pattern: "\\d{8}T\\d{6}-",
        engine: "Rust fancy-regex",
        url: "https://github.com/sigoden/aichat/blob/82976d349ad97ac9aae0655ad631dace5e2a6385/src/config/session.rs#L17",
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
        index: 8056usize,
        id: "5fcdd7556b86addf",
        pattern: "\\d{4}_\\d{2}_\\d{2}_\\d{6}_create_personal_access_tokens_table.php",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Foundation/Console/ApiInstallCommand.php",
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
        index: 7461usize,
        id: "ec7ce29f9779328a",
        pattern: "\\[{1,2}(\\w+)\\]{1,2}",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/AlignIO/arp.pm",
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
        index: 8171usize,
        id: "3f774df7ce33e3c3",
        pattern: "\\s*((\\d{1,2})-(\\w{3})-(\\d{2,4})).*",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/SeqIO/gbxml.pm",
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
        index: 8207usize,
        id: "efebbdb6dabff2b4",
        pattern: "\\s*([a-z]*link): (https?://\\S+)",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/gitweb/gitweb.perl",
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
        index: 8178usize,
        id: "4851e5bda521f8a1",
        pattern: "\\s*(<figcaption[^>]*>)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
        index: 8213usize,
        id: "49da37547aaf3d5c",
        pattern: "\\s*(\\d+)\\s+(\\d+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/AlignIO/phylip.pm",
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
        index: 8205usize,
        id: "e6a63996e1d8e026",
        pattern: "\\s*([^\\s]+)\\s+([^\\s]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/squizlabs/PHP_CodeSniffer/blob/c6c65ca0dc8608ba87631523b97b2f8d5351a854/src/Reports/Svnblame.php",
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
        index: 8172usize,
        id: "77beebc4c5a9457c",
        pattern: "\\s*(.*?)\\s*:\\s*(.+?)\\s*",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/perl/Git/SVN.pm",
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
        index: 8245usize,
        id: "5bdd8c8bd68405bb",
        pattern: "\\s*[\\r\\n]\\s*",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/testdist/Spreadsheet-Read-0.48/Read.pm",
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
        index: 8244usize,
        id: "15872b1b03f9d7f0",
        pattern: "\\s*[\\r\\n]+\\s*",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Data/Validation.php",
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
        index: 5742usize,
        id: "608abbff21b20555",
        pattern: "[\\s\\t]*\\r?\\n",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_smtp.php",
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
        index: 3421usize,
        id: "35a3790889d3187d",
        pattern: ".* the SQL query for (\\d+)",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Console/Command/AdminShell.php",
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
        index: 3499usize,
        id: "b1b257bda4e08d7c",
        pattern: ".*\\\\([^\\\\]+)Definition",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/Framework/DataAbstractionLayer/DefinitionValidator.php",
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
        index: 3424usize,
        id: "b6b09313ebf00c1c",
        pattern: ".*\"(\\w+)\".+PRIMARY KEY AUTOINCREMENT",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activerecord/lib/active_record/connection_adapters/sqlite3_adapter.rb",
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
        index: 3422usize,
        id: "dd9e837b8c9733e7",
        pattern: ".*\"(\\w+)\".*collate\\s+\"(\\w+)\".*",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activerecord/lib/active_record/connection_adapters/sqlite3_adapter.rb",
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
        index: 8229usize,
        id: "a4bbfaad863e04f2",
        pattern: "\\s*</object>",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
        index: 3459usize,
        id: "8b2037a24d771254",
        pattern: ".*FOREIGN KEY\\s+\\(\"([^\"]+)\"\\)\\s+REFERENCES\\s+\"(\\w+)\"\\s+\\(\"(\\w+)\"\\)",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activerecord/lib/active_record/connection_adapters/sqlite3_adapter.rb",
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
        index: 8165usize,
        id: "2d7b38aae0f1de17",
        pattern: "\\s*##.+critic.*",
        engine: "Perl Regexp",
        url: "https://github.com/beyondgrep/ack3/blob/48528db42f9b73f61b829842c4d6d0cb8fc54ced/squash",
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
        index: 8231usize,
        id: "9645c4f6fccacb61",
        pattern: "\\s*<script[^>]+><\\/script>\\s*",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/include/rcmail_output_html.php",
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
        index: 3417usize,
        id: "40de729e8a4ac107",
        pattern: ".* -> \\(.*\\)",
        engine: "POSIX BRE (GNU sed)",
        url: "https://github.com/nvm-sh/nvm/blob/6798d1dbc99e879f36a7d2eb2231104dc7e78e77/nvm.sh",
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
        index: 8263usize,
        id: "9989f63cd45155c1",
        pattern: "\\s*\\+\\s*\\$\\[",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/utils/pl2pm.PL",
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
        index: 8279usize,
        id: "e7d4c9d2c244f8c7",
        pattern: "\\s*comment '.*'",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/db/mssql/QueryBuilder.php",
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
        index: 8158usize,
        id: "5e9a4882dd7a2ffa",
        pattern: "\\s* /\\* \\s* yacc\\.c : \\d+ \\s* \\*/",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/regen_perly.pl",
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
        index: 3514usize,
        id: "dbd04e744568080f",
        pattern: ".*gitlab.*/commit/[a-fA-F0-9]*\\.patch",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/patches.rb",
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
        index: 3519usize,
        id: "48ab2efdf8d83fd2",
        pattern: ".*puppet_stack\\.rb.*in.*`stack'",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/util.rb",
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
        index: 8157usize,
        id: "fca72d96cbb67ce4",
        pattern: "\\s* /\\* \\s* Line \\s* \\d+ \\s* of \\s* yacc\\.c \\s* \\*/",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/regen_perly.pl",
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
        index: 3502usize,
        id: "642f1ac5b456ab5c",
        pattern: ".*\\n.*\\n.*:\\s",
        engine: "Perl Regexp",
        url: "https://github.com/oetiker/SmokePing/blob/54e23d2e48841e1579853dd45d0ed934965ef80a/lib/Smokeping/probes/FPing.pm",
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
        index: 3560usize,
        id: "9dcaf091078d40b3",
        pattern: ".{0,200}(Teams)/(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 3360usize,
        id: "2441e82f83eb2a09",
        pattern: "-?\\d+(?:deg)?",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/banzai/color_parser.rb",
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
        index: 8405usize,
        id: "04becd472faf1239",
        pattern: "\\x0D?\\x0A\\s+",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/HTTP/Tiny.pm",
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
    fn setup_native_41ba10a77de9ed06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_41BA10A77DE9ED06,
        GROUP_NAME,
        "count_pcre_d_4_d_2_41ba10a77de9ed06"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_41ba10a77de9ed06)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_41ba10a77de9ed06)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_41ba10a77de9ed06)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_41ba10a77de9ed06)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_41ba10a77de9ed06)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_41ba10a77de9ed06)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_41ba10a77de9ed06)]
    #[bench::zero_run(args = (7usize), setup = setup_native_41ba10a77de9ed06)]
    #[bench::space_run(args = (8usize), setup = setup_native_41ba10a77de9ed06)]
    #[bench::newline_run(args = (9usize), setup = setup_native_41ba10a77de9ed06)]
    #[bench::alternating(args = (10usize), setup = setup_native_41ba10a77de9ed06)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_41ba10a77de9ed06)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_41ba10a77de9ed06)]
    fn native_41ba10a77de9ed06(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_41ba10a77de9ed06"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_41ba10a77de9ed06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_41BA10A77DE9ED06,
        GROUP_NAME,
        "count_rust_d_4_d_2_41ba10a77de9ed06"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_41ba10a77de9ed06)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_41ba10a77de9ed06)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_41ba10a77de9ed06)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_41ba10a77de9ed06)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_41ba10a77de9ed06)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_41ba10a77de9ed06)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_41ba10a77de9ed06)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_41ba10a77de9ed06)]
    #[bench::space_run(args = (8usize), setup = setup_rust_41ba10a77de9ed06)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_41ba10a77de9ed06)]
    #[bench::alternating(args = (10usize), setup = setup_rust_41ba10a77de9ed06)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_41ba10a77de9ed06)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_41ba10a77de9ed06)]
    fn rust_41ba10a77de9ed06(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_41ba10a77de9ed06"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_41ba10a77de9ed06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_41BA10A77DE9ED06,
        GROUP_NAME,
        "count_rust_d_4_d_2_41ba10a77de9ed06"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_41ba10a77de9ed06)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_41ba10a77de9ed06)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_41ba10a77de9ed06)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_41ba10a77de9ed06)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_41ba10a77de9ed06)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_41ba10a77de9ed06)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_41ba10a77de9ed06)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_41ba10a77de9ed06)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_41ba10a77de9ed06)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_41ba10a77de9ed06)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_41ba10a77de9ed06)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_41ba10a77de9ed06)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_41ba10a77de9ed06)]
    fn reference_41ba10a77de9ed06(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_41ba10a77de9ed06"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_92d6e2a874aed9ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_92D6E2A874AED9AC,
        GROUP_NAME,
        "count_rust_d_8_t_d_92d6e2a874aed9ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_92d6e2a874aed9ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_92d6e2a874aed9ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_92d6e2a874aed9ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_92d6e2a874aed9ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_92d6e2a874aed9ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_92d6e2a874aed9ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_92d6e2a874aed9ac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_92d6e2a874aed9ac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_92d6e2a874aed9ac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_92d6e2a874aed9ac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_92d6e2a874aed9ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_92d6e2a874aed9ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_92d6e2a874aed9ac)]
    fn rust_92d6e2a874aed9ac(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_92d6e2a874aed9ac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_92d6e2a874aed9ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_92D6E2A874AED9AC,
        GROUP_NAME,
        "count_rust_d_8_t_d_92d6e2a874aed9ac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_92d6e2a874aed9ac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_92d6e2a874aed9ac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_92d6e2a874aed9ac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_92d6e2a874aed9ac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_92d6e2a874aed9ac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_92d6e2a874aed9ac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_92d6e2a874aed9ac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_92d6e2a874aed9ac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_92d6e2a874aed9ac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_92d6e2a874aed9ac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_92d6e2a874aed9ac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_92d6e2a874aed9ac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_92d6e2a874aed9ac)]
    fn reference_92d6e2a874aed9ac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_92d6e2a874aed9ac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5fcdd7556b86addf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5FCDD7556B86ADDF,
        GROUP_NAME,
        "count_rust_d_4_d_2_5fcdd7556b86addf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5fcdd7556b86addf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5fcdd7556b86addf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5fcdd7556b86addf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5fcdd7556b86addf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5fcdd7556b86addf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5fcdd7556b86addf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5fcdd7556b86addf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5fcdd7556b86addf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5fcdd7556b86addf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5fcdd7556b86addf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5fcdd7556b86addf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5fcdd7556b86addf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5fcdd7556b86addf)]
    fn rust_5fcdd7556b86addf(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5fcdd7556b86addf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5fcdd7556b86addf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5FCDD7556B86ADDF,
        GROUP_NAME,
        "count_rust_d_4_d_2_5fcdd7556b86addf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5fcdd7556b86addf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5fcdd7556b86addf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5fcdd7556b86addf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5fcdd7556b86addf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5fcdd7556b86addf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5fcdd7556b86addf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5fcdd7556b86addf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5fcdd7556b86addf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5fcdd7556b86addf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5fcdd7556b86addf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5fcdd7556b86addf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5fcdd7556b86addf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5fcdd7556b86addf)]
    fn reference_5fcdd7556b86addf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5fcdd7556b86addf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ec7ce29f9779328a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EC7CE29F9779328A,
        GROUP_NAME,
        "count_pcre_1_2_w_1_ec7ce29f9779328a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ec7ce29f9779328a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ec7ce29f9779328a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ec7ce29f9779328a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ec7ce29f9779328a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ec7ce29f9779328a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ec7ce29f9779328a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ec7ce29f9779328a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ec7ce29f9779328a)]
    #[bench::space_run(args = (8usize), setup = setup_native_ec7ce29f9779328a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ec7ce29f9779328a)]
    #[bench::alternating(args = (10usize), setup = setup_native_ec7ce29f9779328a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ec7ce29f9779328a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ec7ce29f9779328a)]
    fn native_ec7ce29f9779328a(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ec7ce29f9779328a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec7ce29f9779328a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EC7CE29F9779328A,
        GROUP_NAME,
        "count_rust_1_2_w_1_ec7ce29f9779328a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ec7ce29f9779328a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec7ce29f9779328a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec7ce29f9779328a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec7ce29f9779328a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec7ce29f9779328a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec7ce29f9779328a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec7ce29f9779328a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec7ce29f9779328a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec7ce29f9779328a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec7ce29f9779328a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec7ce29f9779328a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec7ce29f9779328a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec7ce29f9779328a)]
    fn rust_ec7ce29f9779328a(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec7ce29f9779328a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec7ce29f9779328a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC7CE29F9779328A,
        GROUP_NAME,
        "count_rust_1_2_w_1_ec7ce29f9779328a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec7ce29f9779328a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec7ce29f9779328a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec7ce29f9779328a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec7ce29f9779328a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec7ce29f9779328a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec7ce29f9779328a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec7ce29f9779328a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec7ce29f9779328a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec7ce29f9779328a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec7ce29f9779328a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec7ce29f9779328a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec7ce29f9779328a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec7ce29f9779328a)]
    fn reference_ec7ce29f9779328a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec7ce29f9779328a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3f774df7ce33e3c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3F774DF7CE33E3C3,
        GROUP_NAME,
        "count_pcre_s_d_1_2_3f774df7ce33e3c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3f774df7ce33e3c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3f774df7ce33e3c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3f774df7ce33e3c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3f774df7ce33e3c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3f774df7ce33e3c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3f774df7ce33e3c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3f774df7ce33e3c3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3f774df7ce33e3c3)]
    #[bench::space_run(args = (8usize), setup = setup_native_3f774df7ce33e3c3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3f774df7ce33e3c3)]
    #[bench::alternating(args = (10usize), setup = setup_native_3f774df7ce33e3c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3f774df7ce33e3c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3f774df7ce33e3c3)]
    fn native_3f774df7ce33e3c3(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3f774df7ce33e3c3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3f774df7ce33e3c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3F774DF7CE33E3C3,
        GROUP_NAME,
        "count_rust_s_d_1_2_3f774df7ce33e3c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3f774df7ce33e3c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3f774df7ce33e3c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3f774df7ce33e3c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3f774df7ce33e3c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3f774df7ce33e3c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3f774df7ce33e3c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3f774df7ce33e3c3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3f774df7ce33e3c3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3f774df7ce33e3c3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3f774df7ce33e3c3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3f774df7ce33e3c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3f774df7ce33e3c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3f774df7ce33e3c3)]
    fn rust_3f774df7ce33e3c3(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3f774df7ce33e3c3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3f774df7ce33e3c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3F774DF7CE33E3C3,
        GROUP_NAME,
        "count_rust_s_d_1_2_3f774df7ce33e3c3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3f774df7ce33e3c3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3f774df7ce33e3c3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3f774df7ce33e3c3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3f774df7ce33e3c3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3f774df7ce33e3c3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3f774df7ce33e3c3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3f774df7ce33e3c3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3f774df7ce33e3c3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3f774df7ce33e3c3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3f774df7ce33e3c3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3f774df7ce33e3c3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3f774df7ce33e3c3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3f774df7ce33e3c3)]
    fn reference_3f774df7ce33e3c3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3f774df7ce33e3c3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_efebbdb6dabff2b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EFEBBDB6DABFF2B4,
        GROUP_NAME,
        "count_pcre_s_a_z_link_efebbdb6dabff2b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_efebbdb6dabff2b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_efebbdb6dabff2b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_efebbdb6dabff2b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_efebbdb6dabff2b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_efebbdb6dabff2b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_efebbdb6dabff2b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_efebbdb6dabff2b4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_efebbdb6dabff2b4)]
    #[bench::space_run(args = (8usize), setup = setup_native_efebbdb6dabff2b4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_efebbdb6dabff2b4)]
    #[bench::alternating(args = (10usize), setup = setup_native_efebbdb6dabff2b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_efebbdb6dabff2b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_efebbdb6dabff2b4)]
    fn native_efebbdb6dabff2b4(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_efebbdb6dabff2b4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_efebbdb6dabff2b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EFEBBDB6DABFF2B4,
        GROUP_NAME,
        "count_rust_s_a_z_link_efebbdb6dabff2b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_efebbdb6dabff2b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_efebbdb6dabff2b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_efebbdb6dabff2b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_efebbdb6dabff2b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_efebbdb6dabff2b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_efebbdb6dabff2b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_efebbdb6dabff2b4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_efebbdb6dabff2b4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_efebbdb6dabff2b4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_efebbdb6dabff2b4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_efebbdb6dabff2b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_efebbdb6dabff2b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_efebbdb6dabff2b4)]
    fn rust_efebbdb6dabff2b4(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_efebbdb6dabff2b4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_efebbdb6dabff2b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EFEBBDB6DABFF2B4,
        GROUP_NAME,
        "count_rust_s_a_z_link_efebbdb6dabff2b4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_efebbdb6dabff2b4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_efebbdb6dabff2b4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_efebbdb6dabff2b4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_efebbdb6dabff2b4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_efebbdb6dabff2b4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_efebbdb6dabff2b4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_efebbdb6dabff2b4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_efebbdb6dabff2b4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_efebbdb6dabff2b4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_efebbdb6dabff2b4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_efebbdb6dabff2b4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_efebbdb6dabff2b4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_efebbdb6dabff2b4)]
    fn reference_efebbdb6dabff2b4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_efebbdb6dabff2b4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4851e5bda521f8a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4851E5BDA521F8A1,
        GROUP_NAME,
        "count_pcre_s_figcaption_4851e5bda521f8a1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4851e5bda521f8a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4851e5bda521f8a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4851e5bda521f8a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4851e5bda521f8a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4851e5bda521f8a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4851e5bda521f8a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4851e5bda521f8a1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4851e5bda521f8a1)]
    #[bench::space_run(args = (8usize), setup = setup_native_4851e5bda521f8a1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4851e5bda521f8a1)]
    #[bench::alternating(args = (10usize), setup = setup_native_4851e5bda521f8a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4851e5bda521f8a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4851e5bda521f8a1)]
    fn native_4851e5bda521f8a1(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4851e5bda521f8a1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4851e5bda521f8a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4851E5BDA521F8A1,
        GROUP_NAME,
        "count_rust_s_figcaption_4851e5bda521f8a1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4851e5bda521f8a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4851e5bda521f8a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4851e5bda521f8a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4851e5bda521f8a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4851e5bda521f8a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4851e5bda521f8a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4851e5bda521f8a1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4851e5bda521f8a1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4851e5bda521f8a1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4851e5bda521f8a1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4851e5bda521f8a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4851e5bda521f8a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4851e5bda521f8a1)]
    fn rust_4851e5bda521f8a1(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4851e5bda521f8a1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4851e5bda521f8a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4851E5BDA521F8A1,
        GROUP_NAME,
        "count_rust_s_figcaption_4851e5bda521f8a1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4851e5bda521f8a1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4851e5bda521f8a1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4851e5bda521f8a1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4851e5bda521f8a1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4851e5bda521f8a1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4851e5bda521f8a1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4851e5bda521f8a1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4851e5bda521f8a1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4851e5bda521f8a1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4851e5bda521f8a1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4851e5bda521f8a1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4851e5bda521f8a1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4851e5bda521f8a1)]
    fn reference_4851e5bda521f8a1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4851e5bda521f8a1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_49da37547aaf3d5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_49DA37547AAF3D5C,
        GROUP_NAME,
        "count_pcre_s_d_s_d_49da37547aaf3d5c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_49da37547aaf3d5c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_49da37547aaf3d5c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_49da37547aaf3d5c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_49da37547aaf3d5c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_49da37547aaf3d5c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_49da37547aaf3d5c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_49da37547aaf3d5c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_49da37547aaf3d5c)]
    #[bench::space_run(args = (8usize), setup = setup_native_49da37547aaf3d5c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_49da37547aaf3d5c)]
    #[bench::alternating(args = (10usize), setup = setup_native_49da37547aaf3d5c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_49da37547aaf3d5c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_49da37547aaf3d5c)]
    fn native_49da37547aaf3d5c(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_49da37547aaf3d5c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_49da37547aaf3d5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_49DA37547AAF3D5C,
        GROUP_NAME,
        "count_rust_s_d_s_d_49da37547aaf3d5c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_49da37547aaf3d5c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_49da37547aaf3d5c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_49da37547aaf3d5c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_49da37547aaf3d5c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_49da37547aaf3d5c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_49da37547aaf3d5c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_49da37547aaf3d5c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_49da37547aaf3d5c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_49da37547aaf3d5c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_49da37547aaf3d5c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_49da37547aaf3d5c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_49da37547aaf3d5c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_49da37547aaf3d5c)]
    fn rust_49da37547aaf3d5c(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_49da37547aaf3d5c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_49da37547aaf3d5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_49DA37547AAF3D5C,
        GROUP_NAME,
        "count_rust_s_d_s_d_49da37547aaf3d5c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_49da37547aaf3d5c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_49da37547aaf3d5c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_49da37547aaf3d5c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_49da37547aaf3d5c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_49da37547aaf3d5c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_49da37547aaf3d5c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_49da37547aaf3d5c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_49da37547aaf3d5c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_49da37547aaf3d5c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_49da37547aaf3d5c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_49da37547aaf3d5c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_49da37547aaf3d5c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_49da37547aaf3d5c)]
    fn reference_49da37547aaf3d5c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_49da37547aaf3d5c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e6a63996e1d8e026(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E6A63996E1D8E026,
        GROUP_NAME,
        "count_pcre_s_s_s_s_e6a63996e1d8e026"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e6a63996e1d8e026)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e6a63996e1d8e026)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e6a63996e1d8e026)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e6a63996e1d8e026)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e6a63996e1d8e026)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e6a63996e1d8e026)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e6a63996e1d8e026)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e6a63996e1d8e026)]
    #[bench::space_run(args = (8usize), setup = setup_native_e6a63996e1d8e026)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e6a63996e1d8e026)]
    #[bench::alternating(args = (10usize), setup = setup_native_e6a63996e1d8e026)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e6a63996e1d8e026)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e6a63996e1d8e026)]
    fn native_e6a63996e1d8e026(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e6a63996e1d8e026"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e6a63996e1d8e026(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E6A63996E1D8E026,
        GROUP_NAME,
        "count_rust_s_s_s_s_e6a63996e1d8e026"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e6a63996e1d8e026)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e6a63996e1d8e026)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e6a63996e1d8e026)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e6a63996e1d8e026)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e6a63996e1d8e026)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e6a63996e1d8e026)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e6a63996e1d8e026)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e6a63996e1d8e026)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e6a63996e1d8e026)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e6a63996e1d8e026)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e6a63996e1d8e026)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e6a63996e1d8e026)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e6a63996e1d8e026)]
    fn rust_e6a63996e1d8e026(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e6a63996e1d8e026"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e6a63996e1d8e026(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E6A63996E1D8E026,
        GROUP_NAME,
        "count_rust_s_s_s_s_e6a63996e1d8e026"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e6a63996e1d8e026)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e6a63996e1d8e026)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e6a63996e1d8e026)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e6a63996e1d8e026)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e6a63996e1d8e026)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e6a63996e1d8e026)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e6a63996e1d8e026)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e6a63996e1d8e026)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e6a63996e1d8e026)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e6a63996e1d8e026)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e6a63996e1d8e026)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e6a63996e1d8e026)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e6a63996e1d8e026)]
    fn reference_e6a63996e1d8e026(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e6a63996e1d8e026"
        );
        std::hint::black_box(result)
    }
    fn setup_native_77beebc4c5a9457c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_77BEEBC4C5A9457C,
        GROUP_NAME,
        "count_pcre_s_s_s_s_77beebc4c5a9457c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_77beebc4c5a9457c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_77beebc4c5a9457c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_77beebc4c5a9457c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_77beebc4c5a9457c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_77beebc4c5a9457c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_77beebc4c5a9457c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_77beebc4c5a9457c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_77beebc4c5a9457c)]
    #[bench::space_run(args = (8usize), setup = setup_native_77beebc4c5a9457c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_77beebc4c5a9457c)]
    #[bench::alternating(args = (10usize), setup = setup_native_77beebc4c5a9457c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_77beebc4c5a9457c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_77beebc4c5a9457c)]
    fn native_77beebc4c5a9457c(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_77beebc4c5a9457c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_77beebc4c5a9457c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_77BEEBC4C5A9457C,
        GROUP_NAME,
        "count_rust_s_s_s_s_77beebc4c5a9457c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_77beebc4c5a9457c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_77beebc4c5a9457c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_77beebc4c5a9457c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_77beebc4c5a9457c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_77beebc4c5a9457c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_77beebc4c5a9457c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_77beebc4c5a9457c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_77beebc4c5a9457c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_77beebc4c5a9457c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_77beebc4c5a9457c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_77beebc4c5a9457c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_77beebc4c5a9457c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_77beebc4c5a9457c)]
    fn rust_77beebc4c5a9457c(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_77beebc4c5a9457c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_77beebc4c5a9457c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_77BEEBC4C5A9457C,
        GROUP_NAME,
        "count_rust_s_s_s_s_77beebc4c5a9457c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_77beebc4c5a9457c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_77beebc4c5a9457c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_77beebc4c5a9457c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_77beebc4c5a9457c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_77beebc4c5a9457c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_77beebc4c5a9457c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_77beebc4c5a9457c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_77beebc4c5a9457c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_77beebc4c5a9457c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_77beebc4c5a9457c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_77beebc4c5a9457c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_77beebc4c5a9457c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_77beebc4c5a9457c)]
    fn reference_77beebc4c5a9457c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_77beebc4c5a9457c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5bdd8c8bd68405bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5BDD8C8BD68405BB,
        GROUP_NAME,
        "count_rust_s_r_n_s_5bdd8c8bd68405bb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5bdd8c8bd68405bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5bdd8c8bd68405bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5bdd8c8bd68405bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5bdd8c8bd68405bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5bdd8c8bd68405bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5bdd8c8bd68405bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5bdd8c8bd68405bb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5bdd8c8bd68405bb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5bdd8c8bd68405bb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5bdd8c8bd68405bb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5bdd8c8bd68405bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5bdd8c8bd68405bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5bdd8c8bd68405bb)]
    fn rust_5bdd8c8bd68405bb(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5bdd8c8bd68405bb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5bdd8c8bd68405bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5BDD8C8BD68405BB,
        GROUP_NAME,
        "count_rust_s_r_n_s_5bdd8c8bd68405bb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5bdd8c8bd68405bb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5bdd8c8bd68405bb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5bdd8c8bd68405bb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5bdd8c8bd68405bb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5bdd8c8bd68405bb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5bdd8c8bd68405bb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5bdd8c8bd68405bb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5bdd8c8bd68405bb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5bdd8c8bd68405bb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5bdd8c8bd68405bb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5bdd8c8bd68405bb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5bdd8c8bd68405bb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5bdd8c8bd68405bb)]
    fn reference_5bdd8c8bd68405bb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5bdd8c8bd68405bb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_15872b1b03f9d7f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_15872B1B03F9D7F0,
        GROUP_NAME,
        "count_rust_s_r_n_s_15872b1b03f9d7f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_15872b1b03f9d7f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_15872b1b03f9d7f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_15872b1b03f9d7f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_15872b1b03f9d7f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_15872b1b03f9d7f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_15872b1b03f9d7f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_15872b1b03f9d7f0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_15872b1b03f9d7f0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_15872b1b03f9d7f0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_15872b1b03f9d7f0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_15872b1b03f9d7f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_15872b1b03f9d7f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_15872b1b03f9d7f0)]
    fn rust_15872b1b03f9d7f0(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_15872b1b03f9d7f0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_15872b1b03f9d7f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_15872B1B03F9D7F0,
        GROUP_NAME,
        "count_rust_s_r_n_s_15872b1b03f9d7f0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_15872b1b03f9d7f0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_15872b1b03f9d7f0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_15872b1b03f9d7f0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_15872b1b03f9d7f0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_15872b1b03f9d7f0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_15872b1b03f9d7f0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_15872b1b03f9d7f0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_15872b1b03f9d7f0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_15872b1b03f9d7f0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_15872b1b03f9d7f0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_15872b1b03f9d7f0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_15872b1b03f9d7f0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_15872b1b03f9d7f0)]
    fn reference_15872b1b03f9d7f0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_15872b1b03f9d7f0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_608abbff21b20555(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_608ABBFF21B20555,
        GROUP_NAME,
        "count_rust_s_t_r_n_608abbff21b20555"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_608abbff21b20555)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_608abbff21b20555)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_608abbff21b20555)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_608abbff21b20555)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_608abbff21b20555)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_608abbff21b20555)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_608abbff21b20555)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_608abbff21b20555)]
    #[bench::space_run(args = (8usize), setup = setup_rust_608abbff21b20555)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_608abbff21b20555)]
    #[bench::alternating(args = (10usize), setup = setup_rust_608abbff21b20555)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_608abbff21b20555)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_608abbff21b20555)]
    fn rust_608abbff21b20555(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_608abbff21b20555"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_608abbff21b20555(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_608ABBFF21B20555,
        GROUP_NAME,
        "count_rust_s_t_r_n_608abbff21b20555"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_608abbff21b20555)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_608abbff21b20555)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_608abbff21b20555)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_608abbff21b20555)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_608abbff21b20555)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_608abbff21b20555)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_608abbff21b20555)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_608abbff21b20555)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_608abbff21b20555)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_608abbff21b20555)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_608abbff21b20555)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_608abbff21b20555)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_608abbff21b20555)]
    fn reference_608abbff21b20555(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_608abbff21b20555"
        );
        std::hint::black_box(result)
    }
    fn setup_native_35a3790889d3187d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_35A3790889D3187D,
        GROUP_NAME,
        "count_pcre_the_sql_query_for_35a3790889d3187d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_35a3790889d3187d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_35a3790889d3187d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_35a3790889d3187d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_35a3790889d3187d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_35a3790889d3187d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_35a3790889d3187d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_35a3790889d3187d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_35a3790889d3187d)]
    #[bench::space_run(args = (8usize), setup = setup_native_35a3790889d3187d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_35a3790889d3187d)]
    #[bench::alternating(args = (10usize), setup = setup_native_35a3790889d3187d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_35a3790889d3187d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_35a3790889d3187d)]
    fn native_35a3790889d3187d(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_35a3790889d3187d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_35a3790889d3187d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_35A3790889D3187D,
        GROUP_NAME,
        "count_rust_the_sql_query_for_35a3790889d3187d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_35a3790889d3187d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_35a3790889d3187d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_35a3790889d3187d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_35a3790889d3187d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_35a3790889d3187d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_35a3790889d3187d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_35a3790889d3187d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_35a3790889d3187d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_35a3790889d3187d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_35a3790889d3187d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_35a3790889d3187d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_35a3790889d3187d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_35a3790889d3187d)]
    fn rust_35a3790889d3187d(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_35a3790889d3187d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_35a3790889d3187d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_35A3790889D3187D,
        GROUP_NAME,
        "count_rust_the_sql_query_for_35a3790889d3187d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_35a3790889d3187d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_35a3790889d3187d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_35a3790889d3187d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_35a3790889d3187d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_35a3790889d3187d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_35a3790889d3187d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_35a3790889d3187d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_35a3790889d3187d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_35a3790889d3187d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_35a3790889d3187d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_35a3790889d3187d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_35a3790889d3187d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_35a3790889d3187d)]
    fn reference_35a3790889d3187d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_35a3790889d3187d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b1b257bda4e08d7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B1B257BDA4E08D7C,
        GROUP_NAME,
        "count_pcre_definition_b1b257bda4e08d7c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b1b257bda4e08d7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b1b257bda4e08d7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b1b257bda4e08d7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b1b257bda4e08d7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b1b257bda4e08d7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b1b257bda4e08d7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b1b257bda4e08d7c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b1b257bda4e08d7c)]
    #[bench::space_run(args = (8usize), setup = setup_native_b1b257bda4e08d7c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b1b257bda4e08d7c)]
    #[bench::alternating(args = (10usize), setup = setup_native_b1b257bda4e08d7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b1b257bda4e08d7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b1b257bda4e08d7c)]
    fn native_b1b257bda4e08d7c(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b1b257bda4e08d7c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b1b257bda4e08d7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B1B257BDA4E08D7C,
        GROUP_NAME,
        "count_rust_definition_b1b257bda4e08d7c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b1b257bda4e08d7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b1b257bda4e08d7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b1b257bda4e08d7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b1b257bda4e08d7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b1b257bda4e08d7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b1b257bda4e08d7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b1b257bda4e08d7c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b1b257bda4e08d7c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b1b257bda4e08d7c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b1b257bda4e08d7c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b1b257bda4e08d7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b1b257bda4e08d7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b1b257bda4e08d7c)]
    fn rust_b1b257bda4e08d7c(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b1b257bda4e08d7c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b1b257bda4e08d7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B1B257BDA4E08D7C,
        GROUP_NAME,
        "count_rust_definition_b1b257bda4e08d7c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b1b257bda4e08d7c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b1b257bda4e08d7c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b1b257bda4e08d7c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b1b257bda4e08d7c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b1b257bda4e08d7c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b1b257bda4e08d7c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b1b257bda4e08d7c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b1b257bda4e08d7c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b1b257bda4e08d7c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b1b257bda4e08d7c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b1b257bda4e08d7c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b1b257bda4e08d7c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b1b257bda4e08d7c)]
    fn reference_b1b257bda4e08d7c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b1b257bda4e08d7c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b6b09313ebf00c1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B6B09313EBF00C1C,
        GROUP_NAME,
        "count_pcre_w_primary_key_autoincrement_b6b09313ebf00c1c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b6b09313ebf00c1c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b6b09313ebf00c1c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b6b09313ebf00c1c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b6b09313ebf00c1c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b6b09313ebf00c1c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b6b09313ebf00c1c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b6b09313ebf00c1c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b6b09313ebf00c1c)]
    #[bench::space_run(args = (8usize), setup = setup_native_b6b09313ebf00c1c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b6b09313ebf00c1c)]
    #[bench::alternating(args = (10usize), setup = setup_native_b6b09313ebf00c1c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b6b09313ebf00c1c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b6b09313ebf00c1c)]
    fn native_b6b09313ebf00c1c(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b6b09313ebf00c1c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b6b09313ebf00c1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B6B09313EBF00C1C,
        GROUP_NAME,
        "count_rust_w_primary_key_autoincrement_b6b09313ebf00c1c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b6b09313ebf00c1c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b6b09313ebf00c1c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b6b09313ebf00c1c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b6b09313ebf00c1c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b6b09313ebf00c1c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b6b09313ebf00c1c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b6b09313ebf00c1c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b6b09313ebf00c1c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b6b09313ebf00c1c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b6b09313ebf00c1c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b6b09313ebf00c1c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b6b09313ebf00c1c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b6b09313ebf00c1c)]
    fn rust_b6b09313ebf00c1c(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b6b09313ebf00c1c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b6b09313ebf00c1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B6B09313EBF00C1C,
        GROUP_NAME,
        "count_rust_w_primary_key_autoincrement_b6b09313ebf00c1c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b6b09313ebf00c1c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b6b09313ebf00c1c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b6b09313ebf00c1c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b6b09313ebf00c1c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b6b09313ebf00c1c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b6b09313ebf00c1c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b6b09313ebf00c1c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b6b09313ebf00c1c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b6b09313ebf00c1c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b6b09313ebf00c1c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b6b09313ebf00c1c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b6b09313ebf00c1c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b6b09313ebf00c1c)]
    fn reference_b6b09313ebf00c1c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b6b09313ebf00c1c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dd9e837b8c9733e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DD9E837B8C9733E7,
        GROUP_NAME,
        "count_pcre_w_collate_s_w_dd9e837b8c9733e7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dd9e837b8c9733e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dd9e837b8c9733e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dd9e837b8c9733e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dd9e837b8c9733e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dd9e837b8c9733e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dd9e837b8c9733e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dd9e837b8c9733e7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dd9e837b8c9733e7)]
    #[bench::space_run(args = (8usize), setup = setup_native_dd9e837b8c9733e7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dd9e837b8c9733e7)]
    #[bench::alternating(args = (10usize), setup = setup_native_dd9e837b8c9733e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dd9e837b8c9733e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dd9e837b8c9733e7)]
    fn native_dd9e837b8c9733e7(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dd9e837b8c9733e7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dd9e837b8c9733e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DD9E837B8C9733E7,
        GROUP_NAME,
        "count_rust_w_collate_s_w_dd9e837b8c9733e7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dd9e837b8c9733e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dd9e837b8c9733e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dd9e837b8c9733e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dd9e837b8c9733e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dd9e837b8c9733e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dd9e837b8c9733e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dd9e837b8c9733e7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dd9e837b8c9733e7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dd9e837b8c9733e7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dd9e837b8c9733e7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dd9e837b8c9733e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dd9e837b8c9733e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dd9e837b8c9733e7)]
    fn rust_dd9e837b8c9733e7(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dd9e837b8c9733e7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dd9e837b8c9733e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DD9E837B8C9733E7,
        GROUP_NAME,
        "count_rust_w_collate_s_w_dd9e837b8c9733e7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dd9e837b8c9733e7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dd9e837b8c9733e7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dd9e837b8c9733e7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dd9e837b8c9733e7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dd9e837b8c9733e7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dd9e837b8c9733e7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dd9e837b8c9733e7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dd9e837b8c9733e7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dd9e837b8c9733e7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dd9e837b8c9733e7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dd9e837b8c9733e7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dd9e837b8c9733e7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dd9e837b8c9733e7)]
    fn reference_dd9e837b8c9733e7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dd9e837b8c9733e7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a4bbfaad863e04f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A4BBFAAD863E04F2,
        GROUP_NAME,
        "count_rust_s_object_a4bbfaad863e04f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a4bbfaad863e04f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a4bbfaad863e04f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a4bbfaad863e04f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a4bbfaad863e04f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a4bbfaad863e04f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a4bbfaad863e04f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a4bbfaad863e04f2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a4bbfaad863e04f2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a4bbfaad863e04f2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a4bbfaad863e04f2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a4bbfaad863e04f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a4bbfaad863e04f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a4bbfaad863e04f2)]
    fn rust_a4bbfaad863e04f2(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a4bbfaad863e04f2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a4bbfaad863e04f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A4BBFAAD863E04F2,
        GROUP_NAME,
        "count_rust_s_object_a4bbfaad863e04f2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a4bbfaad863e04f2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a4bbfaad863e04f2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a4bbfaad863e04f2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a4bbfaad863e04f2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a4bbfaad863e04f2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a4bbfaad863e04f2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a4bbfaad863e04f2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a4bbfaad863e04f2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a4bbfaad863e04f2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a4bbfaad863e04f2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a4bbfaad863e04f2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a4bbfaad863e04f2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a4bbfaad863e04f2)]
    fn reference_a4bbfaad863e04f2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a4bbfaad863e04f2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8b2037a24d771254(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8B2037A24D771254,
        GROUP_NAME,
        "count_pcre_foreign_key_s_s_8b2037a24d771254"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8b2037a24d771254)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8b2037a24d771254)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8b2037a24d771254)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8b2037a24d771254)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8b2037a24d771254)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8b2037a24d771254)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8b2037a24d771254)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8b2037a24d771254)]
    #[bench::space_run(args = (8usize), setup = setup_native_8b2037a24d771254)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8b2037a24d771254)]
    #[bench::alternating(args = (10usize), setup = setup_native_8b2037a24d771254)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8b2037a24d771254)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8b2037a24d771254)]
    fn native_8b2037a24d771254(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8b2037a24d771254"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8b2037a24d771254(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8B2037A24D771254,
        GROUP_NAME,
        "count_rust_foreign_key_s_s_8b2037a24d771254"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8b2037a24d771254)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8b2037a24d771254)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8b2037a24d771254)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8b2037a24d771254)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8b2037a24d771254)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8b2037a24d771254)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8b2037a24d771254)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8b2037a24d771254)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8b2037a24d771254)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8b2037a24d771254)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8b2037a24d771254)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8b2037a24d771254)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8b2037a24d771254)]
    fn rust_8b2037a24d771254(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8b2037a24d771254"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8b2037a24d771254(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8B2037A24D771254,
        GROUP_NAME,
        "count_rust_foreign_key_s_s_8b2037a24d771254"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8b2037a24d771254)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8b2037a24d771254)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8b2037a24d771254)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8b2037a24d771254)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8b2037a24d771254)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8b2037a24d771254)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8b2037a24d771254)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8b2037a24d771254)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8b2037a24d771254)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8b2037a24d771254)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8b2037a24d771254)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8b2037a24d771254)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8b2037a24d771254)]
    fn reference_8b2037a24d771254(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8b2037a24d771254"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2d7b38aae0f1de17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2D7B38AAE0F1DE17,
        GROUP_NAME,
        "count_rust_s_critic_2d7b38aae0f1de17"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2d7b38aae0f1de17)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2d7b38aae0f1de17)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2d7b38aae0f1de17)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2d7b38aae0f1de17)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2d7b38aae0f1de17)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2d7b38aae0f1de17)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2d7b38aae0f1de17)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2d7b38aae0f1de17)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2d7b38aae0f1de17)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2d7b38aae0f1de17)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2d7b38aae0f1de17)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2d7b38aae0f1de17)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2d7b38aae0f1de17)]
    fn rust_2d7b38aae0f1de17(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2d7b38aae0f1de17"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2d7b38aae0f1de17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2D7B38AAE0F1DE17,
        GROUP_NAME,
        "count_rust_s_critic_2d7b38aae0f1de17"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2d7b38aae0f1de17)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2d7b38aae0f1de17)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2d7b38aae0f1de17)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2d7b38aae0f1de17)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2d7b38aae0f1de17)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2d7b38aae0f1de17)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2d7b38aae0f1de17)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2d7b38aae0f1de17)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2d7b38aae0f1de17)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2d7b38aae0f1de17)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2d7b38aae0f1de17)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2d7b38aae0f1de17)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2d7b38aae0f1de17)]
    fn reference_2d7b38aae0f1de17(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2d7b38aae0f1de17"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9645c4f6fccacb61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9645C4F6FCCACB61,
        GROUP_NAME,
        "count_rust_s_script_script_s_9645c4f6fccacb61"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9645c4f6fccacb61)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9645c4f6fccacb61)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9645c4f6fccacb61)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9645c4f6fccacb61)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9645c4f6fccacb61)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9645c4f6fccacb61)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9645c4f6fccacb61)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9645c4f6fccacb61)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9645c4f6fccacb61)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9645c4f6fccacb61)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9645c4f6fccacb61)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9645c4f6fccacb61)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9645c4f6fccacb61)]
    fn rust_9645c4f6fccacb61(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9645c4f6fccacb61"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9645c4f6fccacb61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9645C4F6FCCACB61,
        GROUP_NAME,
        "count_rust_s_script_script_s_9645c4f6fccacb61"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9645c4f6fccacb61)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9645c4f6fccacb61)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9645c4f6fccacb61)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9645c4f6fccacb61)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9645c4f6fccacb61)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9645c4f6fccacb61)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9645c4f6fccacb61)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9645c4f6fccacb61)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9645c4f6fccacb61)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9645c4f6fccacb61)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9645c4f6fccacb61)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9645c4f6fccacb61)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9645c4f6fccacb61)]
    fn reference_9645c4f6fccacb61(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9645c4f6fccacb61"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_40de729e8a4ac107(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_40DE729E8A4AC107,
        GROUP_NAME,
        "count_rust_pattern_40de729e8a4ac107"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_40de729e8a4ac107)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_40de729e8a4ac107)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_40de729e8a4ac107)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_40de729e8a4ac107)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_40de729e8a4ac107)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_40de729e8a4ac107)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_40de729e8a4ac107)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_40de729e8a4ac107)]
    #[bench::space_run(args = (8usize), setup = setup_rust_40de729e8a4ac107)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_40de729e8a4ac107)]
    #[bench::alternating(args = (10usize), setup = setup_rust_40de729e8a4ac107)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_40de729e8a4ac107)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_40de729e8a4ac107)]
    fn rust_40de729e8a4ac107(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_40de729e8a4ac107"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_40de729e8a4ac107(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_40DE729E8A4AC107,
        GROUP_NAME,
        "count_rust_pattern_40de729e8a4ac107"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_40de729e8a4ac107)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_40de729e8a4ac107)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_40de729e8a4ac107)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_40de729e8a4ac107)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_40de729e8a4ac107)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_40de729e8a4ac107)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_40de729e8a4ac107)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_40de729e8a4ac107)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_40de729e8a4ac107)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_40de729e8a4ac107)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_40de729e8a4ac107)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_40de729e8a4ac107)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_40de729e8a4ac107)]
    fn reference_40de729e8a4ac107(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_40de729e8a4ac107"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9989f63cd45155c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9989F63CD45155C1, GROUP_NAME, "count_rust_s_s_9989f63cd45155c1")]
    #[bench::empty(args = (0usize), setup = setup_rust_9989f63cd45155c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9989f63cd45155c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9989f63cd45155c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9989f63cd45155c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9989f63cd45155c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9989f63cd45155c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9989f63cd45155c1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9989f63cd45155c1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9989f63cd45155c1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9989f63cd45155c1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9989f63cd45155c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9989f63cd45155c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9989f63cd45155c1)]
    fn rust_9989f63cd45155c1(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9989f63cd45155c1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9989f63cd45155c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9989F63CD45155C1,
        GROUP_NAME,
        "count_rust_s_s_9989f63cd45155c1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9989f63cd45155c1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9989f63cd45155c1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9989f63cd45155c1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9989f63cd45155c1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9989f63cd45155c1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9989f63cd45155c1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9989f63cd45155c1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9989f63cd45155c1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9989f63cd45155c1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9989f63cd45155c1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9989f63cd45155c1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9989f63cd45155c1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9989f63cd45155c1)]
    fn reference_9989f63cd45155c1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9989f63cd45155c1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e7d4c9d2c244f8c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E7D4C9D2C244F8C7,
        GROUP_NAME,
        "count_rust_s_comment_e7d4c9d2c244f8c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e7d4c9d2c244f8c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e7d4c9d2c244f8c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e7d4c9d2c244f8c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e7d4c9d2c244f8c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e7d4c9d2c244f8c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e7d4c9d2c244f8c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e7d4c9d2c244f8c7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e7d4c9d2c244f8c7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e7d4c9d2c244f8c7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e7d4c9d2c244f8c7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e7d4c9d2c244f8c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e7d4c9d2c244f8c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e7d4c9d2c244f8c7)]
    fn rust_e7d4c9d2c244f8c7(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e7d4c9d2c244f8c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e7d4c9d2c244f8c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E7D4C9D2C244F8C7,
        GROUP_NAME,
        "count_rust_s_comment_e7d4c9d2c244f8c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e7d4c9d2c244f8c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e7d4c9d2c244f8c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e7d4c9d2c244f8c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e7d4c9d2c244f8c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e7d4c9d2c244f8c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e7d4c9d2c244f8c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e7d4c9d2c244f8c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e7d4c9d2c244f8c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e7d4c9d2c244f8c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e7d4c9d2c244f8c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e7d4c9d2c244f8c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e7d4c9d2c244f8c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e7d4c9d2c244f8c7)]
    fn reference_e7d4c9d2c244f8c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e7d4c9d2c244f8c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5e9a4882dd7a2ffa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5E9A4882DD7A2FFA,
        GROUP_NAME,
        "count_rust_s_s_yacc_c_5e9a4882dd7a2ffa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5e9a4882dd7a2ffa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5e9a4882dd7a2ffa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5e9a4882dd7a2ffa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5e9a4882dd7a2ffa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5e9a4882dd7a2ffa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5e9a4882dd7a2ffa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5e9a4882dd7a2ffa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5e9a4882dd7a2ffa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5e9a4882dd7a2ffa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5e9a4882dd7a2ffa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5e9a4882dd7a2ffa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5e9a4882dd7a2ffa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5e9a4882dd7a2ffa)]
    fn rust_5e9a4882dd7a2ffa(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5e9a4882dd7a2ffa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5e9a4882dd7a2ffa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5E9A4882DD7A2FFA,
        GROUP_NAME,
        "count_rust_s_s_yacc_c_5e9a4882dd7a2ffa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5e9a4882dd7a2ffa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5e9a4882dd7a2ffa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5e9a4882dd7a2ffa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5e9a4882dd7a2ffa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5e9a4882dd7a2ffa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5e9a4882dd7a2ffa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5e9a4882dd7a2ffa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5e9a4882dd7a2ffa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5e9a4882dd7a2ffa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5e9a4882dd7a2ffa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5e9a4882dd7a2ffa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5e9a4882dd7a2ffa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5e9a4882dd7a2ffa)]
    fn reference_5e9a4882dd7a2ffa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5e9a4882dd7a2ffa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dbd04e744568080f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DBD04E744568080F,
        GROUP_NAME,
        "count_rust_gitlab_commit_a_fa_dbd04e744568080f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dbd04e744568080f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dbd04e744568080f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dbd04e744568080f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dbd04e744568080f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dbd04e744568080f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dbd04e744568080f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dbd04e744568080f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dbd04e744568080f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dbd04e744568080f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dbd04e744568080f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dbd04e744568080f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dbd04e744568080f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dbd04e744568080f)]
    fn rust_dbd04e744568080f(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dbd04e744568080f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dbd04e744568080f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DBD04E744568080F,
        GROUP_NAME,
        "count_rust_gitlab_commit_a_fa_dbd04e744568080f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dbd04e744568080f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dbd04e744568080f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dbd04e744568080f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dbd04e744568080f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dbd04e744568080f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dbd04e744568080f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dbd04e744568080f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dbd04e744568080f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dbd04e744568080f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dbd04e744568080f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dbd04e744568080f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dbd04e744568080f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dbd04e744568080f)]
    fn reference_dbd04e744568080f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dbd04e744568080f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_48ab2efdf8d83fd2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_48AB2EFDF8D83FD2,
        GROUP_NAME,
        "count_rust_puppet_stack_rb_in_48ab2efdf8d83fd2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_48ab2efdf8d83fd2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_48ab2efdf8d83fd2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_48ab2efdf8d83fd2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_48ab2efdf8d83fd2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_48ab2efdf8d83fd2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_48ab2efdf8d83fd2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_48ab2efdf8d83fd2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_48ab2efdf8d83fd2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_48ab2efdf8d83fd2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_48ab2efdf8d83fd2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_48ab2efdf8d83fd2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_48ab2efdf8d83fd2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_48ab2efdf8d83fd2)]
    fn rust_48ab2efdf8d83fd2(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_48ab2efdf8d83fd2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_48ab2efdf8d83fd2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_48AB2EFDF8D83FD2,
        GROUP_NAME,
        "count_rust_puppet_stack_rb_in_48ab2efdf8d83fd2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_48ab2efdf8d83fd2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_48ab2efdf8d83fd2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_48ab2efdf8d83fd2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_48ab2efdf8d83fd2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_48ab2efdf8d83fd2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_48ab2efdf8d83fd2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_48ab2efdf8d83fd2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_48ab2efdf8d83fd2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_48ab2efdf8d83fd2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_48ab2efdf8d83fd2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_48ab2efdf8d83fd2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_48ab2efdf8d83fd2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_48ab2efdf8d83fd2)]
    fn reference_48ab2efdf8d83fd2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_48ab2efdf8d83fd2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fca72d96cbb67ce4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FCA72D96CBB67CE4,
        GROUP_NAME,
        "count_rust_s_s_line_s_fca72d96cbb67ce4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fca72d96cbb67ce4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fca72d96cbb67ce4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fca72d96cbb67ce4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fca72d96cbb67ce4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fca72d96cbb67ce4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fca72d96cbb67ce4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fca72d96cbb67ce4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fca72d96cbb67ce4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fca72d96cbb67ce4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fca72d96cbb67ce4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fca72d96cbb67ce4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fca72d96cbb67ce4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fca72d96cbb67ce4)]
    fn rust_fca72d96cbb67ce4(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fca72d96cbb67ce4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fca72d96cbb67ce4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FCA72D96CBB67CE4,
        GROUP_NAME,
        "count_rust_s_s_line_s_fca72d96cbb67ce4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fca72d96cbb67ce4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fca72d96cbb67ce4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fca72d96cbb67ce4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fca72d96cbb67ce4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fca72d96cbb67ce4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fca72d96cbb67ce4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fca72d96cbb67ce4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fca72d96cbb67ce4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fca72d96cbb67ce4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fca72d96cbb67ce4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fca72d96cbb67ce4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fca72d96cbb67ce4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fca72d96cbb67ce4)]
    fn reference_fca72d96cbb67ce4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fca72d96cbb67ce4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_642f1ac5b456ab5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_642F1AC5B456AB5C, GROUP_NAME, "count_rust_n_n_s_642f1ac5b456ab5c")]
    #[bench::empty(args = (0usize), setup = setup_rust_642f1ac5b456ab5c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_642f1ac5b456ab5c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_642f1ac5b456ab5c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_642f1ac5b456ab5c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_642f1ac5b456ab5c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_642f1ac5b456ab5c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_642f1ac5b456ab5c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_642f1ac5b456ab5c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_642f1ac5b456ab5c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_642f1ac5b456ab5c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_642f1ac5b456ab5c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_642f1ac5b456ab5c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_642f1ac5b456ab5c)]
    fn rust_642f1ac5b456ab5c(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_642f1ac5b456ab5c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_642f1ac5b456ab5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_642F1AC5B456AB5C,
        GROUP_NAME,
        "count_rust_n_n_s_642f1ac5b456ab5c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_642f1ac5b456ab5c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_642f1ac5b456ab5c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_642f1ac5b456ab5c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_642f1ac5b456ab5c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_642f1ac5b456ab5c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_642f1ac5b456ab5c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_642f1ac5b456ab5c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_642f1ac5b456ab5c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_642f1ac5b456ab5c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_642f1ac5b456ab5c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_642f1ac5b456ab5c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_642f1ac5b456ab5c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_642f1ac5b456ab5c)]
    fn reference_642f1ac5b456ab5c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_642f1ac5b456ab5c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9dcaf091078d40b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9DCAF091078D40B3,
        GROUP_NAME,
        "count_pcre_0_200_teams_d_9dcaf091078d40b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9dcaf091078d40b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9dcaf091078d40b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9dcaf091078d40b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9dcaf091078d40b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9dcaf091078d40b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9dcaf091078d40b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9dcaf091078d40b3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9dcaf091078d40b3)]
    #[bench::space_run(args = (8usize), setup = setup_native_9dcaf091078d40b3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9dcaf091078d40b3)]
    #[bench::alternating(args = (10usize), setup = setup_native_9dcaf091078d40b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9dcaf091078d40b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9dcaf091078d40b3)]
    fn native_9dcaf091078d40b3(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9dcaf091078d40b3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9dcaf091078d40b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9DCAF091078D40B3,
        GROUP_NAME,
        "count_rust_0_200_teams_d_9dcaf091078d40b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9dcaf091078d40b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9dcaf091078d40b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9dcaf091078d40b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9dcaf091078d40b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9dcaf091078d40b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9dcaf091078d40b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9dcaf091078d40b3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9dcaf091078d40b3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9dcaf091078d40b3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9dcaf091078d40b3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9dcaf091078d40b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9dcaf091078d40b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9dcaf091078d40b3)]
    fn rust_9dcaf091078d40b3(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9dcaf091078d40b3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9dcaf091078d40b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9DCAF091078D40B3,
        GROUP_NAME,
        "count_rust_0_200_teams_d_9dcaf091078d40b3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9dcaf091078d40b3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9dcaf091078d40b3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9dcaf091078d40b3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9dcaf091078d40b3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9dcaf091078d40b3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9dcaf091078d40b3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9dcaf091078d40b3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9dcaf091078d40b3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9dcaf091078d40b3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9dcaf091078d40b3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9dcaf091078d40b3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9dcaf091078d40b3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9dcaf091078d40b3)]
    fn reference_9dcaf091078d40b3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9dcaf091078d40b3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2441e82f83eb2a09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2441E82F83EB2A09, GROUP_NAME, "count_rust_d_deg_2441e82f83eb2a09")]
    #[bench::empty(args = (0usize), setup = setup_rust_2441e82f83eb2a09)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2441e82f83eb2a09)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2441e82f83eb2a09)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2441e82f83eb2a09)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2441e82f83eb2a09)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2441e82f83eb2a09)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2441e82f83eb2a09)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2441e82f83eb2a09)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2441e82f83eb2a09)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2441e82f83eb2a09)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2441e82f83eb2a09)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2441e82f83eb2a09)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2441e82f83eb2a09)]
    fn rust_2441e82f83eb2a09(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2441e82f83eb2a09"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2441e82f83eb2a09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2441E82F83EB2A09,
        GROUP_NAME,
        "count_rust_d_deg_2441e82f83eb2a09"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2441e82f83eb2a09)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2441e82f83eb2a09)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2441e82f83eb2a09)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2441e82f83eb2a09)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2441e82f83eb2a09)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2441e82f83eb2a09)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2441e82f83eb2a09)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2441e82f83eb2a09)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2441e82f83eb2a09)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2441e82f83eb2a09)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2441e82f83eb2a09)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2441e82f83eb2a09)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2441e82f83eb2a09)]
    fn reference_2441e82f83eb2a09(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2441e82f83eb2a09"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_04becd472faf1239(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_04BECD472FAF1239,
        GROUP_NAME,
        "count_rust_x0d_x0a_s_04becd472faf1239"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_04becd472faf1239)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_04becd472faf1239)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_04becd472faf1239)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_04becd472faf1239)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_04becd472faf1239)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_04becd472faf1239)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_04becd472faf1239)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_04becd472faf1239)]
    #[bench::space_run(args = (8usize), setup = setup_rust_04becd472faf1239)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_04becd472faf1239)]
    #[bench::alternating(args = (10usize), setup = setup_rust_04becd472faf1239)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_04becd472faf1239)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_04becd472faf1239)]
    fn rust_04becd472faf1239(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_04becd472faf1239"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_04becd472faf1239(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_04BECD472FAF1239,
        GROUP_NAME,
        "count_rust_x0d_x0a_s_04becd472faf1239"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_04becd472faf1239)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_04becd472faf1239)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_04becd472faf1239)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_04becd472faf1239)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_04becd472faf1239)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_04becd472faf1239)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_04becd472faf1239)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_04becd472faf1239)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_04becd472faf1239)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_04becd472faf1239)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_04becd472faf1239)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_04becd472faf1239)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_04becd472faf1239)]
    fn reference_04becd472faf1239(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_04becd472faf1239"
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
                criterion::BenchmarkId::new(NATIVE_41BA10A77DE9ED06.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_41ba10a77de9ed06(regime);
                    bencher.iter(|| native_41ba10a77de9ed06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_41BA10A77DE9ED06.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_41ba10a77de9ed06(regime);
                    bencher.iter(|| rust_41ba10a77de9ed06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_41BA10A77DE9ED06.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_41ba10a77de9ed06(regime);
                    bencher.iter(|| reference_41ba10a77de9ed06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_92D6E2A874AED9AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_92d6e2a874aed9ac(regime);
                    bencher.iter(|| rust_92d6e2a874aed9ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_92D6E2A874AED9AC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_92d6e2a874aed9ac(regime);
                    bencher.iter(|| reference_92d6e2a874aed9ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5FCDD7556B86ADDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5fcdd7556b86addf(regime);
                    bencher.iter(|| rust_5fcdd7556b86addf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5FCDD7556B86ADDF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5fcdd7556b86addf(regime);
                    bencher.iter(|| reference_5fcdd7556b86addf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EC7CE29F9779328A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ec7ce29f9779328a(regime);
                    bencher.iter(|| native_ec7ce29f9779328a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC7CE29F9779328A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec7ce29f9779328a(regime);
                    bencher.iter(|| rust_ec7ce29f9779328a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC7CE29F9779328A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec7ce29f9779328a(regime);
                    bencher.iter(|| reference_ec7ce29f9779328a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3F774DF7CE33E3C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3f774df7ce33e3c3(regime);
                    bencher.iter(|| native_3f774df7ce33e3c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3F774DF7CE33E3C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3f774df7ce33e3c3(regime);
                    bencher.iter(|| rust_3f774df7ce33e3c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3F774DF7CE33E3C3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3f774df7ce33e3c3(regime);
                    bencher.iter(|| reference_3f774df7ce33e3c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EFEBBDB6DABFF2B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_efebbdb6dabff2b4(regime);
                    bencher.iter(|| native_efebbdb6dabff2b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EFEBBDB6DABFF2B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_efebbdb6dabff2b4(regime);
                    bencher.iter(|| rust_efebbdb6dabff2b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EFEBBDB6DABFF2B4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_efebbdb6dabff2b4(regime);
                    bencher.iter(|| reference_efebbdb6dabff2b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4851E5BDA521F8A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4851e5bda521f8a1(regime);
                    bencher.iter(|| native_4851e5bda521f8a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4851E5BDA521F8A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4851e5bda521f8a1(regime);
                    bencher.iter(|| rust_4851e5bda521f8a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4851E5BDA521F8A1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4851e5bda521f8a1(regime);
                    bencher.iter(|| reference_4851e5bda521f8a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_49DA37547AAF3D5C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_49da37547aaf3d5c(regime);
                    bencher.iter(|| native_49da37547aaf3d5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_49DA37547AAF3D5C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_49da37547aaf3d5c(regime);
                    bencher.iter(|| rust_49da37547aaf3d5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_49DA37547AAF3D5C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_49da37547aaf3d5c(regime);
                    bencher.iter(|| reference_49da37547aaf3d5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E6A63996E1D8E026.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e6a63996e1d8e026(regime);
                    bencher.iter(|| native_e6a63996e1d8e026(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E6A63996E1D8E026.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e6a63996e1d8e026(regime);
                    bencher.iter(|| rust_e6a63996e1d8e026(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E6A63996E1D8E026.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e6a63996e1d8e026(regime);
                    bencher.iter(|| reference_e6a63996e1d8e026(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_77BEEBC4C5A9457C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_77beebc4c5a9457c(regime);
                    bencher.iter(|| native_77beebc4c5a9457c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_77BEEBC4C5A9457C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_77beebc4c5a9457c(regime);
                    bencher.iter(|| rust_77beebc4c5a9457c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_77BEEBC4C5A9457C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_77beebc4c5a9457c(regime);
                    bencher.iter(|| reference_77beebc4c5a9457c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5BDD8C8BD68405BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5bdd8c8bd68405bb(regime);
                    bencher.iter(|| rust_5bdd8c8bd68405bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5BDD8C8BD68405BB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5bdd8c8bd68405bb(regime);
                    bencher.iter(|| reference_5bdd8c8bd68405bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_15872B1B03F9D7F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_15872b1b03f9d7f0(regime);
                    bencher.iter(|| rust_15872b1b03f9d7f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_15872B1B03F9D7F0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_15872b1b03f9d7f0(regime);
                    bencher.iter(|| reference_15872b1b03f9d7f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_608ABBFF21B20555.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_608abbff21b20555(regime);
                    bencher.iter(|| rust_608abbff21b20555(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_608ABBFF21B20555.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_608abbff21b20555(regime);
                    bencher.iter(|| reference_608abbff21b20555(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_35A3790889D3187D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_35a3790889d3187d(regime);
                    bencher.iter(|| native_35a3790889d3187d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_35A3790889D3187D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_35a3790889d3187d(regime);
                    bencher.iter(|| rust_35a3790889d3187d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_35A3790889D3187D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_35a3790889d3187d(regime);
                    bencher.iter(|| reference_35a3790889d3187d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B1B257BDA4E08D7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b1b257bda4e08d7c(regime);
                    bencher.iter(|| native_b1b257bda4e08d7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B1B257BDA4E08D7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b1b257bda4e08d7c(regime);
                    bencher.iter(|| rust_b1b257bda4e08d7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B1B257BDA4E08D7C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b1b257bda4e08d7c(regime);
                    bencher.iter(|| reference_b1b257bda4e08d7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B6B09313EBF00C1C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b6b09313ebf00c1c(regime);
                    bencher.iter(|| native_b6b09313ebf00c1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B6B09313EBF00C1C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b6b09313ebf00c1c(regime);
                    bencher.iter(|| rust_b6b09313ebf00c1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B6B09313EBF00C1C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b6b09313ebf00c1c(regime);
                    bencher.iter(|| reference_b6b09313ebf00c1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DD9E837B8C9733E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dd9e837b8c9733e7(regime);
                    bencher.iter(|| native_dd9e837b8c9733e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DD9E837B8C9733E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dd9e837b8c9733e7(regime);
                    bencher.iter(|| rust_dd9e837b8c9733e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DD9E837B8C9733E7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dd9e837b8c9733e7(regime);
                    bencher.iter(|| reference_dd9e837b8c9733e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A4BBFAAD863E04F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a4bbfaad863e04f2(regime);
                    bencher.iter(|| rust_a4bbfaad863e04f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A4BBFAAD863E04F2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a4bbfaad863e04f2(regime);
                    bencher.iter(|| reference_a4bbfaad863e04f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8B2037A24D771254.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8b2037a24d771254(regime);
                    bencher.iter(|| native_8b2037a24d771254(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8B2037A24D771254.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8b2037a24d771254(regime);
                    bencher.iter(|| rust_8b2037a24d771254(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8B2037A24D771254.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8b2037a24d771254(regime);
                    bencher.iter(|| reference_8b2037a24d771254(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2D7B38AAE0F1DE17.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2d7b38aae0f1de17(regime);
                    bencher.iter(|| rust_2d7b38aae0f1de17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2D7B38AAE0F1DE17.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2d7b38aae0f1de17(regime);
                    bencher.iter(|| reference_2d7b38aae0f1de17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9645C4F6FCCACB61.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9645c4f6fccacb61(regime);
                    bencher.iter(|| rust_9645c4f6fccacb61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9645C4F6FCCACB61.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9645c4f6fccacb61(regime);
                    bencher.iter(|| reference_9645c4f6fccacb61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_40DE729E8A4AC107.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_40de729e8a4ac107(regime);
                    bencher.iter(|| rust_40de729e8a4ac107(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_40DE729E8A4AC107.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_40de729e8a4ac107(regime);
                    bencher.iter(|| reference_40de729e8a4ac107(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9989F63CD45155C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9989f63cd45155c1(regime);
                    bencher.iter(|| rust_9989f63cd45155c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9989F63CD45155C1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9989f63cd45155c1(regime);
                    bencher.iter(|| reference_9989f63cd45155c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E7D4C9D2C244F8C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e7d4c9d2c244f8c7(regime);
                    bencher.iter(|| rust_e7d4c9d2c244f8c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E7D4C9D2C244F8C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e7d4c9d2c244f8c7(regime);
                    bencher.iter(|| reference_e7d4c9d2c244f8c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5E9A4882DD7A2FFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5e9a4882dd7a2ffa(regime);
                    bencher.iter(|| rust_5e9a4882dd7a2ffa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5E9A4882DD7A2FFA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5e9a4882dd7a2ffa(regime);
                    bencher.iter(|| reference_5e9a4882dd7a2ffa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DBD04E744568080F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dbd04e744568080f(regime);
                    bencher.iter(|| rust_dbd04e744568080f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DBD04E744568080F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dbd04e744568080f(regime);
                    bencher.iter(|| reference_dbd04e744568080f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_48AB2EFDF8D83FD2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_48ab2efdf8d83fd2(regime);
                    bencher.iter(|| rust_48ab2efdf8d83fd2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_48AB2EFDF8D83FD2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_48ab2efdf8d83fd2(regime);
                    bencher.iter(|| reference_48ab2efdf8d83fd2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FCA72D96CBB67CE4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fca72d96cbb67ce4(regime);
                    bencher.iter(|| rust_fca72d96cbb67ce4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FCA72D96CBB67CE4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fca72d96cbb67ce4(regime);
                    bencher.iter(|| reference_fca72d96cbb67ce4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_642F1AC5B456AB5C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_642f1ac5b456ab5c(regime);
                    bencher.iter(|| rust_642f1ac5b456ab5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_642F1AC5B456AB5C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_642f1ac5b456ab5c(regime);
                    bencher.iter(|| reference_642f1ac5b456ab5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9DCAF091078D40B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9dcaf091078d40b3(regime);
                    bencher.iter(|| native_9dcaf091078d40b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9DCAF091078D40B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9dcaf091078d40b3(regime);
                    bencher.iter(|| rust_9dcaf091078d40b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9DCAF091078D40B3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9dcaf091078d40b3(regime);
                    bencher.iter(|| reference_9dcaf091078d40b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2441E82F83EB2A09.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2441e82f83eb2a09(regime);
                    bencher.iter(|| rust_2441e82f83eb2a09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2441E82F83EB2A09.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2441e82f83eb2a09(regime);
                    bencher.iter(|| reference_2441e82f83eb2a09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_04BECD472FAF1239.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_04becd472faf1239(regime);
                    bencher.iter(|| rust_04becd472faf1239(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_04BECD472FAF1239.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_04becd472faf1239(regime);
                    bencher.iter(|| reference_04becd472faf1239(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_41BA10A77DE9ED06 , RUST_41BA10A77DE9ED06 , REFERENCE_41BA10A77DE9ED06 , RUST_92D6E2A874AED9AC , REFERENCE_92D6E2A874AED9AC , RUST_5FCDD7556B86ADDF , REFERENCE_5FCDD7556B86ADDF , NATIVE_EC7CE29F9779328A , RUST_EC7CE29F9779328A , REFERENCE_EC7CE29F9779328A , NATIVE_3F774DF7CE33E3C3 , RUST_3F774DF7CE33E3C3 , REFERENCE_3F774DF7CE33E3C3 , NATIVE_EFEBBDB6DABFF2B4 , RUST_EFEBBDB6DABFF2B4 , REFERENCE_EFEBBDB6DABFF2B4 , NATIVE_4851E5BDA521F8A1 , RUST_4851E5BDA521F8A1 , REFERENCE_4851E5BDA521F8A1 , NATIVE_49DA37547AAF3D5C , RUST_49DA37547AAF3D5C , REFERENCE_49DA37547AAF3D5C , NATIVE_E6A63996E1D8E026 , RUST_E6A63996E1D8E026 , REFERENCE_E6A63996E1D8E026 , NATIVE_77BEEBC4C5A9457C , RUST_77BEEBC4C5A9457C , REFERENCE_77BEEBC4C5A9457C , RUST_5BDD8C8BD68405BB , REFERENCE_5BDD8C8BD68405BB , RUST_15872B1B03F9D7F0 , REFERENCE_15872B1B03F9D7F0 , RUST_608ABBFF21B20555 , REFERENCE_608ABBFF21B20555 , NATIVE_35A3790889D3187D , RUST_35A3790889D3187D , REFERENCE_35A3790889D3187D , NATIVE_B1B257BDA4E08D7C , RUST_B1B257BDA4E08D7C , REFERENCE_B1B257BDA4E08D7C , NATIVE_B6B09313EBF00C1C , RUST_B6B09313EBF00C1C , REFERENCE_B6B09313EBF00C1C , NATIVE_DD9E837B8C9733E7 , RUST_DD9E837B8C9733E7 , REFERENCE_DD9E837B8C9733E7 , RUST_A4BBFAAD863E04F2 , REFERENCE_A4BBFAAD863E04F2 , NATIVE_8B2037A24D771254 , RUST_8B2037A24D771254 , REFERENCE_8B2037A24D771254 , RUST_2D7B38AAE0F1DE17 , REFERENCE_2D7B38AAE0F1DE17 , RUST_9645C4F6FCCACB61 , REFERENCE_9645C4F6FCCACB61 , RUST_40DE729E8A4AC107 , REFERENCE_40DE729E8A4AC107 , RUST_9989F63CD45155C1 , REFERENCE_9989F63CD45155C1 , RUST_E7D4C9D2C244F8C7 , REFERENCE_E7D4C9D2C244F8C7 , RUST_5E9A4882DD7A2FFA , REFERENCE_5E9A4882DD7A2FFA , RUST_DBD04E744568080F , REFERENCE_DBD04E744568080F , RUST_48AB2EFDF8D83FD2 , REFERENCE_48AB2EFDF8D83FD2 , RUST_FCA72D96CBB67CE4 , REFERENCE_FCA72D96CBB67CE4 , RUST_642F1AC5B456AB5C , REFERENCE_642F1AC5B456AB5C , NATIVE_9DCAF091078D40B3 , RUST_9DCAF091078D40B3 , REFERENCE_9DCAF091078D40B3 , RUST_2441E82F83EB2A09 , REFERENCE_2441E82F83EB2A09 , RUST_04BECD472FAF1239 , REFERENCE_04BECD472FAF1239] , } , } ,);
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
