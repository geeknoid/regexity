//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_anchored_019";
regexity::regex!(Native0, "^get[A-Z]{1}[\\w+]*Options$", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^get[A-Z]{1}[\\w+]*Options$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^\\$2[axy]\\$(\\d\\d)\\$[\\.\\/0-9A-Za-z]{22}",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^\\$2[axy]\\$(\\d\\d)\\$[\\.\\/0-9A-Za-z]{22}",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^HTTP/1\\.[01] (\\d+) (.+)", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^HTTP/1\\.[01] (\\d+) (.+)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\A [BCIL]<(.*)>\\z", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\A [BCIL]<(.*)>\\z", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\A [\"'] \\s* ['\"] \\z", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\A [\"'] \\s* ['\"] \\z", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^_(?:[a-zA-Z0-9]+?)\\\\'(.*)\\\\'$",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^_(?:[a-zA-Z0-9]+?)\\\\'(.*)\\\\'$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^2nd.+?(\\d\\d\\.\\d\\d)", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^2nd.+?(\\d\\d\\.\\d\\d)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^3rd.+?(\\d\\d\\.\\d\\d)", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^3rd.+?(\\d\\d\\.\\d\\d)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^Cod.+?(\\d\\d\\.\\d\\d)", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^Cod.+?(\\d\\d\\.\\d\\d)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^1st.+?(\\d\\d\\.\\d\\d)", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^1st.+?(\\d\\d\\.\\d\\d)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^Gen.+?(\\d+)", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^Gen.+?(\\d+)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^SET STATEMENT.+?\\sFOR\\s+", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^SET STATEMENT.+?\\sFOR\\s+", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^0x(\\d|[a-f])+$", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^0x(\\d|[a-f])+$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "\\A [\\x09\\x20]+ ([^\\x0D\\x0A]*)",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\A [\\x09\\x20]+ ([^\\x0D\\x0A]*)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^\\(TAG [\"a-z0-9]+\\)\\s*", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^\\(TAG [\"a-z0-9]+\\)\\s*", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^msgstr\\s+(\".*\")", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^msgstr\\s+(\".*\")", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^msgid\\s+(\".*\")", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^msgid\\s+(\".*\")", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^msgid_plural\\s+(\".*\")", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^msgid_plural\\s+(\".*\")", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^msgctxt\\s+(\".*\")", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^msgctxt\\s+(\".*\")", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^KW\\s+([A-Z]+)", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^KW\\s+([A-Z]+)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^AC\\s+([A-Z0-9]+)", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^AC\\s+([A-Z0-9]+)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^>FGENESH:\\s+(\\d+)", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^>FGENESH:\\s+(\\d+)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^Cutoff:\\s+(\\S+)", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^Cutoff:\\s+(\\S+)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^LOCUS\\s+(\\S+)", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^LOCUS\\s+(\\S+)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^BEGIN_SEQUENCE\\s+(\\S+)", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^BEGIN_SEQUENCE\\s+(\\S+)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^lang\\s+(\\S+)\\s+", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^lang\\s+(\\S+)\\s+", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\Aalias\\s+(\\S+)\\s+\"(.*)\"", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\Aalias\\s+(\\S+)\\s+\"(.*)\"", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^\\#=GS\\s+(\\S+)\\s+AC\\s+(\\S+)",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^\\#=GS\\s+(\\S+)\\s+AC\\s+(\\S+)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "^set-cookie:[\\s]+([^=]+)=([^;]+)",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^set-cookie:[\\s]+([^=]+)=([^;]+)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^namespace\\s+([^;]+);", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^namespace\\s+([^;]+);", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^ACCESSION\\s+(.*)", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^ACCESSION\\s+(.*)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^PERL_LIB = .+", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^PERL_LIB = .+", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 12530usize,
        id: "145b0d69b24a9dae",
        pattern: "^get[A-Z]{1}[\\w+]*Options$",
        engine: "PHP PCRE2",
        url: "https://github.com/octobercms/october/blob/22c0725ad6f2de7bcbf01745decdcd0c67338f62/modules/cms/twig/DebugExtension.php",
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
        index: 11699usize,
        id: "df35c9a4fe7b5951",
        pattern: "^\\$2[axy]\\$(\\d\\d)\\$[\\.\\/0-9A-Za-z]{22}",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/base/Security.php",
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
        index: 10733usize,
        id: "2f9d39757d8111f0",
        pattern: "^HTTP/1\\.[01] (\\d+) (.+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Root/HTTPget.pm",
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
        index: 6953usize,
        id: "4d1651a85694bb1d",
        pattern: "\\A [BCIL]<(.*)>\\z",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/Documentation/RequirePackageMatchesPodName.pm",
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
        index: 6952usize,
        id: "9473c711e328005d",
        pattern: "\\A [\"'] \\s* ['\"] \\z",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/ValuesAndExpressions/ProhibitEmptyQuotes.pm",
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
        index: 12343usize,
        id: "27e0432ef975c5db",
        pattern: "^_(?:[a-zA-Z0-9]+?)\\\\'(.*)\\\\'$",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Database/Schema/MysqlSchemaDialect.php",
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
        index: 10522usize,
        id: "20771a6b9bba72d8",
        pattern: "^2nd.+?(\\d\\d\\.\\d\\d)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/CodonUsage/IO.pm",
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
        index: 10523usize,
        id: "44b74b010ce49059",
        pattern: "^3rd.+?(\\d\\d\\.\\d\\d)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/CodonUsage/IO.pm",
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
        index: 10694usize,
        id: "8a6b5603ddd6c6ee",
        pattern: "^Cod.+?(\\d\\d\\.\\d\\d)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/CodonUsage/IO.pm",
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
        index: 10519usize,
        id: "abe1b0432b1d3b04",
        pattern: "^1st.+?(\\d\\d\\.\\d\\d)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/CodonUsage/IO.pm",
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
        index: 10722usize,
        id: "34ea1f8911ffc389",
        pattern: "^Gen.+?(\\d+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/CodonUsage/IO.pm",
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
        index: 10842usize,
        id: "b6e7be034aec07ec",
        pattern: "^SET STATEMENT.+?\\sFOR\\s+",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-wpdb.php",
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
        index: 10506usize,
        id: "94a6a440eef242cf",
        pattern: "^0x(\\d|[a-f])+$",
        engine: "PCRE",
        url: "https://github.com/cornet/ccze/blob/da40b194db910de610faccbabe559ed79c0b4411/src/ccze-wordcolor.c",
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
        index: 6955usize,
        id: "91341edda5ea078a",
        pattern: "\\A [\\x09\\x20]+ ([^\\x0D\\x0A]*)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/HTTP/Tiny.pm",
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
        index: 11732usize,
        id: "2146e0fd374e5bd6",
        pattern: "^\\(TAG [\"a-z0-9]+\\)\\s*",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_result_index.php",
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
        index: 12721usize,
        id: "0974abe3539bed2e",
        pattern: "^msgstr\\s+(\".*\")",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/pomo/po.php",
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
        index: 12718usize,
        id: "4bf086c4b8d25444",
        pattern: "^msgid\\s+(\".*\")",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/pomo/po.php",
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
        index: 12719usize,
        id: "59442205bb7a3ae7",
        pattern: "^msgid_plural\\s+(\".*\")",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/pomo/po.php",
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
        index: 12717usize,
        id: "f1581b633432828a",
        pattern: "^msgctxt\\s+(\".*\")",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/pomo/po.php",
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
        index: 10788usize,
        id: "37ef1c1ec3562a85",
        pattern: "^KW\\s+([A-Z]+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Index/Swissprot.pm",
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
        index: 10669usize,
        id: "7ec87e1264248df5",
        pattern: "^AC\\s+([A-Z0-9]+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Index/Swissprot.pm",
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
        index: 10624usize,
        id: "34880749200857d1",
        pattern: "^>FGENESH:\\s+(\\d+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Tools/Fgenesh.pm",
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
        index: 10698usize,
        id: "480d95f71f2d6dc9",
        pattern: "^Cutoff:\\s+(\\S+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/SearchIO/erpin.pm",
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
        index: 10791usize,
        id: "97b7d67db0a34196",
        pattern: "^LOCUS\\s+(\\S+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Index/GenBank.pm",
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
        index: 10675usize,
        id: "c0673f73e2873fc5",
        pattern: "^BEGIN_SEQUENCE\\s+(\\S+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/SeqIO/phd.pm",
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
        index: 12688usize,
        id: "686dd587bcfadb60",
        pattern: "^lang\\s+(\\S+)\\s+",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/build/cf_to_html",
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
        index: 7204usize,
        id: "7e8fc36fd22f600c",
        pattern: "\\Aalias\\s+(\\S+)\\s+\"(.*)\"",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/CPAN/Common/Index/Mirror.pm",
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
        index: 11692usize,
        id: "6071b56545c8084b",
        pattern: "^\\#=GS\\s+(\\S+)\\s+AC\\s+(\\S+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/AlignIO/selex.pm",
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
        index: 12845usize,
        id: "04bfa97eb00652f5",
        pattern: "^set-cookie:[\\s]+([^=]+)=([^;]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-snoopy.php",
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
        index: 12729usize,
        id: "c566df94cef46eb8",
        pattern: "^namespace\\s+([^;]+);",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/Framework/Migration/MigrationIndexerSafeguard.php",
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
        index: 10668usize,
        id: "7ef5fb2cc039b31c",
        pattern: "^ACCESSION\\s+(.*)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Index/GenBank.pm",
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
        index: 10817usize,
        id: "089bd41449260096",
        pattern: "^PERL_LIB = .+",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/testdist/MI-EUMM/inc/Module/Install/Makefile.pm",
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
    fn setup_native_145b0d69b24a9dae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_145B0D69B24A9DAE,
        GROUP_NAME,
        "count_pcre_get_a_z_1_145b0d69b24a9dae"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_145b0d69b24a9dae)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_145b0d69b24a9dae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_145b0d69b24a9dae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_145b0d69b24a9dae)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_145b0d69b24a9dae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_145b0d69b24a9dae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_145b0d69b24a9dae)]
    #[bench::zero_run(args = (7usize), setup = setup_native_145b0d69b24a9dae)]
    #[bench::space_run(args = (8usize), setup = setup_native_145b0d69b24a9dae)]
    #[bench::newline_run(args = (9usize), setup = setup_native_145b0d69b24a9dae)]
    #[bench::alternating(args = (10usize), setup = setup_native_145b0d69b24a9dae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_145b0d69b24a9dae)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_145b0d69b24a9dae)]
    fn native_145b0d69b24a9dae(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_145b0d69b24a9dae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_145b0d69b24a9dae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_145B0D69B24A9DAE,
        GROUP_NAME,
        "count_rust_get_a_z_1_145b0d69b24a9dae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_145b0d69b24a9dae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_145b0d69b24a9dae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_145b0d69b24a9dae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_145b0d69b24a9dae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_145b0d69b24a9dae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_145b0d69b24a9dae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_145b0d69b24a9dae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_145b0d69b24a9dae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_145b0d69b24a9dae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_145b0d69b24a9dae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_145b0d69b24a9dae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_145b0d69b24a9dae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_145b0d69b24a9dae)]
    fn rust_145b0d69b24a9dae(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_145b0d69b24a9dae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_145b0d69b24a9dae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_145B0D69B24A9DAE,
        GROUP_NAME,
        "count_rust_get_a_z_1_145b0d69b24a9dae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_145b0d69b24a9dae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_145b0d69b24a9dae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_145b0d69b24a9dae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_145b0d69b24a9dae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_145b0d69b24a9dae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_145b0d69b24a9dae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_145b0d69b24a9dae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_145b0d69b24a9dae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_145b0d69b24a9dae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_145b0d69b24a9dae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_145b0d69b24a9dae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_145b0d69b24a9dae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_145b0d69b24a9dae)]
    fn reference_145b0d69b24a9dae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_145b0d69b24a9dae"
        );
        std::hint::black_box(result)
    }
    fn setup_native_df35c9a4fe7b5951(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DF35C9A4FE7B5951,
        GROUP_NAME,
        "count_pcre_2_axy_d_d_df35c9a4fe7b5951"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_df35c9a4fe7b5951)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_df35c9a4fe7b5951)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_df35c9a4fe7b5951)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_df35c9a4fe7b5951)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_df35c9a4fe7b5951)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_df35c9a4fe7b5951)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_df35c9a4fe7b5951)]
    #[bench::zero_run(args = (7usize), setup = setup_native_df35c9a4fe7b5951)]
    #[bench::space_run(args = (8usize), setup = setup_native_df35c9a4fe7b5951)]
    #[bench::newline_run(args = (9usize), setup = setup_native_df35c9a4fe7b5951)]
    #[bench::alternating(args = (10usize), setup = setup_native_df35c9a4fe7b5951)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_df35c9a4fe7b5951)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_df35c9a4fe7b5951)]
    fn native_df35c9a4fe7b5951(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_df35c9a4fe7b5951"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_df35c9a4fe7b5951(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DF35C9A4FE7B5951,
        GROUP_NAME,
        "count_rust_2_axy_d_d_df35c9a4fe7b5951"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_df35c9a4fe7b5951)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_df35c9a4fe7b5951)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_df35c9a4fe7b5951)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_df35c9a4fe7b5951)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_df35c9a4fe7b5951)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_df35c9a4fe7b5951)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_df35c9a4fe7b5951)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_df35c9a4fe7b5951)]
    #[bench::space_run(args = (8usize), setup = setup_rust_df35c9a4fe7b5951)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_df35c9a4fe7b5951)]
    #[bench::alternating(args = (10usize), setup = setup_rust_df35c9a4fe7b5951)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_df35c9a4fe7b5951)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_df35c9a4fe7b5951)]
    fn rust_df35c9a4fe7b5951(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_df35c9a4fe7b5951"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df35c9a4fe7b5951(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF35C9A4FE7B5951,
        GROUP_NAME,
        "count_rust_2_axy_d_d_df35c9a4fe7b5951"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df35c9a4fe7b5951)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df35c9a4fe7b5951)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df35c9a4fe7b5951)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df35c9a4fe7b5951)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df35c9a4fe7b5951)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df35c9a4fe7b5951)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df35c9a4fe7b5951)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df35c9a4fe7b5951)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df35c9a4fe7b5951)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df35c9a4fe7b5951)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df35c9a4fe7b5951)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df35c9a4fe7b5951)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df35c9a4fe7b5951)]
    fn reference_df35c9a4fe7b5951(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df35c9a4fe7b5951"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2f9d39757d8111f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2F9D39757D8111F0,
        GROUP_NAME,
        "count_pcre_http_1_01_d_2f9d39757d8111f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2f9d39757d8111f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2f9d39757d8111f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2f9d39757d8111f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2f9d39757d8111f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2f9d39757d8111f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2f9d39757d8111f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2f9d39757d8111f0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2f9d39757d8111f0)]
    #[bench::space_run(args = (8usize), setup = setup_native_2f9d39757d8111f0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2f9d39757d8111f0)]
    #[bench::alternating(args = (10usize), setup = setup_native_2f9d39757d8111f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2f9d39757d8111f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2f9d39757d8111f0)]
    fn native_2f9d39757d8111f0(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2f9d39757d8111f0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2f9d39757d8111f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2F9D39757D8111F0,
        GROUP_NAME,
        "count_rust_http_1_01_d_2f9d39757d8111f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2f9d39757d8111f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2f9d39757d8111f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2f9d39757d8111f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2f9d39757d8111f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2f9d39757d8111f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2f9d39757d8111f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2f9d39757d8111f0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2f9d39757d8111f0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2f9d39757d8111f0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2f9d39757d8111f0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2f9d39757d8111f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2f9d39757d8111f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2f9d39757d8111f0)]
    fn rust_2f9d39757d8111f0(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2f9d39757d8111f0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f9d39757d8111f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F9D39757D8111F0,
        GROUP_NAME,
        "count_rust_http_1_01_d_2f9d39757d8111f0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f9d39757d8111f0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f9d39757d8111f0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f9d39757d8111f0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f9d39757d8111f0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f9d39757d8111f0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f9d39757d8111f0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f9d39757d8111f0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f9d39757d8111f0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f9d39757d8111f0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f9d39757d8111f0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f9d39757d8111f0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f9d39757d8111f0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f9d39757d8111f0)]
    fn reference_2f9d39757d8111f0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f9d39757d8111f0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4d1651a85694bb1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4D1651A85694BB1D,
        GROUP_NAME,
        "count_pcre_a_bcil_z_4d1651a85694bb1d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4d1651a85694bb1d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4d1651a85694bb1d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4d1651a85694bb1d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4d1651a85694bb1d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4d1651a85694bb1d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4d1651a85694bb1d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4d1651a85694bb1d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4d1651a85694bb1d)]
    #[bench::space_run(args = (8usize), setup = setup_native_4d1651a85694bb1d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4d1651a85694bb1d)]
    #[bench::alternating(args = (10usize), setup = setup_native_4d1651a85694bb1d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4d1651a85694bb1d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4d1651a85694bb1d)]
    fn native_4d1651a85694bb1d(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4d1651a85694bb1d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4d1651a85694bb1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4D1651A85694BB1D,
        GROUP_NAME,
        "count_rust_a_bcil_z_4d1651a85694bb1d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4d1651a85694bb1d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4d1651a85694bb1d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4d1651a85694bb1d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4d1651a85694bb1d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4d1651a85694bb1d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4d1651a85694bb1d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4d1651a85694bb1d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4d1651a85694bb1d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4d1651a85694bb1d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4d1651a85694bb1d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4d1651a85694bb1d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4d1651a85694bb1d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4d1651a85694bb1d)]
    fn rust_4d1651a85694bb1d(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4d1651a85694bb1d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4d1651a85694bb1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4D1651A85694BB1D,
        GROUP_NAME,
        "count_rust_a_bcil_z_4d1651a85694bb1d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4d1651a85694bb1d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4d1651a85694bb1d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4d1651a85694bb1d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4d1651a85694bb1d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4d1651a85694bb1d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4d1651a85694bb1d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4d1651a85694bb1d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4d1651a85694bb1d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4d1651a85694bb1d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4d1651a85694bb1d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4d1651a85694bb1d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4d1651a85694bb1d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4d1651a85694bb1d)]
    fn reference_4d1651a85694bb1d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4d1651a85694bb1d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9473c711e328005d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9473C711E328005D, GROUP_NAME, "count_rust_a_s_z_9473c711e328005d")]
    #[bench::empty(args = (0usize), setup = setup_rust_9473c711e328005d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9473c711e328005d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9473c711e328005d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9473c711e328005d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9473c711e328005d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9473c711e328005d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9473c711e328005d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9473c711e328005d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9473c711e328005d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9473c711e328005d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9473c711e328005d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9473c711e328005d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9473c711e328005d)]
    fn rust_9473c711e328005d(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9473c711e328005d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9473c711e328005d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9473C711E328005D,
        GROUP_NAME,
        "count_rust_a_s_z_9473c711e328005d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9473c711e328005d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9473c711e328005d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9473c711e328005d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9473c711e328005d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9473c711e328005d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9473c711e328005d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9473c711e328005d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9473c711e328005d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9473c711e328005d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9473c711e328005d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9473c711e328005d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9473c711e328005d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9473c711e328005d)]
    fn reference_9473c711e328005d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9473c711e328005d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_27e0432ef975c5db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_27E0432EF975C5DB,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_27e0432ef975c5db"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_27e0432ef975c5db)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_27e0432ef975c5db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_27e0432ef975c5db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_27e0432ef975c5db)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_27e0432ef975c5db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_27e0432ef975c5db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_27e0432ef975c5db)]
    #[bench::zero_run(args = (7usize), setup = setup_native_27e0432ef975c5db)]
    #[bench::space_run(args = (8usize), setup = setup_native_27e0432ef975c5db)]
    #[bench::newline_run(args = (9usize), setup = setup_native_27e0432ef975c5db)]
    #[bench::alternating(args = (10usize), setup = setup_native_27e0432ef975c5db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_27e0432ef975c5db)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_27e0432ef975c5db)]
    fn native_27e0432ef975c5db(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_27e0432ef975c5db"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_27e0432ef975c5db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_27E0432EF975C5DB,
        GROUP_NAME,
        "count_rust_a_za_z0_9_27e0432ef975c5db"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_27e0432ef975c5db)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_27e0432ef975c5db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_27e0432ef975c5db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_27e0432ef975c5db)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_27e0432ef975c5db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_27e0432ef975c5db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_27e0432ef975c5db)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_27e0432ef975c5db)]
    #[bench::space_run(args = (8usize), setup = setup_rust_27e0432ef975c5db)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_27e0432ef975c5db)]
    #[bench::alternating(args = (10usize), setup = setup_rust_27e0432ef975c5db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_27e0432ef975c5db)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_27e0432ef975c5db)]
    fn rust_27e0432ef975c5db(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_27e0432ef975c5db"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_27e0432ef975c5db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_27E0432EF975C5DB,
        GROUP_NAME,
        "count_rust_a_za_z0_9_27e0432ef975c5db"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_27e0432ef975c5db)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_27e0432ef975c5db)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_27e0432ef975c5db)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_27e0432ef975c5db)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_27e0432ef975c5db)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_27e0432ef975c5db)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_27e0432ef975c5db)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_27e0432ef975c5db)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_27e0432ef975c5db)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_27e0432ef975c5db)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_27e0432ef975c5db)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_27e0432ef975c5db)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_27e0432ef975c5db)]
    fn reference_27e0432ef975c5db(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_27e0432ef975c5db"
        );
        std::hint::black_box(result)
    }
    fn setup_native_20771a6b9bba72d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_20771A6B9BBA72D8,
        GROUP_NAME,
        "count_pcre_2nd_d_d_d_20771a6b9bba72d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_20771a6b9bba72d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_20771a6b9bba72d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_20771a6b9bba72d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_20771a6b9bba72d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_20771a6b9bba72d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_20771a6b9bba72d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_20771a6b9bba72d8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_20771a6b9bba72d8)]
    #[bench::space_run(args = (8usize), setup = setup_native_20771a6b9bba72d8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_20771a6b9bba72d8)]
    #[bench::alternating(args = (10usize), setup = setup_native_20771a6b9bba72d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_20771a6b9bba72d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_20771a6b9bba72d8)]
    fn native_20771a6b9bba72d8(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_20771a6b9bba72d8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_20771a6b9bba72d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_20771A6B9BBA72D8,
        GROUP_NAME,
        "count_rust_2nd_d_d_d_20771a6b9bba72d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_20771a6b9bba72d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_20771a6b9bba72d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_20771a6b9bba72d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_20771a6b9bba72d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_20771a6b9bba72d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_20771a6b9bba72d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_20771a6b9bba72d8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_20771a6b9bba72d8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_20771a6b9bba72d8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_20771a6b9bba72d8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_20771a6b9bba72d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_20771a6b9bba72d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_20771a6b9bba72d8)]
    fn rust_20771a6b9bba72d8(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_20771a6b9bba72d8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_20771a6b9bba72d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_20771A6B9BBA72D8,
        GROUP_NAME,
        "count_rust_2nd_d_d_d_20771a6b9bba72d8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_20771a6b9bba72d8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_20771a6b9bba72d8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_20771a6b9bba72d8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_20771a6b9bba72d8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_20771a6b9bba72d8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_20771a6b9bba72d8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_20771a6b9bba72d8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_20771a6b9bba72d8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_20771a6b9bba72d8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_20771a6b9bba72d8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_20771a6b9bba72d8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_20771a6b9bba72d8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_20771a6b9bba72d8)]
    fn reference_20771a6b9bba72d8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_20771a6b9bba72d8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_44b74b010ce49059(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_44B74B010CE49059,
        GROUP_NAME,
        "count_pcre_3rd_d_d_d_44b74b010ce49059"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_44b74b010ce49059)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_44b74b010ce49059)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_44b74b010ce49059)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_44b74b010ce49059)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_44b74b010ce49059)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_44b74b010ce49059)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_44b74b010ce49059)]
    #[bench::zero_run(args = (7usize), setup = setup_native_44b74b010ce49059)]
    #[bench::space_run(args = (8usize), setup = setup_native_44b74b010ce49059)]
    #[bench::newline_run(args = (9usize), setup = setup_native_44b74b010ce49059)]
    #[bench::alternating(args = (10usize), setup = setup_native_44b74b010ce49059)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_44b74b010ce49059)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_44b74b010ce49059)]
    fn native_44b74b010ce49059(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_44b74b010ce49059"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_44b74b010ce49059(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_44B74B010CE49059,
        GROUP_NAME,
        "count_rust_3rd_d_d_d_44b74b010ce49059"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_44b74b010ce49059)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_44b74b010ce49059)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_44b74b010ce49059)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_44b74b010ce49059)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_44b74b010ce49059)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_44b74b010ce49059)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_44b74b010ce49059)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_44b74b010ce49059)]
    #[bench::space_run(args = (8usize), setup = setup_rust_44b74b010ce49059)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_44b74b010ce49059)]
    #[bench::alternating(args = (10usize), setup = setup_rust_44b74b010ce49059)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_44b74b010ce49059)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_44b74b010ce49059)]
    fn rust_44b74b010ce49059(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_44b74b010ce49059"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_44b74b010ce49059(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_44B74B010CE49059,
        GROUP_NAME,
        "count_rust_3rd_d_d_d_44b74b010ce49059"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_44b74b010ce49059)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_44b74b010ce49059)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_44b74b010ce49059)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_44b74b010ce49059)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_44b74b010ce49059)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_44b74b010ce49059)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_44b74b010ce49059)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_44b74b010ce49059)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_44b74b010ce49059)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_44b74b010ce49059)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_44b74b010ce49059)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_44b74b010ce49059)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_44b74b010ce49059)]
    fn reference_44b74b010ce49059(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_44b74b010ce49059"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8a6b5603ddd6c6ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8A6B5603DDD6C6EE,
        GROUP_NAME,
        "count_pcre_cod_d_d_d_8a6b5603ddd6c6ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8a6b5603ddd6c6ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8a6b5603ddd6c6ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8a6b5603ddd6c6ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8a6b5603ddd6c6ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8a6b5603ddd6c6ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8a6b5603ddd6c6ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8a6b5603ddd6c6ee)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8a6b5603ddd6c6ee)]
    #[bench::space_run(args = (8usize), setup = setup_native_8a6b5603ddd6c6ee)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8a6b5603ddd6c6ee)]
    #[bench::alternating(args = (10usize), setup = setup_native_8a6b5603ddd6c6ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8a6b5603ddd6c6ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8a6b5603ddd6c6ee)]
    fn native_8a6b5603ddd6c6ee(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8a6b5603ddd6c6ee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8a6b5603ddd6c6ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8A6B5603DDD6C6EE,
        GROUP_NAME,
        "count_rust_cod_d_d_d_8a6b5603ddd6c6ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8a6b5603ddd6c6ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8a6b5603ddd6c6ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8a6b5603ddd6c6ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8a6b5603ddd6c6ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8a6b5603ddd6c6ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8a6b5603ddd6c6ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8a6b5603ddd6c6ee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8a6b5603ddd6c6ee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8a6b5603ddd6c6ee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8a6b5603ddd6c6ee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8a6b5603ddd6c6ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8a6b5603ddd6c6ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8a6b5603ddd6c6ee)]
    fn rust_8a6b5603ddd6c6ee(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8a6b5603ddd6c6ee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8a6b5603ddd6c6ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8A6B5603DDD6C6EE,
        GROUP_NAME,
        "count_rust_cod_d_d_d_8a6b5603ddd6c6ee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8a6b5603ddd6c6ee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8a6b5603ddd6c6ee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8a6b5603ddd6c6ee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8a6b5603ddd6c6ee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8a6b5603ddd6c6ee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8a6b5603ddd6c6ee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8a6b5603ddd6c6ee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8a6b5603ddd6c6ee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8a6b5603ddd6c6ee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8a6b5603ddd6c6ee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8a6b5603ddd6c6ee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8a6b5603ddd6c6ee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8a6b5603ddd6c6ee)]
    fn reference_8a6b5603ddd6c6ee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8a6b5603ddd6c6ee"
        );
        std::hint::black_box(result)
    }
    fn setup_native_abe1b0432b1d3b04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ABE1B0432B1D3B04,
        GROUP_NAME,
        "count_pcre_1st_d_d_d_abe1b0432b1d3b04"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_abe1b0432b1d3b04)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_abe1b0432b1d3b04)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_abe1b0432b1d3b04)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_abe1b0432b1d3b04)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_abe1b0432b1d3b04)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_abe1b0432b1d3b04)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_abe1b0432b1d3b04)]
    #[bench::zero_run(args = (7usize), setup = setup_native_abe1b0432b1d3b04)]
    #[bench::space_run(args = (8usize), setup = setup_native_abe1b0432b1d3b04)]
    #[bench::newline_run(args = (9usize), setup = setup_native_abe1b0432b1d3b04)]
    #[bench::alternating(args = (10usize), setup = setup_native_abe1b0432b1d3b04)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_abe1b0432b1d3b04)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_abe1b0432b1d3b04)]
    fn native_abe1b0432b1d3b04(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_abe1b0432b1d3b04"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_abe1b0432b1d3b04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ABE1B0432B1D3B04,
        GROUP_NAME,
        "count_rust_1st_d_d_d_abe1b0432b1d3b04"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_abe1b0432b1d3b04)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_abe1b0432b1d3b04)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_abe1b0432b1d3b04)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_abe1b0432b1d3b04)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_abe1b0432b1d3b04)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_abe1b0432b1d3b04)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_abe1b0432b1d3b04)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_abe1b0432b1d3b04)]
    #[bench::space_run(args = (8usize), setup = setup_rust_abe1b0432b1d3b04)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_abe1b0432b1d3b04)]
    #[bench::alternating(args = (10usize), setup = setup_rust_abe1b0432b1d3b04)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_abe1b0432b1d3b04)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_abe1b0432b1d3b04)]
    fn rust_abe1b0432b1d3b04(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_abe1b0432b1d3b04"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_abe1b0432b1d3b04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ABE1B0432B1D3B04,
        GROUP_NAME,
        "count_rust_1st_d_d_d_abe1b0432b1d3b04"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_abe1b0432b1d3b04)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_abe1b0432b1d3b04)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_abe1b0432b1d3b04)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_abe1b0432b1d3b04)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_abe1b0432b1d3b04)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_abe1b0432b1d3b04)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_abe1b0432b1d3b04)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_abe1b0432b1d3b04)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_abe1b0432b1d3b04)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_abe1b0432b1d3b04)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_abe1b0432b1d3b04)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_abe1b0432b1d3b04)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_abe1b0432b1d3b04)]
    fn reference_abe1b0432b1d3b04(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_abe1b0432b1d3b04"
        );
        std::hint::black_box(result)
    }
    fn setup_native_34ea1f8911ffc389(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_34EA1F8911FFC389,
        GROUP_NAME,
        "count_pcre_gen_d_34ea1f8911ffc389"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_34ea1f8911ffc389)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_34ea1f8911ffc389)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_34ea1f8911ffc389)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_34ea1f8911ffc389)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_34ea1f8911ffc389)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_34ea1f8911ffc389)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_34ea1f8911ffc389)]
    #[bench::zero_run(args = (7usize), setup = setup_native_34ea1f8911ffc389)]
    #[bench::space_run(args = (8usize), setup = setup_native_34ea1f8911ffc389)]
    #[bench::newline_run(args = (9usize), setup = setup_native_34ea1f8911ffc389)]
    #[bench::alternating(args = (10usize), setup = setup_native_34ea1f8911ffc389)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_34ea1f8911ffc389)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_34ea1f8911ffc389)]
    fn native_34ea1f8911ffc389(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_34ea1f8911ffc389"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_34ea1f8911ffc389(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_34EA1F8911FFC389, GROUP_NAME, "count_rust_gen_d_34ea1f8911ffc389")]
    #[bench::empty(args = (0usize), setup = setup_rust_34ea1f8911ffc389)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_34ea1f8911ffc389)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_34ea1f8911ffc389)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_34ea1f8911ffc389)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_34ea1f8911ffc389)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_34ea1f8911ffc389)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_34ea1f8911ffc389)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_34ea1f8911ffc389)]
    #[bench::space_run(args = (8usize), setup = setup_rust_34ea1f8911ffc389)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_34ea1f8911ffc389)]
    #[bench::alternating(args = (10usize), setup = setup_rust_34ea1f8911ffc389)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_34ea1f8911ffc389)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_34ea1f8911ffc389)]
    fn rust_34ea1f8911ffc389(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_34ea1f8911ffc389"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_34ea1f8911ffc389(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_34EA1F8911FFC389,
        GROUP_NAME,
        "count_rust_gen_d_34ea1f8911ffc389"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_34ea1f8911ffc389)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_34ea1f8911ffc389)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_34ea1f8911ffc389)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_34ea1f8911ffc389)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_34ea1f8911ffc389)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_34ea1f8911ffc389)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_34ea1f8911ffc389)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_34ea1f8911ffc389)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_34ea1f8911ffc389)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_34ea1f8911ffc389)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_34ea1f8911ffc389)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_34ea1f8911ffc389)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_34ea1f8911ffc389)]
    fn reference_34ea1f8911ffc389(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_34ea1f8911ffc389"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b6e7be034aec07ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B6E7BE034AEC07EC,
        GROUP_NAME,
        "count_rust_set_statement_sfor_s_b6e7be034aec07ec"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b6e7be034aec07ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b6e7be034aec07ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b6e7be034aec07ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b6e7be034aec07ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b6e7be034aec07ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b6e7be034aec07ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b6e7be034aec07ec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b6e7be034aec07ec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b6e7be034aec07ec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b6e7be034aec07ec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b6e7be034aec07ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b6e7be034aec07ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b6e7be034aec07ec)]
    fn rust_b6e7be034aec07ec(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b6e7be034aec07ec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b6e7be034aec07ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B6E7BE034AEC07EC,
        GROUP_NAME,
        "count_rust_set_statement_sfor_s_b6e7be034aec07ec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b6e7be034aec07ec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b6e7be034aec07ec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b6e7be034aec07ec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b6e7be034aec07ec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b6e7be034aec07ec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b6e7be034aec07ec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b6e7be034aec07ec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b6e7be034aec07ec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b6e7be034aec07ec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b6e7be034aec07ec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b6e7be034aec07ec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b6e7be034aec07ec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b6e7be034aec07ec)]
    fn reference_b6e7be034aec07ec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b6e7be034aec07ec"
        );
        std::hint::black_box(result)
    }
    fn setup_native_94a6a440eef242cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_94A6A440EEF242CF,
        GROUP_NAME,
        "count_pcre_0x_d_a_f_94a6a440eef242cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_94a6a440eef242cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_94a6a440eef242cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_94a6a440eef242cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_94a6a440eef242cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_94a6a440eef242cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_94a6a440eef242cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_94a6a440eef242cf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_94a6a440eef242cf)]
    #[bench::space_run(args = (8usize), setup = setup_native_94a6a440eef242cf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_94a6a440eef242cf)]
    #[bench::alternating(args = (10usize), setup = setup_native_94a6a440eef242cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_94a6a440eef242cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_94a6a440eef242cf)]
    fn native_94a6a440eef242cf(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_94a6a440eef242cf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_94a6a440eef242cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_94A6A440EEF242CF,
        GROUP_NAME,
        "count_rust_0x_d_a_f_94a6a440eef242cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_94a6a440eef242cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_94a6a440eef242cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_94a6a440eef242cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_94a6a440eef242cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_94a6a440eef242cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_94a6a440eef242cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_94a6a440eef242cf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_94a6a440eef242cf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_94a6a440eef242cf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_94a6a440eef242cf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_94a6a440eef242cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_94a6a440eef242cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_94a6a440eef242cf)]
    fn rust_94a6a440eef242cf(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_94a6a440eef242cf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_94a6a440eef242cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_94A6A440EEF242CF,
        GROUP_NAME,
        "count_rust_0x_d_a_f_94a6a440eef242cf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_94a6a440eef242cf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_94a6a440eef242cf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_94a6a440eef242cf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_94a6a440eef242cf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_94a6a440eef242cf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_94a6a440eef242cf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_94a6a440eef242cf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_94a6a440eef242cf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_94a6a440eef242cf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_94a6a440eef242cf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_94a6a440eef242cf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_94a6a440eef242cf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_94a6a440eef242cf)]
    fn reference_94a6a440eef242cf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_94a6a440eef242cf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_91341edda5ea078a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_91341EDDA5EA078A,
        GROUP_NAME,
        "count_rust_a_x09_x20_x0d_91341edda5ea078a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_91341edda5ea078a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_91341edda5ea078a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_91341edda5ea078a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_91341edda5ea078a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_91341edda5ea078a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_91341edda5ea078a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_91341edda5ea078a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_91341edda5ea078a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_91341edda5ea078a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_91341edda5ea078a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_91341edda5ea078a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_91341edda5ea078a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_91341edda5ea078a)]
    fn rust_91341edda5ea078a(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_91341edda5ea078a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_91341edda5ea078a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_91341EDDA5EA078A,
        GROUP_NAME,
        "count_rust_a_x09_x20_x0d_91341edda5ea078a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_91341edda5ea078a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_91341edda5ea078a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_91341edda5ea078a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_91341edda5ea078a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_91341edda5ea078a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_91341edda5ea078a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_91341edda5ea078a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_91341edda5ea078a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_91341edda5ea078a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_91341edda5ea078a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_91341edda5ea078a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_91341edda5ea078a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_91341edda5ea078a)]
    fn reference_91341edda5ea078a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_91341edda5ea078a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2146e0fd374e5bd6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2146E0FD374E5BD6,
        GROUP_NAME,
        "count_rust_tag_a_z0_9_2146e0fd374e5bd6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2146e0fd374e5bd6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2146e0fd374e5bd6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2146e0fd374e5bd6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2146e0fd374e5bd6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2146e0fd374e5bd6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2146e0fd374e5bd6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2146e0fd374e5bd6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2146e0fd374e5bd6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2146e0fd374e5bd6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2146e0fd374e5bd6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2146e0fd374e5bd6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2146e0fd374e5bd6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2146e0fd374e5bd6)]
    fn rust_2146e0fd374e5bd6(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2146e0fd374e5bd6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2146e0fd374e5bd6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2146E0FD374E5BD6,
        GROUP_NAME,
        "count_rust_tag_a_z0_9_2146e0fd374e5bd6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2146e0fd374e5bd6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2146e0fd374e5bd6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2146e0fd374e5bd6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2146e0fd374e5bd6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2146e0fd374e5bd6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2146e0fd374e5bd6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2146e0fd374e5bd6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2146e0fd374e5bd6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2146e0fd374e5bd6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2146e0fd374e5bd6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2146e0fd374e5bd6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2146e0fd374e5bd6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2146e0fd374e5bd6)]
    fn reference_2146e0fd374e5bd6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2146e0fd374e5bd6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0974abe3539bed2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0974ABE3539BED2E,
        GROUP_NAME,
        "count_rust_msgstr_s_0974abe3539bed2e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0974abe3539bed2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0974abe3539bed2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0974abe3539bed2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0974abe3539bed2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0974abe3539bed2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0974abe3539bed2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0974abe3539bed2e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0974abe3539bed2e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0974abe3539bed2e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0974abe3539bed2e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0974abe3539bed2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0974abe3539bed2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0974abe3539bed2e)]
    fn rust_0974abe3539bed2e(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0974abe3539bed2e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0974abe3539bed2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0974ABE3539BED2E,
        GROUP_NAME,
        "count_rust_msgstr_s_0974abe3539bed2e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0974abe3539bed2e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0974abe3539bed2e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0974abe3539bed2e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0974abe3539bed2e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0974abe3539bed2e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0974abe3539bed2e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0974abe3539bed2e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0974abe3539bed2e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0974abe3539bed2e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0974abe3539bed2e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0974abe3539bed2e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0974abe3539bed2e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0974abe3539bed2e)]
    fn reference_0974abe3539bed2e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0974abe3539bed2e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4bf086c4b8d25444(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4BF086C4B8D25444,
        GROUP_NAME,
        "count_rust_msgid_s_4bf086c4b8d25444"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4bf086c4b8d25444)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4bf086c4b8d25444)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4bf086c4b8d25444)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4bf086c4b8d25444)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4bf086c4b8d25444)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4bf086c4b8d25444)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4bf086c4b8d25444)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4bf086c4b8d25444)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4bf086c4b8d25444)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4bf086c4b8d25444)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4bf086c4b8d25444)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4bf086c4b8d25444)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4bf086c4b8d25444)]
    fn rust_4bf086c4b8d25444(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4bf086c4b8d25444"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4bf086c4b8d25444(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4BF086C4B8D25444,
        GROUP_NAME,
        "count_rust_msgid_s_4bf086c4b8d25444"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4bf086c4b8d25444)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4bf086c4b8d25444)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4bf086c4b8d25444)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4bf086c4b8d25444)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4bf086c4b8d25444)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4bf086c4b8d25444)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4bf086c4b8d25444)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4bf086c4b8d25444)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4bf086c4b8d25444)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4bf086c4b8d25444)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4bf086c4b8d25444)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4bf086c4b8d25444)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4bf086c4b8d25444)]
    fn reference_4bf086c4b8d25444(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4bf086c4b8d25444"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_59442205bb7a3ae7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_59442205BB7A3AE7,
        GROUP_NAME,
        "count_rust_msgid_plural_s_59442205bb7a3ae7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_59442205bb7a3ae7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_59442205bb7a3ae7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_59442205bb7a3ae7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_59442205bb7a3ae7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_59442205bb7a3ae7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_59442205bb7a3ae7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_59442205bb7a3ae7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_59442205bb7a3ae7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_59442205bb7a3ae7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_59442205bb7a3ae7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_59442205bb7a3ae7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_59442205bb7a3ae7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_59442205bb7a3ae7)]
    fn rust_59442205bb7a3ae7(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_59442205bb7a3ae7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_59442205bb7a3ae7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_59442205BB7A3AE7,
        GROUP_NAME,
        "count_rust_msgid_plural_s_59442205bb7a3ae7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_59442205bb7a3ae7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_59442205bb7a3ae7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_59442205bb7a3ae7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_59442205bb7a3ae7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_59442205bb7a3ae7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_59442205bb7a3ae7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_59442205bb7a3ae7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_59442205bb7a3ae7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_59442205bb7a3ae7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_59442205bb7a3ae7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_59442205bb7a3ae7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_59442205bb7a3ae7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_59442205bb7a3ae7)]
    fn reference_59442205bb7a3ae7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_59442205bb7a3ae7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f1581b633432828a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F1581B633432828A,
        GROUP_NAME,
        "count_rust_msgctxt_s_f1581b633432828a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f1581b633432828a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f1581b633432828a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f1581b633432828a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f1581b633432828a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f1581b633432828a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f1581b633432828a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f1581b633432828a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f1581b633432828a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f1581b633432828a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f1581b633432828a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f1581b633432828a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f1581b633432828a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f1581b633432828a)]
    fn rust_f1581b633432828a(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f1581b633432828a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f1581b633432828a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F1581B633432828A,
        GROUP_NAME,
        "count_rust_msgctxt_s_f1581b633432828a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f1581b633432828a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f1581b633432828a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f1581b633432828a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f1581b633432828a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f1581b633432828a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f1581b633432828a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f1581b633432828a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f1581b633432828a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f1581b633432828a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f1581b633432828a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f1581b633432828a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f1581b633432828a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f1581b633432828a)]
    fn reference_f1581b633432828a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f1581b633432828a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_37ef1c1ec3562a85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_37EF1C1EC3562A85,
        GROUP_NAME,
        "count_pcre_kw_s_a_z_37ef1c1ec3562a85"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_37ef1c1ec3562a85)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_37ef1c1ec3562a85)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_37ef1c1ec3562a85)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_37ef1c1ec3562a85)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_37ef1c1ec3562a85)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_37ef1c1ec3562a85)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_37ef1c1ec3562a85)]
    #[bench::zero_run(args = (7usize), setup = setup_native_37ef1c1ec3562a85)]
    #[bench::space_run(args = (8usize), setup = setup_native_37ef1c1ec3562a85)]
    #[bench::newline_run(args = (9usize), setup = setup_native_37ef1c1ec3562a85)]
    #[bench::alternating(args = (10usize), setup = setup_native_37ef1c1ec3562a85)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_37ef1c1ec3562a85)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_37ef1c1ec3562a85)]
    fn native_37ef1c1ec3562a85(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_37ef1c1ec3562a85"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_37ef1c1ec3562a85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_37EF1C1EC3562A85,
        GROUP_NAME,
        "count_rust_kw_s_a_z_37ef1c1ec3562a85"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_37ef1c1ec3562a85)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_37ef1c1ec3562a85)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_37ef1c1ec3562a85)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_37ef1c1ec3562a85)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_37ef1c1ec3562a85)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_37ef1c1ec3562a85)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_37ef1c1ec3562a85)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_37ef1c1ec3562a85)]
    #[bench::space_run(args = (8usize), setup = setup_rust_37ef1c1ec3562a85)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_37ef1c1ec3562a85)]
    #[bench::alternating(args = (10usize), setup = setup_rust_37ef1c1ec3562a85)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_37ef1c1ec3562a85)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_37ef1c1ec3562a85)]
    fn rust_37ef1c1ec3562a85(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_37ef1c1ec3562a85"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_37ef1c1ec3562a85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_37EF1C1EC3562A85,
        GROUP_NAME,
        "count_rust_kw_s_a_z_37ef1c1ec3562a85"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_37ef1c1ec3562a85)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_37ef1c1ec3562a85)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_37ef1c1ec3562a85)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_37ef1c1ec3562a85)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_37ef1c1ec3562a85)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_37ef1c1ec3562a85)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_37ef1c1ec3562a85)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_37ef1c1ec3562a85)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_37ef1c1ec3562a85)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_37ef1c1ec3562a85)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_37ef1c1ec3562a85)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_37ef1c1ec3562a85)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_37ef1c1ec3562a85)]
    fn reference_37ef1c1ec3562a85(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_37ef1c1ec3562a85"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7ec87e1264248df5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7EC87E1264248DF5,
        GROUP_NAME,
        "count_pcre_ac_s_a_z0_7ec87e1264248df5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7ec87e1264248df5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7ec87e1264248df5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7ec87e1264248df5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7ec87e1264248df5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7ec87e1264248df5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7ec87e1264248df5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7ec87e1264248df5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7ec87e1264248df5)]
    #[bench::space_run(args = (8usize), setup = setup_native_7ec87e1264248df5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7ec87e1264248df5)]
    #[bench::alternating(args = (10usize), setup = setup_native_7ec87e1264248df5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7ec87e1264248df5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7ec87e1264248df5)]
    fn native_7ec87e1264248df5(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7ec87e1264248df5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7ec87e1264248df5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7EC87E1264248DF5,
        GROUP_NAME,
        "count_rust_ac_s_a_z0_7ec87e1264248df5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7ec87e1264248df5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7ec87e1264248df5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7ec87e1264248df5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7ec87e1264248df5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7ec87e1264248df5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7ec87e1264248df5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7ec87e1264248df5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7ec87e1264248df5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7ec87e1264248df5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7ec87e1264248df5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7ec87e1264248df5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7ec87e1264248df5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7ec87e1264248df5)]
    fn rust_7ec87e1264248df5(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7ec87e1264248df5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7ec87e1264248df5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7EC87E1264248DF5,
        GROUP_NAME,
        "count_rust_ac_s_a_z0_7ec87e1264248df5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7ec87e1264248df5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7ec87e1264248df5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7ec87e1264248df5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7ec87e1264248df5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7ec87e1264248df5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7ec87e1264248df5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7ec87e1264248df5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7ec87e1264248df5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7ec87e1264248df5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7ec87e1264248df5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7ec87e1264248df5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7ec87e1264248df5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7ec87e1264248df5)]
    fn reference_7ec87e1264248df5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7ec87e1264248df5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_34880749200857d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_34880749200857D1,
        GROUP_NAME,
        "count_pcre_fgenesh_s_d_34880749200857d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_34880749200857d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_34880749200857d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_34880749200857d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_34880749200857d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_34880749200857d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_34880749200857d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_34880749200857d1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_34880749200857d1)]
    #[bench::space_run(args = (8usize), setup = setup_native_34880749200857d1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_34880749200857d1)]
    #[bench::alternating(args = (10usize), setup = setup_native_34880749200857d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_34880749200857d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_34880749200857d1)]
    fn native_34880749200857d1(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_34880749200857d1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_34880749200857d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_34880749200857D1,
        GROUP_NAME,
        "count_rust_fgenesh_s_d_34880749200857d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_34880749200857d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_34880749200857d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_34880749200857d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_34880749200857d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_34880749200857d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_34880749200857d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_34880749200857d1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_34880749200857d1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_34880749200857d1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_34880749200857d1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_34880749200857d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_34880749200857d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_34880749200857d1)]
    fn rust_34880749200857d1(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_34880749200857d1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_34880749200857d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_34880749200857D1,
        GROUP_NAME,
        "count_rust_fgenesh_s_d_34880749200857d1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_34880749200857d1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_34880749200857d1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_34880749200857d1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_34880749200857d1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_34880749200857d1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_34880749200857d1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_34880749200857d1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_34880749200857d1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_34880749200857d1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_34880749200857d1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_34880749200857d1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_34880749200857d1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_34880749200857d1)]
    fn reference_34880749200857d1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_34880749200857d1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_480d95f71f2d6dc9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_480D95F71F2D6DC9,
        GROUP_NAME,
        "count_pcre_cutoff_s_s_480d95f71f2d6dc9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_480d95f71f2d6dc9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_480d95f71f2d6dc9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_480d95f71f2d6dc9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_480d95f71f2d6dc9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_480d95f71f2d6dc9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_480d95f71f2d6dc9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_480d95f71f2d6dc9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_480d95f71f2d6dc9)]
    #[bench::space_run(args = (8usize), setup = setup_native_480d95f71f2d6dc9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_480d95f71f2d6dc9)]
    #[bench::alternating(args = (10usize), setup = setup_native_480d95f71f2d6dc9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_480d95f71f2d6dc9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_480d95f71f2d6dc9)]
    fn native_480d95f71f2d6dc9(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_480d95f71f2d6dc9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_480d95f71f2d6dc9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_480D95F71F2D6DC9,
        GROUP_NAME,
        "count_rust_cutoff_s_s_480d95f71f2d6dc9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_480d95f71f2d6dc9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_480d95f71f2d6dc9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_480d95f71f2d6dc9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_480d95f71f2d6dc9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_480d95f71f2d6dc9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_480d95f71f2d6dc9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_480d95f71f2d6dc9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_480d95f71f2d6dc9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_480d95f71f2d6dc9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_480d95f71f2d6dc9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_480d95f71f2d6dc9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_480d95f71f2d6dc9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_480d95f71f2d6dc9)]
    fn rust_480d95f71f2d6dc9(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_480d95f71f2d6dc9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_480d95f71f2d6dc9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_480D95F71F2D6DC9,
        GROUP_NAME,
        "count_rust_cutoff_s_s_480d95f71f2d6dc9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_480d95f71f2d6dc9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_480d95f71f2d6dc9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_480d95f71f2d6dc9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_480d95f71f2d6dc9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_480d95f71f2d6dc9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_480d95f71f2d6dc9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_480d95f71f2d6dc9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_480d95f71f2d6dc9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_480d95f71f2d6dc9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_480d95f71f2d6dc9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_480d95f71f2d6dc9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_480d95f71f2d6dc9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_480d95f71f2d6dc9)]
    fn reference_480d95f71f2d6dc9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_480d95f71f2d6dc9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_97b7d67db0a34196(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_97B7D67DB0A34196,
        GROUP_NAME,
        "count_pcre_locus_s_s_97b7d67db0a34196"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_97b7d67db0a34196)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_97b7d67db0a34196)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_97b7d67db0a34196)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_97b7d67db0a34196)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_97b7d67db0a34196)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_97b7d67db0a34196)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_97b7d67db0a34196)]
    #[bench::zero_run(args = (7usize), setup = setup_native_97b7d67db0a34196)]
    #[bench::space_run(args = (8usize), setup = setup_native_97b7d67db0a34196)]
    #[bench::newline_run(args = (9usize), setup = setup_native_97b7d67db0a34196)]
    #[bench::alternating(args = (10usize), setup = setup_native_97b7d67db0a34196)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_97b7d67db0a34196)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_97b7d67db0a34196)]
    fn native_97b7d67db0a34196(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_97b7d67db0a34196"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_97b7d67db0a34196(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_97B7D67DB0A34196,
        GROUP_NAME,
        "count_rust_locus_s_s_97b7d67db0a34196"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_97b7d67db0a34196)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_97b7d67db0a34196)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_97b7d67db0a34196)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_97b7d67db0a34196)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_97b7d67db0a34196)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_97b7d67db0a34196)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_97b7d67db0a34196)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_97b7d67db0a34196)]
    #[bench::space_run(args = (8usize), setup = setup_rust_97b7d67db0a34196)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_97b7d67db0a34196)]
    #[bench::alternating(args = (10usize), setup = setup_rust_97b7d67db0a34196)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_97b7d67db0a34196)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_97b7d67db0a34196)]
    fn rust_97b7d67db0a34196(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_97b7d67db0a34196"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_97b7d67db0a34196(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_97B7D67DB0A34196,
        GROUP_NAME,
        "count_rust_locus_s_s_97b7d67db0a34196"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_97b7d67db0a34196)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_97b7d67db0a34196)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_97b7d67db0a34196)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_97b7d67db0a34196)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_97b7d67db0a34196)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_97b7d67db0a34196)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_97b7d67db0a34196)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_97b7d67db0a34196)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_97b7d67db0a34196)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_97b7d67db0a34196)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_97b7d67db0a34196)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_97b7d67db0a34196)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_97b7d67db0a34196)]
    fn reference_97b7d67db0a34196(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_97b7d67db0a34196"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c0673f73e2873fc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C0673F73E2873FC5,
        GROUP_NAME,
        "count_pcre_begin_sequence_s_s_c0673f73e2873fc5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c0673f73e2873fc5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c0673f73e2873fc5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c0673f73e2873fc5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c0673f73e2873fc5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c0673f73e2873fc5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c0673f73e2873fc5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c0673f73e2873fc5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c0673f73e2873fc5)]
    #[bench::space_run(args = (8usize), setup = setup_native_c0673f73e2873fc5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c0673f73e2873fc5)]
    #[bench::alternating(args = (10usize), setup = setup_native_c0673f73e2873fc5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c0673f73e2873fc5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c0673f73e2873fc5)]
    fn native_c0673f73e2873fc5(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c0673f73e2873fc5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c0673f73e2873fc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C0673F73E2873FC5,
        GROUP_NAME,
        "count_rust_begin_sequence_s_s_c0673f73e2873fc5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c0673f73e2873fc5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c0673f73e2873fc5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c0673f73e2873fc5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c0673f73e2873fc5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c0673f73e2873fc5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c0673f73e2873fc5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c0673f73e2873fc5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c0673f73e2873fc5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c0673f73e2873fc5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c0673f73e2873fc5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c0673f73e2873fc5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c0673f73e2873fc5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c0673f73e2873fc5)]
    fn rust_c0673f73e2873fc5(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c0673f73e2873fc5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c0673f73e2873fc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C0673F73E2873FC5,
        GROUP_NAME,
        "count_rust_begin_sequence_s_s_c0673f73e2873fc5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c0673f73e2873fc5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c0673f73e2873fc5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c0673f73e2873fc5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c0673f73e2873fc5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c0673f73e2873fc5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c0673f73e2873fc5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c0673f73e2873fc5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c0673f73e2873fc5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c0673f73e2873fc5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c0673f73e2873fc5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c0673f73e2873fc5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c0673f73e2873fc5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c0673f73e2873fc5)]
    fn reference_c0673f73e2873fc5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c0673f73e2873fc5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_686dd587bcfadb60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_686DD587BCFADB60,
        GROUP_NAME,
        "count_pcre_lang_s_s_s_686dd587bcfadb60"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_686dd587bcfadb60)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_686dd587bcfadb60)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_686dd587bcfadb60)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_686dd587bcfadb60)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_686dd587bcfadb60)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_686dd587bcfadb60)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_686dd587bcfadb60)]
    #[bench::zero_run(args = (7usize), setup = setup_native_686dd587bcfadb60)]
    #[bench::space_run(args = (8usize), setup = setup_native_686dd587bcfadb60)]
    #[bench::newline_run(args = (9usize), setup = setup_native_686dd587bcfadb60)]
    #[bench::alternating(args = (10usize), setup = setup_native_686dd587bcfadb60)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_686dd587bcfadb60)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_686dd587bcfadb60)]
    fn native_686dd587bcfadb60(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_686dd587bcfadb60"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_686dd587bcfadb60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_686DD587BCFADB60,
        GROUP_NAME,
        "count_rust_lang_s_s_s_686dd587bcfadb60"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_686dd587bcfadb60)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_686dd587bcfadb60)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_686dd587bcfadb60)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_686dd587bcfadb60)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_686dd587bcfadb60)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_686dd587bcfadb60)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_686dd587bcfadb60)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_686dd587bcfadb60)]
    #[bench::space_run(args = (8usize), setup = setup_rust_686dd587bcfadb60)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_686dd587bcfadb60)]
    #[bench::alternating(args = (10usize), setup = setup_rust_686dd587bcfadb60)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_686dd587bcfadb60)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_686dd587bcfadb60)]
    fn rust_686dd587bcfadb60(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_686dd587bcfadb60"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_686dd587bcfadb60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_686DD587BCFADB60,
        GROUP_NAME,
        "count_rust_lang_s_s_s_686dd587bcfadb60"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_686dd587bcfadb60)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_686dd587bcfadb60)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_686dd587bcfadb60)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_686dd587bcfadb60)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_686dd587bcfadb60)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_686dd587bcfadb60)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_686dd587bcfadb60)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_686dd587bcfadb60)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_686dd587bcfadb60)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_686dd587bcfadb60)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_686dd587bcfadb60)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_686dd587bcfadb60)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_686dd587bcfadb60)]
    fn reference_686dd587bcfadb60(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_686dd587bcfadb60"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7e8fc36fd22f600c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7E8FC36FD22F600C,
        GROUP_NAME,
        "count_pcre_aalias_s_s_s_7e8fc36fd22f600c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7e8fc36fd22f600c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7e8fc36fd22f600c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7e8fc36fd22f600c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7e8fc36fd22f600c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7e8fc36fd22f600c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7e8fc36fd22f600c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7e8fc36fd22f600c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7e8fc36fd22f600c)]
    #[bench::space_run(args = (8usize), setup = setup_native_7e8fc36fd22f600c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7e8fc36fd22f600c)]
    #[bench::alternating(args = (10usize), setup = setup_native_7e8fc36fd22f600c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7e8fc36fd22f600c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7e8fc36fd22f600c)]
    fn native_7e8fc36fd22f600c(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7e8fc36fd22f600c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7e8fc36fd22f600c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7E8FC36FD22F600C,
        GROUP_NAME,
        "count_rust_aalias_s_s_s_7e8fc36fd22f600c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7e8fc36fd22f600c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7e8fc36fd22f600c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7e8fc36fd22f600c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7e8fc36fd22f600c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7e8fc36fd22f600c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7e8fc36fd22f600c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7e8fc36fd22f600c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7e8fc36fd22f600c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7e8fc36fd22f600c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7e8fc36fd22f600c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7e8fc36fd22f600c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7e8fc36fd22f600c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7e8fc36fd22f600c)]
    fn rust_7e8fc36fd22f600c(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7e8fc36fd22f600c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7e8fc36fd22f600c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7E8FC36FD22F600C,
        GROUP_NAME,
        "count_rust_aalias_s_s_s_7e8fc36fd22f600c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7e8fc36fd22f600c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7e8fc36fd22f600c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7e8fc36fd22f600c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7e8fc36fd22f600c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7e8fc36fd22f600c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7e8fc36fd22f600c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7e8fc36fd22f600c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7e8fc36fd22f600c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7e8fc36fd22f600c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7e8fc36fd22f600c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7e8fc36fd22f600c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7e8fc36fd22f600c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7e8fc36fd22f600c)]
    fn reference_7e8fc36fd22f600c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7e8fc36fd22f600c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6071b56545c8084b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6071B56545C8084B,
        GROUP_NAME,
        "count_pcre_gs_s_s_s_6071b56545c8084b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6071b56545c8084b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6071b56545c8084b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6071b56545c8084b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6071b56545c8084b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6071b56545c8084b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6071b56545c8084b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6071b56545c8084b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6071b56545c8084b)]
    #[bench::space_run(args = (8usize), setup = setup_native_6071b56545c8084b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6071b56545c8084b)]
    #[bench::alternating(args = (10usize), setup = setup_native_6071b56545c8084b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6071b56545c8084b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6071b56545c8084b)]
    fn native_6071b56545c8084b(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6071b56545c8084b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6071b56545c8084b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6071B56545C8084B,
        GROUP_NAME,
        "count_rust_gs_s_s_s_6071b56545c8084b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6071b56545c8084b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6071b56545c8084b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6071b56545c8084b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6071b56545c8084b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6071b56545c8084b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6071b56545c8084b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6071b56545c8084b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6071b56545c8084b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6071b56545c8084b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6071b56545c8084b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6071b56545c8084b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6071b56545c8084b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6071b56545c8084b)]
    fn rust_6071b56545c8084b(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6071b56545c8084b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6071b56545c8084b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6071B56545C8084B,
        GROUP_NAME,
        "count_rust_gs_s_s_s_6071b56545c8084b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6071b56545c8084b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6071b56545c8084b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6071b56545c8084b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6071b56545c8084b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6071b56545c8084b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6071b56545c8084b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6071b56545c8084b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6071b56545c8084b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6071b56545c8084b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6071b56545c8084b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6071b56545c8084b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6071b56545c8084b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6071b56545c8084b)]
    fn reference_6071b56545c8084b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6071b56545c8084b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_04bfa97eb00652f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_04BFA97EB00652F5,
        GROUP_NAME,
        "count_rust_set_cookie_s_04bfa97eb00652f5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_04bfa97eb00652f5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_04bfa97eb00652f5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_04bfa97eb00652f5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_04bfa97eb00652f5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_04bfa97eb00652f5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_04bfa97eb00652f5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_04bfa97eb00652f5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_04bfa97eb00652f5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_04bfa97eb00652f5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_04bfa97eb00652f5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_04bfa97eb00652f5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_04bfa97eb00652f5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_04bfa97eb00652f5)]
    fn rust_04bfa97eb00652f5(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_04bfa97eb00652f5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_04bfa97eb00652f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_04BFA97EB00652F5,
        GROUP_NAME,
        "count_rust_set_cookie_s_04bfa97eb00652f5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_04bfa97eb00652f5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_04bfa97eb00652f5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_04bfa97eb00652f5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_04bfa97eb00652f5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_04bfa97eb00652f5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_04bfa97eb00652f5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_04bfa97eb00652f5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_04bfa97eb00652f5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_04bfa97eb00652f5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_04bfa97eb00652f5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_04bfa97eb00652f5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_04bfa97eb00652f5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_04bfa97eb00652f5)]
    fn reference_04bfa97eb00652f5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_04bfa97eb00652f5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c566df94cef46eb8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C566DF94CEF46EB8,
        GROUP_NAME,
        "count_rust_namespace_s_c566df94cef46eb8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c566df94cef46eb8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c566df94cef46eb8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c566df94cef46eb8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c566df94cef46eb8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c566df94cef46eb8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c566df94cef46eb8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c566df94cef46eb8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c566df94cef46eb8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c566df94cef46eb8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c566df94cef46eb8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c566df94cef46eb8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c566df94cef46eb8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c566df94cef46eb8)]
    fn rust_c566df94cef46eb8(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c566df94cef46eb8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c566df94cef46eb8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C566DF94CEF46EB8,
        GROUP_NAME,
        "count_rust_namespace_s_c566df94cef46eb8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c566df94cef46eb8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c566df94cef46eb8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c566df94cef46eb8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c566df94cef46eb8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c566df94cef46eb8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c566df94cef46eb8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c566df94cef46eb8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c566df94cef46eb8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c566df94cef46eb8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c566df94cef46eb8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c566df94cef46eb8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c566df94cef46eb8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c566df94cef46eb8)]
    fn reference_c566df94cef46eb8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c566df94cef46eb8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7ef5fb2cc039b31c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7EF5FB2CC039B31C,
        GROUP_NAME,
        "count_rust_accession_s_7ef5fb2cc039b31c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7ef5fb2cc039b31c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7ef5fb2cc039b31c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7ef5fb2cc039b31c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7ef5fb2cc039b31c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7ef5fb2cc039b31c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7ef5fb2cc039b31c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7ef5fb2cc039b31c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7ef5fb2cc039b31c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7ef5fb2cc039b31c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7ef5fb2cc039b31c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7ef5fb2cc039b31c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7ef5fb2cc039b31c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7ef5fb2cc039b31c)]
    fn rust_7ef5fb2cc039b31c(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7ef5fb2cc039b31c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7ef5fb2cc039b31c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7EF5FB2CC039B31C,
        GROUP_NAME,
        "count_rust_accession_s_7ef5fb2cc039b31c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7ef5fb2cc039b31c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7ef5fb2cc039b31c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7ef5fb2cc039b31c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7ef5fb2cc039b31c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7ef5fb2cc039b31c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7ef5fb2cc039b31c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7ef5fb2cc039b31c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7ef5fb2cc039b31c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7ef5fb2cc039b31c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7ef5fb2cc039b31c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7ef5fb2cc039b31c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7ef5fb2cc039b31c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7ef5fb2cc039b31c)]
    fn reference_7ef5fb2cc039b31c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7ef5fb2cc039b31c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_089bd41449260096(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_089BD41449260096,
        GROUP_NAME,
        "count_rust_perl_lib_089bd41449260096"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_089bd41449260096)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_089bd41449260096)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_089bd41449260096)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_089bd41449260096)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_089bd41449260096)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_089bd41449260096)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_089bd41449260096)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_089bd41449260096)]
    #[bench::space_run(args = (8usize), setup = setup_rust_089bd41449260096)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_089bd41449260096)]
    #[bench::alternating(args = (10usize), setup = setup_rust_089bd41449260096)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_089bd41449260096)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_089bd41449260096)]
    fn rust_089bd41449260096(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_089bd41449260096"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_089bd41449260096(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_089BD41449260096,
        GROUP_NAME,
        "count_rust_perl_lib_089bd41449260096"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_089bd41449260096)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_089bd41449260096)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_089bd41449260096)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_089bd41449260096)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_089bd41449260096)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_089bd41449260096)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_089bd41449260096)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_089bd41449260096)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_089bd41449260096)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_089bd41449260096)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_089bd41449260096)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_089bd41449260096)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_089bd41449260096)]
    fn reference_089bd41449260096(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_089bd41449260096"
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
                criterion::BenchmarkId::new(NATIVE_145B0D69B24A9DAE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_145b0d69b24a9dae(regime);
                    bencher.iter(|| native_145b0d69b24a9dae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_145B0D69B24A9DAE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_145b0d69b24a9dae(regime);
                    bencher.iter(|| rust_145b0d69b24a9dae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_145B0D69B24A9DAE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_145b0d69b24a9dae(regime);
                    bencher.iter(|| reference_145b0d69b24a9dae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DF35C9A4FE7B5951.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_df35c9a4fe7b5951(regime);
                    bencher.iter(|| native_df35c9a4fe7b5951(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DF35C9A4FE7B5951.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_df35c9a4fe7b5951(regime);
                    bencher.iter(|| rust_df35c9a4fe7b5951(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF35C9A4FE7B5951.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df35c9a4fe7b5951(regime);
                    bencher.iter(|| reference_df35c9a4fe7b5951(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2F9D39757D8111F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2f9d39757d8111f0(regime);
                    bencher.iter(|| native_2f9d39757d8111f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2F9D39757D8111F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2f9d39757d8111f0(regime);
                    bencher.iter(|| rust_2f9d39757d8111f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F9D39757D8111F0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f9d39757d8111f0(regime);
                    bencher.iter(|| reference_2f9d39757d8111f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4D1651A85694BB1D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4d1651a85694bb1d(regime);
                    bencher.iter(|| native_4d1651a85694bb1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4D1651A85694BB1D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4d1651a85694bb1d(regime);
                    bencher.iter(|| rust_4d1651a85694bb1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4D1651A85694BB1D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4d1651a85694bb1d(regime);
                    bencher.iter(|| reference_4d1651a85694bb1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9473C711E328005D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9473c711e328005d(regime);
                    bencher.iter(|| rust_9473c711e328005d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9473C711E328005D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9473c711e328005d(regime);
                    bencher.iter(|| reference_9473c711e328005d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_27E0432EF975C5DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_27e0432ef975c5db(regime);
                    bencher.iter(|| native_27e0432ef975c5db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_27E0432EF975C5DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_27e0432ef975c5db(regime);
                    bencher.iter(|| rust_27e0432ef975c5db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_27E0432EF975C5DB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_27e0432ef975c5db(regime);
                    bencher.iter(|| reference_27e0432ef975c5db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_20771A6B9BBA72D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_20771a6b9bba72d8(regime);
                    bencher.iter(|| native_20771a6b9bba72d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_20771A6B9BBA72D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_20771a6b9bba72d8(regime);
                    bencher.iter(|| rust_20771a6b9bba72d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_20771A6B9BBA72D8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_20771a6b9bba72d8(regime);
                    bencher.iter(|| reference_20771a6b9bba72d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_44B74B010CE49059.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_44b74b010ce49059(regime);
                    bencher.iter(|| native_44b74b010ce49059(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_44B74B010CE49059.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_44b74b010ce49059(regime);
                    bencher.iter(|| rust_44b74b010ce49059(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_44B74B010CE49059.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_44b74b010ce49059(regime);
                    bencher.iter(|| reference_44b74b010ce49059(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8A6B5603DDD6C6EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8a6b5603ddd6c6ee(regime);
                    bencher.iter(|| native_8a6b5603ddd6c6ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8A6B5603DDD6C6EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8a6b5603ddd6c6ee(regime);
                    bencher.iter(|| rust_8a6b5603ddd6c6ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8A6B5603DDD6C6EE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8a6b5603ddd6c6ee(regime);
                    bencher.iter(|| reference_8a6b5603ddd6c6ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ABE1B0432B1D3B04.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_abe1b0432b1d3b04(regime);
                    bencher.iter(|| native_abe1b0432b1d3b04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ABE1B0432B1D3B04.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_abe1b0432b1d3b04(regime);
                    bencher.iter(|| rust_abe1b0432b1d3b04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ABE1B0432B1D3B04.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_abe1b0432b1d3b04(regime);
                    bencher.iter(|| reference_abe1b0432b1d3b04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_34EA1F8911FFC389.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_34ea1f8911ffc389(regime);
                    bencher.iter(|| native_34ea1f8911ffc389(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_34EA1F8911FFC389.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_34ea1f8911ffc389(regime);
                    bencher.iter(|| rust_34ea1f8911ffc389(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_34EA1F8911FFC389.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_34ea1f8911ffc389(regime);
                    bencher.iter(|| reference_34ea1f8911ffc389(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B6E7BE034AEC07EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b6e7be034aec07ec(regime);
                    bencher.iter(|| rust_b6e7be034aec07ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B6E7BE034AEC07EC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b6e7be034aec07ec(regime);
                    bencher.iter(|| reference_b6e7be034aec07ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_94A6A440EEF242CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_94a6a440eef242cf(regime);
                    bencher.iter(|| native_94a6a440eef242cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_94A6A440EEF242CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_94a6a440eef242cf(regime);
                    bencher.iter(|| rust_94a6a440eef242cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_94A6A440EEF242CF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_94a6a440eef242cf(regime);
                    bencher.iter(|| reference_94a6a440eef242cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_91341EDDA5EA078A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_91341edda5ea078a(regime);
                    bencher.iter(|| rust_91341edda5ea078a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_91341EDDA5EA078A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_91341edda5ea078a(regime);
                    bencher.iter(|| reference_91341edda5ea078a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2146E0FD374E5BD6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2146e0fd374e5bd6(regime);
                    bencher.iter(|| rust_2146e0fd374e5bd6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2146E0FD374E5BD6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2146e0fd374e5bd6(regime);
                    bencher.iter(|| reference_2146e0fd374e5bd6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0974ABE3539BED2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0974abe3539bed2e(regime);
                    bencher.iter(|| rust_0974abe3539bed2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0974ABE3539BED2E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0974abe3539bed2e(regime);
                    bencher.iter(|| reference_0974abe3539bed2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4BF086C4B8D25444.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4bf086c4b8d25444(regime);
                    bencher.iter(|| rust_4bf086c4b8d25444(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4BF086C4B8D25444.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4bf086c4b8d25444(regime);
                    bencher.iter(|| reference_4bf086c4b8d25444(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_59442205BB7A3AE7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_59442205bb7a3ae7(regime);
                    bencher.iter(|| rust_59442205bb7a3ae7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_59442205BB7A3AE7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_59442205bb7a3ae7(regime);
                    bencher.iter(|| reference_59442205bb7a3ae7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F1581B633432828A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f1581b633432828a(regime);
                    bencher.iter(|| rust_f1581b633432828a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F1581B633432828A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f1581b633432828a(regime);
                    bencher.iter(|| reference_f1581b633432828a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_37EF1C1EC3562A85.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_37ef1c1ec3562a85(regime);
                    bencher.iter(|| native_37ef1c1ec3562a85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_37EF1C1EC3562A85.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_37ef1c1ec3562a85(regime);
                    bencher.iter(|| rust_37ef1c1ec3562a85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_37EF1C1EC3562A85.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_37ef1c1ec3562a85(regime);
                    bencher.iter(|| reference_37ef1c1ec3562a85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7EC87E1264248DF5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7ec87e1264248df5(regime);
                    bencher.iter(|| native_7ec87e1264248df5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7EC87E1264248DF5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7ec87e1264248df5(regime);
                    bencher.iter(|| rust_7ec87e1264248df5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7EC87E1264248DF5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7ec87e1264248df5(regime);
                    bencher.iter(|| reference_7ec87e1264248df5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_34880749200857D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_34880749200857d1(regime);
                    bencher.iter(|| native_34880749200857d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_34880749200857D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_34880749200857d1(regime);
                    bencher.iter(|| rust_34880749200857d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_34880749200857D1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_34880749200857d1(regime);
                    bencher.iter(|| reference_34880749200857d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_480D95F71F2D6DC9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_480d95f71f2d6dc9(regime);
                    bencher.iter(|| native_480d95f71f2d6dc9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_480D95F71F2D6DC9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_480d95f71f2d6dc9(regime);
                    bencher.iter(|| rust_480d95f71f2d6dc9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_480D95F71F2D6DC9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_480d95f71f2d6dc9(regime);
                    bencher.iter(|| reference_480d95f71f2d6dc9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_97B7D67DB0A34196.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_97b7d67db0a34196(regime);
                    bencher.iter(|| native_97b7d67db0a34196(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_97B7D67DB0A34196.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_97b7d67db0a34196(regime);
                    bencher.iter(|| rust_97b7d67db0a34196(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_97B7D67DB0A34196.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_97b7d67db0a34196(regime);
                    bencher.iter(|| reference_97b7d67db0a34196(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C0673F73E2873FC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c0673f73e2873fc5(regime);
                    bencher.iter(|| native_c0673f73e2873fc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C0673F73E2873FC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c0673f73e2873fc5(regime);
                    bencher.iter(|| rust_c0673f73e2873fc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C0673F73E2873FC5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c0673f73e2873fc5(regime);
                    bencher.iter(|| reference_c0673f73e2873fc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_686DD587BCFADB60.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_686dd587bcfadb60(regime);
                    bencher.iter(|| native_686dd587bcfadb60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_686DD587BCFADB60.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_686dd587bcfadb60(regime);
                    bencher.iter(|| rust_686dd587bcfadb60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_686DD587BCFADB60.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_686dd587bcfadb60(regime);
                    bencher.iter(|| reference_686dd587bcfadb60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7E8FC36FD22F600C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7e8fc36fd22f600c(regime);
                    bencher.iter(|| native_7e8fc36fd22f600c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7E8FC36FD22F600C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7e8fc36fd22f600c(regime);
                    bencher.iter(|| rust_7e8fc36fd22f600c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7E8FC36FD22F600C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7e8fc36fd22f600c(regime);
                    bencher.iter(|| reference_7e8fc36fd22f600c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6071B56545C8084B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6071b56545c8084b(regime);
                    bencher.iter(|| native_6071b56545c8084b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6071B56545C8084B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6071b56545c8084b(regime);
                    bencher.iter(|| rust_6071b56545c8084b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6071B56545C8084B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6071b56545c8084b(regime);
                    bencher.iter(|| reference_6071b56545c8084b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_04BFA97EB00652F5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_04bfa97eb00652f5(regime);
                    bencher.iter(|| rust_04bfa97eb00652f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_04BFA97EB00652F5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_04bfa97eb00652f5(regime);
                    bencher.iter(|| reference_04bfa97eb00652f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C566DF94CEF46EB8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c566df94cef46eb8(regime);
                    bencher.iter(|| rust_c566df94cef46eb8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C566DF94CEF46EB8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c566df94cef46eb8(regime);
                    bencher.iter(|| reference_c566df94cef46eb8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7EF5FB2CC039B31C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7ef5fb2cc039b31c(regime);
                    bencher.iter(|| rust_7ef5fb2cc039b31c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7EF5FB2CC039B31C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7ef5fb2cc039b31c(regime);
                    bencher.iter(|| reference_7ef5fb2cc039b31c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_089BD41449260096.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_089bd41449260096(regime);
                    bencher.iter(|| rust_089bd41449260096(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_089BD41449260096.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_089bd41449260096(regime);
                    bencher.iter(|| reference_089bd41449260096(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_145B0D69B24A9DAE , RUST_145B0D69B24A9DAE , REFERENCE_145B0D69B24A9DAE , NATIVE_DF35C9A4FE7B5951 , RUST_DF35C9A4FE7B5951 , REFERENCE_DF35C9A4FE7B5951 , NATIVE_2F9D39757D8111F0 , RUST_2F9D39757D8111F0 , REFERENCE_2F9D39757D8111F0 , NATIVE_4D1651A85694BB1D , RUST_4D1651A85694BB1D , REFERENCE_4D1651A85694BB1D , RUST_9473C711E328005D , REFERENCE_9473C711E328005D , NATIVE_27E0432EF975C5DB , RUST_27E0432EF975C5DB , REFERENCE_27E0432EF975C5DB , NATIVE_20771A6B9BBA72D8 , RUST_20771A6B9BBA72D8 , REFERENCE_20771A6B9BBA72D8 , NATIVE_44B74B010CE49059 , RUST_44B74B010CE49059 , REFERENCE_44B74B010CE49059 , NATIVE_8A6B5603DDD6C6EE , RUST_8A6B5603DDD6C6EE , REFERENCE_8A6B5603DDD6C6EE , NATIVE_ABE1B0432B1D3B04 , RUST_ABE1B0432B1D3B04 , REFERENCE_ABE1B0432B1D3B04 , NATIVE_34EA1F8911FFC389 , RUST_34EA1F8911FFC389 , REFERENCE_34EA1F8911FFC389 , RUST_B6E7BE034AEC07EC , REFERENCE_B6E7BE034AEC07EC , NATIVE_94A6A440EEF242CF , RUST_94A6A440EEF242CF , REFERENCE_94A6A440EEF242CF , RUST_91341EDDA5EA078A , REFERENCE_91341EDDA5EA078A , RUST_2146E0FD374E5BD6 , REFERENCE_2146E0FD374E5BD6 , RUST_0974ABE3539BED2E , REFERENCE_0974ABE3539BED2E , RUST_4BF086C4B8D25444 , REFERENCE_4BF086C4B8D25444 , RUST_59442205BB7A3AE7 , REFERENCE_59442205BB7A3AE7 , RUST_F1581B633432828A , REFERENCE_F1581B633432828A , NATIVE_37EF1C1EC3562A85 , RUST_37EF1C1EC3562A85 , REFERENCE_37EF1C1EC3562A85 , NATIVE_7EC87E1264248DF5 , RUST_7EC87E1264248DF5 , REFERENCE_7EC87E1264248DF5 , NATIVE_34880749200857D1 , RUST_34880749200857D1 , REFERENCE_34880749200857D1 , NATIVE_480D95F71F2D6DC9 , RUST_480D95F71F2D6DC9 , REFERENCE_480D95F71F2D6DC9 , NATIVE_97B7D67DB0A34196 , RUST_97B7D67DB0A34196 , REFERENCE_97B7D67DB0A34196 , NATIVE_C0673F73E2873FC5 , RUST_C0673F73E2873FC5 , REFERENCE_C0673F73E2873FC5 , NATIVE_686DD587BCFADB60 , RUST_686DD587BCFADB60 , REFERENCE_686DD587BCFADB60 , NATIVE_7E8FC36FD22F600C , RUST_7E8FC36FD22F600C , REFERENCE_7E8FC36FD22F600C , NATIVE_6071B56545C8084B , RUST_6071B56545C8084B , REFERENCE_6071B56545C8084B , RUST_04BFA97EB00652F5 , REFERENCE_04BFA97EB00652F5 , RUST_C566DF94CEF46EB8 , REFERENCE_C566DF94CEF46EB8 , RUST_7EF5FB2CC039B31C , REFERENCE_7EF5FB2CC039B31C , RUST_089BD41449260096 , REFERENCE_089BD41449260096] , } , } ,);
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
