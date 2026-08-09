//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_nested_repeat_unicode_anchored_006";
regexity::regex!(
    Native0,
    "^HTTP\\/[0-9]+(?:\\.[0-9]+)? [0-9]{3}(?: [^\\r\\n]*)?(?:\\r\\n|\\r|\\n)?$",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "^HTTP\\/[0-9]+(?:\\.[0-9]+)? [0-9]{3}(?: [^\\r\\n]*)?(?:\\r\\n|\\r|\\n)?$",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^---[^\\n]*+\\n", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^---[^\\n]*+\\n", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^use\\s+([^\\W\\d]\\w*(?:::\\w+)*)\\s+(v?[\\d\\.]+)",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^use\\s+([^\\W\\d]\\w*(?:::\\w+)*)\\s+(v?[\\d\\.]+)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^use\\s+([^\\W\\d]\\w*(?:::\\w+)*)\\s+([\\d\\.]+)",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "^use\\s+([^\\W\\d]\\w*(?:::\\w+)*)\\s+([\\d\\.]+)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^CUBRID:[^:]+(:[0-9][1-9]{0,4})?:[^:]+:([^:]*):([^:]*):(\\?.+)?$",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^CUBRID:[^:]+(:[0-9][1-9]{0,4})?:[^:]+:([^:]*):([^:]*):(\\?.+)?$",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^CUBRID:[^:]+(:[0-9][1-9]{0,4})?:[^:]+:[^:]*:[^:]*:(\\?.+)?$",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^CUBRID:[^:]+(:[0-9][1-9]{0,4})?:[^:]+:[^:]*:[^:]*:(\\?.+)?$",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^tlsv\\d+(?:\\.\\d+)?$", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^tlsv\\d+(?:\\.\\d+)?$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^#\\s+(?:Specification:\\s*)?([^\\n]+)",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^#\\s+(?:Specification:\\s*)?([^\\n]+)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^SELECT\\s+(?:ALL\\s+|DISTINCT\\s+)?(?:.*?)\\s+FROM\\s+(.*)$",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "^SELECT\\s+(?:ALL\\s+|DISTINCT\\s+)?(?:.*?)\\s+FROM\\s+(.*)$",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "\\Ahttps://[\\w-]+\\.lovable\\.app(?:/[\\w.-]*)*/?\\z",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "\\Ahttps://[\\w-]+\\.lovable\\.app(?:/[\\w.-]*)*/?\\z",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "\\Ahttps://[\\w-]+\\.netlify\\.app(/\\S*)?\\z",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "\\Ahttps://[\\w-]+\\.netlify\\.app(/\\S*)?\\z",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^/\\*\\*\\n(\\s*\\*\\s*\\n)*\\s*\\*?\\*/$",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^/\\*\\*\\n(\\s*\\*\\s*\\n)*\\s*\\*?\\*/$",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^<\\s*[\\w]{1,20}+://", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^<\\s*[\\w]{1,20}+://", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^>\\s*\\d+:(\\d+)-(\\d+)\\s+([+-]{1})(?:\\s+(\\S+)\\s*(\\S\\.*)?)?",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^>\\s*\\d+:(\\d+)-(\\d+)\\s+([+-]{1})(?:\\s+(\\S+)\\s*(\\S\\.*)?)?",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^<\\s*(/\\s*)?([a-zA-Z0-9-]+)([^>]*)>?$",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^<\\s*(/\\s*)?([a-zA-Z0-9-]+)([^>]*)>?$",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^---\\s*(?:(.+)\\s*)?\\z", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^---\\s*(?:(.+)\\s*)?\\z", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^Armbian\\S*(?: OS)? (\\d+)\\.0?(\\d+)\\S*(?: (\\w+))?",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "^Armbian\\S*(?: OS)? (\\d+)\\.0?(\\d+)\\S*(?: (\\w+))?",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^\\[[^ ]* (?<time>[^\\]]*)\\] \\[(?<level>[^\\]]*)\\](?: \\[pid (?<pid>[^\\]]*)\\])?( \\[client (?<client>[^\\]]*)\\])? (?<message>.*)$",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^\\[[^ ]* (?<time>[^\\]]*)\\] \\[(?<level>[^\\]]*)\\](?: \\[pid (?<pid>[^\\]]*)\\])?( \\[client (?<client>[^\\]]*)\\])? (?<message>.*)$",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^bytes\\s*=\\s*(\\d+)?\\s*-\\s*(\\d+)?$",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^bytes\\s*=\\s*(\\d+)?\\s*-\\s*(\\d+)?$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^\\-((?P<leadspaces>\\s+)(?P<value>.+))?$",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "^\\-((?P<leadspaces>\\s+)(?P<value>.+))?$",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^gcc(@\\d+)?$", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^gcc(@\\d+)?$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^llvm(@\\d+)?$", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^llvm(@\\d+)?$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^0:0:0:0:0:0:0:1(%.*)?$", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^0:0:0:0:0:0:0:1(%.*)?$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^-isysroot(.+)?", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^-isysroot(.+)?", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^--sysroot(.+)?", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^--sysroot(.+)?", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "\\Ahttps://registry\\.npmjs\\.org/(?:((?:@|%40)[^/]+)/)?([^/@%][^/]*)/-/",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "\\Ahttps://registry\\.npmjs\\.org/(?:((?:@|%40)[^/]+)/)?([^/@%][^/]*)/-/",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^%(?:\\d+\\$)?[-+]?0(?:\\.0)?s$", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^%(?:\\d+\\$)?[-+]?0(?:\\.0)?s$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^\\[\\](?:\\s+\\#.*)?\\z", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^\\[\\](?:\\s+\\#.*)?\\z", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "\\Ahttps://(?:[a-zA-Z0-9-]{1,20}\\.)?livecodes\\.io(?:/?|/?\\?[^\\s#]*|/?\\#\\S*)\\z",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "\\Ahttps://(?:[a-zA-Z0-9-]{1,20}\\.)?livecodes\\.io(?:/?|/?\\?[^\\s#]*|/?\\#\\S*)\\z",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "^http://(?:[^/]*\\.)?archive\\.org",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^http://(?:[^/]*\\.)?archive\\.org", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "^http://(?:[^/]*\\.)?mirrorservice\\.org/",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "^http://(?:[^/]*\\.)?mirrorservice\\.org/",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^http://(?:[^/]*\\.)?apache\\.org/",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^http://(?:[^/]*\\.)?apache\\.org/", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 10741usize,
        id: "b99750e97a1dd36c",
        pattern: "^HTTP\\/[0-9]+(?:\\.[0-9]+)? [0-9]{3}(?: [^\\r\\n]*)?(?:\\r\\n|\\r|\\n)?$",
        engine: "PHP PCRE2",
        url: "https://github.com/guzzle/guzzle/blob/7b7b04a0f5a548bfe9ced4b56f5661deee229ac3/src/Handler/HeaderProcessor.php",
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
        index: 10315usize,
        id: "3a53571f99f38ccd",
        pattern: "^---[^\\n]*+\\n",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Yaml/Parser.php",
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
        index: 12900usize,
        id: "edf0459baf0d498c",
        pattern: "^use\\s+([^\\W\\d]\\w*(?:::\\w+)*)\\s+(v?[\\d\\.]+)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/testdist/MI-EUMM/inc/Module/Install/Metadata.pm",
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
        index: 12899usize,
        id: "85415f49cdd3f53b",
        pattern: "^use\\s+([^\\W\\d]\\w*(?:::\\w+)*)\\s+([\\d\\.]+)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/testdist/MI-EUMM/inc/Module/Install/Metadata.pm",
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
        index: 10689usize,
        id: "cb7cd8788576529f",
        pattern: "^CUBRID:[^:]+(:[0-9][1-9]{0,4})?:[^:]+:([^:]*):([^:]*):(\\?.+)?$",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/database/drivers/cubrid/cubrid_driver.php",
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
        index: 10690usize,
        id: "a007e2d60a4f26db",
        pattern: "^CUBRID:[^:]+(:[0-9][1-9]{0,4})?:[^:]+:[^:]*:[^:]*:(\\?.+)?$",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/database/drivers/cubrid/cubrid_driver.php",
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
        index: 12881usize,
        id: "c509bd63a7b25b97",
        pattern: "^tlsv\\d+(?:\\.\\d+)?$",
        engine: "PHP PCRE2",
        url: "https://github.com/guzzle/guzzle/blob/7b7b04a0f5a548bfe9ced4b56f5661deee229ac3/src/Handler/StreamHandler.php",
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
        index: 8695usize,
        id: "e864451130c741e7",
        pattern: "^#\\s+(?:Specification:\\s*)?([^\\n]+)",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/audit_specifications.pl",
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
        index: 10841usize,
        id: "297a7786d408dbcd",
        pattern: "^SELECT\\s+(?:ALL\\s+|DISTINCT\\s+)?(?:.*?)\\s+FROM\\s+(.*)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_db.php",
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
        index: 7223usize,
        id: "bf71cfb3521e1fe1",
        pattern: "\\Ahttps://[\\w-]+\\.lovable\\.app(?:/[\\w.-]*)*/?\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/lovable_tag.rb",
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
        index: 7224usize,
        id: "0ce180890c5e29fe",
        pattern: "\\Ahttps://[\\w-]+\\.netlify\\.app(/\\S*)?\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/netlify_tag.rb",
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
        index: 10458usize,
        id: "c4304055ded2f650",
        pattern: "^/\\*\\*\\n(\\s*\\*\\s*\\n)*\\s*\\*?\\*/$",
        engine: "PHP PCRE2",
        url: "https://github.com/vimeo/psalm/blob/7385c402699026d000ccce5f96415257c0ccc0d0/src/Psalm/Internal/FileManipulation/FileManipulationBuffer.php",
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
        index: 10593usize,
        id: "3f5a8c46db1cdef5",
        pattern: "^<\\s*[\\w]{1,20}+://",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
        index: 10627usize,
        id: "ce1eb3018bdcb9a8",
        pattern: "^>\\s*\\d+:(\\d+)-(\\d+)\\s+([+-]{1})(?:\\s+(\\S+)\\s*(\\S\\.*)?)?",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/AlignIO/xmfa.pm",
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
        index: 10590usize,
        id: "187069017b86f80f",
        pattern: "^<\\s*(/\\s*)?([a-zA-Z0-9-]+)([^>]*)>?$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/kses.php",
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
        index: 10321usize,
        id: "810f5bb31d6cd229",
        pattern: "^---\\s*(?:(.+)\\s*)?\\z",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/CPAN/Meta/YAML.pm",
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
        index: 10673usize,
        id: "bc3baa4ea25d3e15",
        pattern: "^Armbian\\S*(?: OS)? (\\d+)\\.0?(\\d+)\\S*(?: (\\w+))?",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/dev-cmd/formula-analytics.rb",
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
        index: 11918usize,
        id: "80048c99b9b534b4",
        pattern: "^\\[[^ ]* (?<time>[^\\]]*)\\] \\[(?<level>[^\\]]*)\\](?: \\[pid (?<pid>[^\\]]*)\\])?( \\[client (?<client>[^\\]]*)\\])? (?<message>.*)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/fluent/fluentd/blob/ed864f0e8dfae73a276d7f563cc3bb22f0a39df7/lib/fluent/plugin/parser_apache_error.rb",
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
        index: 12413usize,
        id: "1ac3a1a9d6e574a4",
        pattern: "^bytes\\s*=\\s*(\\d+)?\\s*-\\s*(\\d+)?$",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Http/Response.php",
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
        index: 11771usize,
        id: "ae84307bdb155c5f",
        pattern: "^\\-((?P<leadspaces>\\s+)(?P<value>.+))?$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Yaml/Parser.php",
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
        index: 12527usize,
        id: "1a4327e0001d86bb",
        pattern: "^gcc(@\\d+)?$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/compilers/compiler_selector.rb",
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
        index: 12702usize,
        id: "e16a641170ca2fb3",
        pattern: "^llvm(@\\d+)?$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/extend/ENV/super.rb",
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
        index: 10496usize,
        id: "30b5eeff98ba9ba3",
        pattern: "^0:0:0:0:0:0:0:1(%.*)?$",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/actionpack/lib/action_dispatch/http/request.rb",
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
        index: 10366usize,
        id: "1da286acb3229057",
        pattern: "^-isysroot(.+)?",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/shims/super/cc",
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
        index: 10331usize,
        id: "d7305dd0825ca4e3",
        pattern: "^--sysroot(.+)?",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/shims/super/cc",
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
        index: 7234usize,
        id: "fbf30141afe6345e",
        pattern: "\\Ahttps://registry\\.npmjs\\.org/(?:((?:@|%40)[^/]+)/)?([^/@%][^/]*)/-/",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/vulns/identify.rb",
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
        index: 8706usize,
        id: "a155773aa5adfc4f",
        pattern: "^%(?:\\d+\\$)?[-+]?0(?:\\.0)?s$",
        engine: "PHP PCRE2",
        url: "https://github.com/vimeo/psalm/blob/7385c402699026d000ccce5f96415257c0ccc0d0/src/Psalm/Internal/Provider/ReturnTypeProvider/SprintfReturnTypeProvider.php",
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
        index: 11922usize,
        id: "9b073a2bca3aca75",
        pattern: "^\\[\\](?:\\s+\\#.*)?\\z",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/CPAN/Meta/YAML.pm",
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
        index: 7216usize,
        id: "63d27201af40c755",
        pattern: "\\Ahttps://(?:[a-zA-Z0-9-]{1,20}\\.)?livecodes\\.io(?:/?|/?\\?[^\\s#]*|/?\\#\\S*)\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/livecodes_tag.rb",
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
        index: 12575usize,
        id: "5d0c995a193de679",
        pattern: "^http://(?:[^/]*\\.)?archive\\.org",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/url_helper.rb",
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
        index: 12578usize,
        id: "7aff82771d0b8a82",
        pattern: "^http://(?:[^/]*\\.)?mirrorservice\\.org/",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/url_helper.rb",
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
        index: 12574usize,
        id: "92fc46760b4054b0",
        pattern: "^http://(?:[^/]*\\.)?apache\\.org/",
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
    fn setup_native_b99750e97a1dd36c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B99750E97A1DD36C,
        GROUP_NAME,
        "count_pcre_http_0_9_0_b99750e97a1dd36c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b99750e97a1dd36c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b99750e97a1dd36c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b99750e97a1dd36c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b99750e97a1dd36c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b99750e97a1dd36c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b99750e97a1dd36c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b99750e97a1dd36c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b99750e97a1dd36c)]
    #[bench::space_run(args = (8usize), setup = setup_native_b99750e97a1dd36c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b99750e97a1dd36c)]
    #[bench::alternating(args = (10usize), setup = setup_native_b99750e97a1dd36c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b99750e97a1dd36c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b99750e97a1dd36c)]
    fn native_b99750e97a1dd36c(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b99750e97a1dd36c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b99750e97a1dd36c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B99750E97A1DD36C,
        GROUP_NAME,
        "count_rust_http_0_9_0_b99750e97a1dd36c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b99750e97a1dd36c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b99750e97a1dd36c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b99750e97a1dd36c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b99750e97a1dd36c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b99750e97a1dd36c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b99750e97a1dd36c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b99750e97a1dd36c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b99750e97a1dd36c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b99750e97a1dd36c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b99750e97a1dd36c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b99750e97a1dd36c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b99750e97a1dd36c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b99750e97a1dd36c)]
    fn rust_b99750e97a1dd36c(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b99750e97a1dd36c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b99750e97a1dd36c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B99750E97A1DD36C,
        GROUP_NAME,
        "count_rust_http_0_9_0_b99750e97a1dd36c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b99750e97a1dd36c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b99750e97a1dd36c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b99750e97a1dd36c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b99750e97a1dd36c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b99750e97a1dd36c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b99750e97a1dd36c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b99750e97a1dd36c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b99750e97a1dd36c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b99750e97a1dd36c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b99750e97a1dd36c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b99750e97a1dd36c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b99750e97a1dd36c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b99750e97a1dd36c)]
    fn reference_b99750e97a1dd36c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b99750e97a1dd36c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3a53571f99f38ccd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_3A53571F99F38CCD, GROUP_NAME, "count_pcre_n_n_3a53571f99f38ccd")]
    #[bench::empty(args = (0usize), setup = setup_native_3a53571f99f38ccd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3a53571f99f38ccd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3a53571f99f38ccd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3a53571f99f38ccd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3a53571f99f38ccd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3a53571f99f38ccd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3a53571f99f38ccd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3a53571f99f38ccd)]
    #[bench::space_run(args = (8usize), setup = setup_native_3a53571f99f38ccd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3a53571f99f38ccd)]
    #[bench::alternating(args = (10usize), setup = setup_native_3a53571f99f38ccd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3a53571f99f38ccd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3a53571f99f38ccd)]
    fn native_3a53571f99f38ccd(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3a53571f99f38ccd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3a53571f99f38ccd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3A53571F99F38CCD, GROUP_NAME, "count_rust_n_n_3a53571f99f38ccd")]
    #[bench::empty(args = (0usize), setup = setup_rust_3a53571f99f38ccd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3a53571f99f38ccd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3a53571f99f38ccd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3a53571f99f38ccd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3a53571f99f38ccd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3a53571f99f38ccd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3a53571f99f38ccd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3a53571f99f38ccd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3a53571f99f38ccd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3a53571f99f38ccd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3a53571f99f38ccd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3a53571f99f38ccd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3a53571f99f38ccd)]
    fn rust_3a53571f99f38ccd(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3a53571f99f38ccd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3a53571f99f38ccd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3A53571F99F38CCD,
        GROUP_NAME,
        "count_rust_n_n_3a53571f99f38ccd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3a53571f99f38ccd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3a53571f99f38ccd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3a53571f99f38ccd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3a53571f99f38ccd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3a53571f99f38ccd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3a53571f99f38ccd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3a53571f99f38ccd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3a53571f99f38ccd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3a53571f99f38ccd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3a53571f99f38ccd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3a53571f99f38ccd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3a53571f99f38ccd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3a53571f99f38ccd)]
    fn reference_3a53571f99f38ccd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3a53571f99f38ccd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_edf0459baf0d498c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EDF0459BAF0D498C,
        GROUP_NAME,
        "count_rust_use_s_w_d_edf0459baf0d498c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_edf0459baf0d498c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_edf0459baf0d498c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_edf0459baf0d498c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_edf0459baf0d498c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_edf0459baf0d498c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_edf0459baf0d498c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_edf0459baf0d498c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_edf0459baf0d498c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_edf0459baf0d498c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_edf0459baf0d498c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_edf0459baf0d498c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_edf0459baf0d498c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_edf0459baf0d498c)]
    fn rust_edf0459baf0d498c(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_edf0459baf0d498c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_edf0459baf0d498c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EDF0459BAF0D498C,
        GROUP_NAME,
        "count_rust_use_s_w_d_edf0459baf0d498c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_edf0459baf0d498c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_edf0459baf0d498c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_edf0459baf0d498c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_edf0459baf0d498c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_edf0459baf0d498c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_edf0459baf0d498c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_edf0459baf0d498c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_edf0459baf0d498c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_edf0459baf0d498c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_edf0459baf0d498c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_edf0459baf0d498c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_edf0459baf0d498c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_edf0459baf0d498c)]
    fn reference_edf0459baf0d498c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_edf0459baf0d498c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_85415f49cdd3f53b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_85415F49CDD3F53B,
        GROUP_NAME,
        "count_rust_use_s_w_d_85415f49cdd3f53b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_85415f49cdd3f53b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_85415f49cdd3f53b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_85415f49cdd3f53b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_85415f49cdd3f53b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_85415f49cdd3f53b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_85415f49cdd3f53b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_85415f49cdd3f53b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_85415f49cdd3f53b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_85415f49cdd3f53b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_85415f49cdd3f53b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_85415f49cdd3f53b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_85415f49cdd3f53b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_85415f49cdd3f53b)]
    fn rust_85415f49cdd3f53b(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_85415f49cdd3f53b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_85415f49cdd3f53b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_85415F49CDD3F53B,
        GROUP_NAME,
        "count_rust_use_s_w_d_85415f49cdd3f53b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_85415f49cdd3f53b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_85415f49cdd3f53b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_85415f49cdd3f53b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_85415f49cdd3f53b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_85415f49cdd3f53b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_85415f49cdd3f53b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_85415f49cdd3f53b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_85415f49cdd3f53b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_85415f49cdd3f53b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_85415f49cdd3f53b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_85415f49cdd3f53b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_85415f49cdd3f53b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_85415f49cdd3f53b)]
    fn reference_85415f49cdd3f53b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_85415f49cdd3f53b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cb7cd8788576529f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CB7CD8788576529F,
        GROUP_NAME,
        "count_pcre_cubrid_0_9_1_cb7cd8788576529f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cb7cd8788576529f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cb7cd8788576529f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cb7cd8788576529f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cb7cd8788576529f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cb7cd8788576529f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cb7cd8788576529f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cb7cd8788576529f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cb7cd8788576529f)]
    #[bench::space_run(args = (8usize), setup = setup_native_cb7cd8788576529f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cb7cd8788576529f)]
    #[bench::alternating(args = (10usize), setup = setup_native_cb7cd8788576529f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cb7cd8788576529f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cb7cd8788576529f)]
    fn native_cb7cd8788576529f(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cb7cd8788576529f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cb7cd8788576529f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CB7CD8788576529F,
        GROUP_NAME,
        "count_rust_cubrid_0_9_1_cb7cd8788576529f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cb7cd8788576529f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cb7cd8788576529f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cb7cd8788576529f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cb7cd8788576529f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cb7cd8788576529f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cb7cd8788576529f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cb7cd8788576529f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cb7cd8788576529f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cb7cd8788576529f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cb7cd8788576529f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cb7cd8788576529f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cb7cd8788576529f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cb7cd8788576529f)]
    fn rust_cb7cd8788576529f(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cb7cd8788576529f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cb7cd8788576529f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CB7CD8788576529F,
        GROUP_NAME,
        "count_rust_cubrid_0_9_1_cb7cd8788576529f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cb7cd8788576529f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cb7cd8788576529f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cb7cd8788576529f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cb7cd8788576529f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cb7cd8788576529f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cb7cd8788576529f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cb7cd8788576529f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cb7cd8788576529f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cb7cd8788576529f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cb7cd8788576529f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cb7cd8788576529f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cb7cd8788576529f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cb7cd8788576529f)]
    fn reference_cb7cd8788576529f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cb7cd8788576529f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a007e2d60a4f26db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A007E2D60A4F26DB,
        GROUP_NAME,
        "count_pcre_cubrid_0_9_1_a007e2d60a4f26db"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a007e2d60a4f26db)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a007e2d60a4f26db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a007e2d60a4f26db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a007e2d60a4f26db)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a007e2d60a4f26db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a007e2d60a4f26db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a007e2d60a4f26db)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a007e2d60a4f26db)]
    #[bench::space_run(args = (8usize), setup = setup_native_a007e2d60a4f26db)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a007e2d60a4f26db)]
    #[bench::alternating(args = (10usize), setup = setup_native_a007e2d60a4f26db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a007e2d60a4f26db)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a007e2d60a4f26db)]
    fn native_a007e2d60a4f26db(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a007e2d60a4f26db"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a007e2d60a4f26db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A007E2D60A4F26DB,
        GROUP_NAME,
        "count_rust_cubrid_0_9_1_a007e2d60a4f26db"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a007e2d60a4f26db)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a007e2d60a4f26db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a007e2d60a4f26db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a007e2d60a4f26db)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a007e2d60a4f26db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a007e2d60a4f26db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a007e2d60a4f26db)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a007e2d60a4f26db)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a007e2d60a4f26db)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a007e2d60a4f26db)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a007e2d60a4f26db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a007e2d60a4f26db)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a007e2d60a4f26db)]
    fn rust_a007e2d60a4f26db(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a007e2d60a4f26db"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a007e2d60a4f26db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A007E2D60A4F26DB,
        GROUP_NAME,
        "count_rust_cubrid_0_9_1_a007e2d60a4f26db"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a007e2d60a4f26db)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a007e2d60a4f26db)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a007e2d60a4f26db)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a007e2d60a4f26db)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a007e2d60a4f26db)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a007e2d60a4f26db)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a007e2d60a4f26db)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a007e2d60a4f26db)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a007e2d60a4f26db)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a007e2d60a4f26db)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a007e2d60a4f26db)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a007e2d60a4f26db)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a007e2d60a4f26db)]
    fn reference_a007e2d60a4f26db(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a007e2d60a4f26db"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c509bd63a7b25b97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C509BD63A7B25B97,
        GROUP_NAME,
        "count_pcre_tlsv_d_d_c509bd63a7b25b97"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c509bd63a7b25b97)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c509bd63a7b25b97)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c509bd63a7b25b97)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c509bd63a7b25b97)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c509bd63a7b25b97)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c509bd63a7b25b97)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c509bd63a7b25b97)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c509bd63a7b25b97)]
    #[bench::space_run(args = (8usize), setup = setup_native_c509bd63a7b25b97)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c509bd63a7b25b97)]
    #[bench::alternating(args = (10usize), setup = setup_native_c509bd63a7b25b97)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c509bd63a7b25b97)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c509bd63a7b25b97)]
    fn native_c509bd63a7b25b97(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c509bd63a7b25b97"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c509bd63a7b25b97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C509BD63A7B25B97,
        GROUP_NAME,
        "count_rust_tlsv_d_d_c509bd63a7b25b97"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c509bd63a7b25b97)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c509bd63a7b25b97)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c509bd63a7b25b97)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c509bd63a7b25b97)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c509bd63a7b25b97)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c509bd63a7b25b97)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c509bd63a7b25b97)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c509bd63a7b25b97)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c509bd63a7b25b97)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c509bd63a7b25b97)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c509bd63a7b25b97)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c509bd63a7b25b97)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c509bd63a7b25b97)]
    fn rust_c509bd63a7b25b97(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c509bd63a7b25b97"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c509bd63a7b25b97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C509BD63A7B25B97,
        GROUP_NAME,
        "count_rust_tlsv_d_d_c509bd63a7b25b97"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c509bd63a7b25b97)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c509bd63a7b25b97)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c509bd63a7b25b97)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c509bd63a7b25b97)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c509bd63a7b25b97)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c509bd63a7b25b97)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c509bd63a7b25b97)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c509bd63a7b25b97)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c509bd63a7b25b97)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c509bd63a7b25b97)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c509bd63a7b25b97)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c509bd63a7b25b97)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c509bd63a7b25b97)]
    fn reference_c509bd63a7b25b97(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c509bd63a7b25b97"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e864451130c741e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E864451130C741E7,
        GROUP_NAME,
        "count_rust_s_specification_s_n_e864451130c741e7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e864451130c741e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e864451130c741e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e864451130c741e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e864451130c741e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e864451130c741e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e864451130c741e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e864451130c741e7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e864451130c741e7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e864451130c741e7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e864451130c741e7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e864451130c741e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e864451130c741e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e864451130c741e7)]
    fn rust_e864451130c741e7(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e864451130c741e7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e864451130c741e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E864451130C741E7,
        GROUP_NAME,
        "count_rust_s_specification_s_n_e864451130c741e7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e864451130c741e7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e864451130c741e7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e864451130c741e7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e864451130c741e7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e864451130c741e7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e864451130c741e7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e864451130c741e7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e864451130c741e7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e864451130c741e7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e864451130c741e7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e864451130c741e7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e864451130c741e7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e864451130c741e7)]
    fn reference_e864451130c741e7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e864451130c741e7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_297a7786d408dbcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_297A7786D408DBCD,
        GROUP_NAME,
        "count_pcre_select_s_all_s_297a7786d408dbcd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_297a7786d408dbcd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_297a7786d408dbcd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_297a7786d408dbcd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_297a7786d408dbcd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_297a7786d408dbcd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_297a7786d408dbcd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_297a7786d408dbcd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_297a7786d408dbcd)]
    #[bench::space_run(args = (8usize), setup = setup_native_297a7786d408dbcd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_297a7786d408dbcd)]
    #[bench::alternating(args = (10usize), setup = setup_native_297a7786d408dbcd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_297a7786d408dbcd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_297a7786d408dbcd)]
    fn native_297a7786d408dbcd(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_297a7786d408dbcd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_297a7786d408dbcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_297A7786D408DBCD,
        GROUP_NAME,
        "count_rust_select_s_all_s_297a7786d408dbcd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_297a7786d408dbcd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_297a7786d408dbcd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_297a7786d408dbcd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_297a7786d408dbcd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_297a7786d408dbcd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_297a7786d408dbcd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_297a7786d408dbcd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_297a7786d408dbcd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_297a7786d408dbcd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_297a7786d408dbcd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_297a7786d408dbcd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_297a7786d408dbcd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_297a7786d408dbcd)]
    fn rust_297a7786d408dbcd(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_297a7786d408dbcd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_297a7786d408dbcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_297A7786D408DBCD,
        GROUP_NAME,
        "count_rust_select_s_all_s_297a7786d408dbcd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_297a7786d408dbcd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_297a7786d408dbcd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_297a7786d408dbcd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_297a7786d408dbcd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_297a7786d408dbcd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_297a7786d408dbcd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_297a7786d408dbcd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_297a7786d408dbcd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_297a7786d408dbcd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_297a7786d408dbcd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_297a7786d408dbcd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_297a7786d408dbcd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_297a7786d408dbcd)]
    fn reference_297a7786d408dbcd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_297a7786d408dbcd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bf71cfb3521e1fe1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BF71CFB3521E1FE1,
        GROUP_NAME,
        "count_rust_ahttps_w_lovable_app_bf71cfb3521e1fe1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bf71cfb3521e1fe1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bf71cfb3521e1fe1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bf71cfb3521e1fe1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bf71cfb3521e1fe1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bf71cfb3521e1fe1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bf71cfb3521e1fe1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bf71cfb3521e1fe1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bf71cfb3521e1fe1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bf71cfb3521e1fe1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bf71cfb3521e1fe1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bf71cfb3521e1fe1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bf71cfb3521e1fe1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bf71cfb3521e1fe1)]
    fn rust_bf71cfb3521e1fe1(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bf71cfb3521e1fe1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bf71cfb3521e1fe1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BF71CFB3521E1FE1,
        GROUP_NAME,
        "count_rust_ahttps_w_lovable_app_bf71cfb3521e1fe1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bf71cfb3521e1fe1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bf71cfb3521e1fe1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bf71cfb3521e1fe1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bf71cfb3521e1fe1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bf71cfb3521e1fe1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bf71cfb3521e1fe1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bf71cfb3521e1fe1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bf71cfb3521e1fe1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bf71cfb3521e1fe1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bf71cfb3521e1fe1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bf71cfb3521e1fe1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bf71cfb3521e1fe1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bf71cfb3521e1fe1)]
    fn reference_bf71cfb3521e1fe1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bf71cfb3521e1fe1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0ce180890c5e29fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0CE180890C5E29FE,
        GROUP_NAME,
        "count_pcre_ahttps_w_netlify_app_0ce180890c5e29fe"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0ce180890c5e29fe)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0ce180890c5e29fe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0ce180890c5e29fe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0ce180890c5e29fe)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0ce180890c5e29fe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0ce180890c5e29fe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0ce180890c5e29fe)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0ce180890c5e29fe)]
    #[bench::space_run(args = (8usize), setup = setup_native_0ce180890c5e29fe)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0ce180890c5e29fe)]
    #[bench::alternating(args = (10usize), setup = setup_native_0ce180890c5e29fe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0ce180890c5e29fe)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0ce180890c5e29fe)]
    fn native_0ce180890c5e29fe(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0ce180890c5e29fe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0ce180890c5e29fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0CE180890C5E29FE,
        GROUP_NAME,
        "count_rust_ahttps_w_netlify_app_0ce180890c5e29fe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0ce180890c5e29fe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0ce180890c5e29fe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0ce180890c5e29fe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0ce180890c5e29fe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0ce180890c5e29fe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0ce180890c5e29fe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0ce180890c5e29fe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0ce180890c5e29fe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0ce180890c5e29fe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0ce180890c5e29fe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0ce180890c5e29fe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0ce180890c5e29fe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0ce180890c5e29fe)]
    fn rust_0ce180890c5e29fe(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0ce180890c5e29fe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0ce180890c5e29fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0CE180890C5E29FE,
        GROUP_NAME,
        "count_rust_ahttps_w_netlify_app_0ce180890c5e29fe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0ce180890c5e29fe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0ce180890c5e29fe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0ce180890c5e29fe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0ce180890c5e29fe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0ce180890c5e29fe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0ce180890c5e29fe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0ce180890c5e29fe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0ce180890c5e29fe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0ce180890c5e29fe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0ce180890c5e29fe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0ce180890c5e29fe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0ce180890c5e29fe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0ce180890c5e29fe)]
    fn reference_0ce180890c5e29fe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0ce180890c5e29fe"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c4304055ded2f650(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C4304055DED2F650,
        GROUP_NAME,
        "count_pcre_n_s_s_n_c4304055ded2f650"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c4304055ded2f650)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c4304055ded2f650)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c4304055ded2f650)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c4304055ded2f650)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c4304055ded2f650)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c4304055ded2f650)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c4304055ded2f650)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c4304055ded2f650)]
    #[bench::space_run(args = (8usize), setup = setup_native_c4304055ded2f650)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c4304055ded2f650)]
    #[bench::alternating(args = (10usize), setup = setup_native_c4304055ded2f650)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c4304055ded2f650)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c4304055ded2f650)]
    fn native_c4304055ded2f650(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c4304055ded2f650"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c4304055ded2f650(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C4304055DED2F650,
        GROUP_NAME,
        "count_rust_n_s_s_n_c4304055ded2f650"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c4304055ded2f650)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c4304055ded2f650)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c4304055ded2f650)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c4304055ded2f650)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c4304055ded2f650)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c4304055ded2f650)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c4304055ded2f650)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c4304055ded2f650)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c4304055ded2f650)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c4304055ded2f650)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c4304055ded2f650)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c4304055ded2f650)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c4304055ded2f650)]
    fn rust_c4304055ded2f650(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c4304055ded2f650"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c4304055ded2f650(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C4304055DED2F650,
        GROUP_NAME,
        "count_rust_n_s_s_n_c4304055ded2f650"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c4304055ded2f650)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c4304055ded2f650)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c4304055ded2f650)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c4304055ded2f650)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c4304055ded2f650)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c4304055ded2f650)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c4304055ded2f650)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c4304055ded2f650)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c4304055ded2f650)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c4304055ded2f650)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c4304055ded2f650)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c4304055ded2f650)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c4304055ded2f650)]
    fn reference_c4304055ded2f650(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c4304055ded2f650"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3f5a8c46db1cdef5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3F5A8C46DB1CDEF5,
        GROUP_NAME,
        "count_pcre_s_w_1_20_3f5a8c46db1cdef5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3f5a8c46db1cdef5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3f5a8c46db1cdef5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3f5a8c46db1cdef5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3f5a8c46db1cdef5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3f5a8c46db1cdef5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3f5a8c46db1cdef5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3f5a8c46db1cdef5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3f5a8c46db1cdef5)]
    #[bench::space_run(args = (8usize), setup = setup_native_3f5a8c46db1cdef5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3f5a8c46db1cdef5)]
    #[bench::alternating(args = (10usize), setup = setup_native_3f5a8c46db1cdef5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3f5a8c46db1cdef5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3f5a8c46db1cdef5)]
    fn native_3f5a8c46db1cdef5(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3f5a8c46db1cdef5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3f5a8c46db1cdef5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3F5A8C46DB1CDEF5,
        GROUP_NAME,
        "count_rust_s_w_1_20_3f5a8c46db1cdef5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3f5a8c46db1cdef5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3f5a8c46db1cdef5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3f5a8c46db1cdef5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3f5a8c46db1cdef5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3f5a8c46db1cdef5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3f5a8c46db1cdef5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3f5a8c46db1cdef5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3f5a8c46db1cdef5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3f5a8c46db1cdef5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3f5a8c46db1cdef5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3f5a8c46db1cdef5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3f5a8c46db1cdef5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3f5a8c46db1cdef5)]
    fn rust_3f5a8c46db1cdef5(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3f5a8c46db1cdef5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3f5a8c46db1cdef5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3F5A8C46DB1CDEF5,
        GROUP_NAME,
        "count_rust_s_w_1_20_3f5a8c46db1cdef5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3f5a8c46db1cdef5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3f5a8c46db1cdef5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3f5a8c46db1cdef5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3f5a8c46db1cdef5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3f5a8c46db1cdef5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3f5a8c46db1cdef5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3f5a8c46db1cdef5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3f5a8c46db1cdef5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3f5a8c46db1cdef5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3f5a8c46db1cdef5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3f5a8c46db1cdef5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3f5a8c46db1cdef5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3f5a8c46db1cdef5)]
    fn reference_3f5a8c46db1cdef5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3f5a8c46db1cdef5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ce1eb3018bdcb9a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CE1EB3018BDCB9A8,
        GROUP_NAME,
        "count_pcre_s_d_d_d_ce1eb3018bdcb9a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ce1eb3018bdcb9a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ce1eb3018bdcb9a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ce1eb3018bdcb9a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ce1eb3018bdcb9a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ce1eb3018bdcb9a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ce1eb3018bdcb9a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ce1eb3018bdcb9a8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ce1eb3018bdcb9a8)]
    #[bench::space_run(args = (8usize), setup = setup_native_ce1eb3018bdcb9a8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ce1eb3018bdcb9a8)]
    #[bench::alternating(args = (10usize), setup = setup_native_ce1eb3018bdcb9a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ce1eb3018bdcb9a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ce1eb3018bdcb9a8)]
    fn native_ce1eb3018bdcb9a8(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ce1eb3018bdcb9a8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ce1eb3018bdcb9a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CE1EB3018BDCB9A8,
        GROUP_NAME,
        "count_rust_s_d_d_d_ce1eb3018bdcb9a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ce1eb3018bdcb9a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ce1eb3018bdcb9a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ce1eb3018bdcb9a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ce1eb3018bdcb9a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ce1eb3018bdcb9a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ce1eb3018bdcb9a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ce1eb3018bdcb9a8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ce1eb3018bdcb9a8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ce1eb3018bdcb9a8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ce1eb3018bdcb9a8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ce1eb3018bdcb9a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ce1eb3018bdcb9a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ce1eb3018bdcb9a8)]
    fn rust_ce1eb3018bdcb9a8(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ce1eb3018bdcb9a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ce1eb3018bdcb9a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CE1EB3018BDCB9A8,
        GROUP_NAME,
        "count_rust_s_d_d_d_ce1eb3018bdcb9a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ce1eb3018bdcb9a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ce1eb3018bdcb9a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ce1eb3018bdcb9a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ce1eb3018bdcb9a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ce1eb3018bdcb9a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ce1eb3018bdcb9a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ce1eb3018bdcb9a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ce1eb3018bdcb9a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ce1eb3018bdcb9a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ce1eb3018bdcb9a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ce1eb3018bdcb9a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ce1eb3018bdcb9a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ce1eb3018bdcb9a8)]
    fn reference_ce1eb3018bdcb9a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ce1eb3018bdcb9a8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_187069017b86f80f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_187069017B86F80F,
        GROUP_NAME,
        "count_pcre_s_s_a_za_187069017b86f80f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_187069017b86f80f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_187069017b86f80f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_187069017b86f80f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_187069017b86f80f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_187069017b86f80f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_187069017b86f80f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_187069017b86f80f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_187069017b86f80f)]
    #[bench::space_run(args = (8usize), setup = setup_native_187069017b86f80f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_187069017b86f80f)]
    #[bench::alternating(args = (10usize), setup = setup_native_187069017b86f80f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_187069017b86f80f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_187069017b86f80f)]
    fn native_187069017b86f80f(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_187069017b86f80f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_187069017b86f80f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_187069017B86F80F,
        GROUP_NAME,
        "count_rust_s_s_a_za_187069017b86f80f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_187069017b86f80f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_187069017b86f80f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_187069017b86f80f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_187069017b86f80f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_187069017b86f80f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_187069017b86f80f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_187069017b86f80f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_187069017b86f80f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_187069017b86f80f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_187069017b86f80f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_187069017b86f80f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_187069017b86f80f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_187069017b86f80f)]
    fn rust_187069017b86f80f(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_187069017b86f80f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_187069017b86f80f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_187069017B86F80F,
        GROUP_NAME,
        "count_rust_s_s_a_za_187069017b86f80f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_187069017b86f80f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_187069017b86f80f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_187069017b86f80f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_187069017b86f80f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_187069017b86f80f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_187069017b86f80f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_187069017b86f80f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_187069017b86f80f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_187069017b86f80f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_187069017b86f80f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_187069017b86f80f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_187069017b86f80f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_187069017b86f80f)]
    fn reference_187069017b86f80f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_187069017b86f80f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_810f5bb31d6cd229(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_810F5BB31D6CD229, GROUP_NAME, "count_rust_s_s_z_810f5bb31d6cd229")]
    #[bench::empty(args = (0usize), setup = setup_rust_810f5bb31d6cd229)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_810f5bb31d6cd229)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_810f5bb31d6cd229)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_810f5bb31d6cd229)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_810f5bb31d6cd229)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_810f5bb31d6cd229)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_810f5bb31d6cd229)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_810f5bb31d6cd229)]
    #[bench::space_run(args = (8usize), setup = setup_rust_810f5bb31d6cd229)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_810f5bb31d6cd229)]
    #[bench::alternating(args = (10usize), setup = setup_rust_810f5bb31d6cd229)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_810f5bb31d6cd229)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_810f5bb31d6cd229)]
    fn rust_810f5bb31d6cd229(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_810f5bb31d6cd229"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_810f5bb31d6cd229(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_810F5BB31D6CD229,
        GROUP_NAME,
        "count_rust_s_s_z_810f5bb31d6cd229"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_810f5bb31d6cd229)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_810f5bb31d6cd229)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_810f5bb31d6cd229)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_810f5bb31d6cd229)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_810f5bb31d6cd229)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_810f5bb31d6cd229)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_810f5bb31d6cd229)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_810f5bb31d6cd229)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_810f5bb31d6cd229)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_810f5bb31d6cd229)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_810f5bb31d6cd229)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_810f5bb31d6cd229)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_810f5bb31d6cd229)]
    fn reference_810f5bb31d6cd229(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_810f5bb31d6cd229"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bc3baa4ea25d3e15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BC3BAA4EA25D3E15,
        GROUP_NAME,
        "count_pcre_armbian_s_os_d_bc3baa4ea25d3e15"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bc3baa4ea25d3e15)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bc3baa4ea25d3e15)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bc3baa4ea25d3e15)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bc3baa4ea25d3e15)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bc3baa4ea25d3e15)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bc3baa4ea25d3e15)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bc3baa4ea25d3e15)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bc3baa4ea25d3e15)]
    #[bench::space_run(args = (8usize), setup = setup_native_bc3baa4ea25d3e15)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bc3baa4ea25d3e15)]
    #[bench::alternating(args = (10usize), setup = setup_native_bc3baa4ea25d3e15)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bc3baa4ea25d3e15)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bc3baa4ea25d3e15)]
    fn native_bc3baa4ea25d3e15(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bc3baa4ea25d3e15"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bc3baa4ea25d3e15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BC3BAA4EA25D3E15,
        GROUP_NAME,
        "count_rust_armbian_s_os_d_bc3baa4ea25d3e15"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bc3baa4ea25d3e15)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bc3baa4ea25d3e15)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bc3baa4ea25d3e15)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bc3baa4ea25d3e15)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bc3baa4ea25d3e15)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bc3baa4ea25d3e15)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bc3baa4ea25d3e15)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bc3baa4ea25d3e15)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bc3baa4ea25d3e15)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bc3baa4ea25d3e15)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bc3baa4ea25d3e15)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bc3baa4ea25d3e15)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bc3baa4ea25d3e15)]
    fn rust_bc3baa4ea25d3e15(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bc3baa4ea25d3e15"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bc3baa4ea25d3e15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BC3BAA4EA25D3E15,
        GROUP_NAME,
        "count_rust_armbian_s_os_d_bc3baa4ea25d3e15"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bc3baa4ea25d3e15)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bc3baa4ea25d3e15)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bc3baa4ea25d3e15)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bc3baa4ea25d3e15)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bc3baa4ea25d3e15)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bc3baa4ea25d3e15)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bc3baa4ea25d3e15)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bc3baa4ea25d3e15)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bc3baa4ea25d3e15)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bc3baa4ea25d3e15)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bc3baa4ea25d3e15)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bc3baa4ea25d3e15)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bc3baa4ea25d3e15)]
    fn reference_bc3baa4ea25d3e15(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bc3baa4ea25d3e15"
        );
        std::hint::black_box(result)
    }
    fn setup_native_80048c99b9b534b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_80048C99B9B534B4,
        GROUP_NAME,
        "count_pcre_time_level_pid_pid_80048c99b9b534b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_80048c99b9b534b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_80048c99b9b534b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_80048c99b9b534b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_80048c99b9b534b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_80048c99b9b534b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_80048c99b9b534b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_80048c99b9b534b4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_80048c99b9b534b4)]
    #[bench::space_run(args = (8usize), setup = setup_native_80048c99b9b534b4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_80048c99b9b534b4)]
    #[bench::alternating(args = (10usize), setup = setup_native_80048c99b9b534b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_80048c99b9b534b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_80048c99b9b534b4)]
    fn native_80048c99b9b534b4(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_80048c99b9b534b4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_80048c99b9b534b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_80048C99B9B534B4,
        GROUP_NAME,
        "count_rust_time_level_pid_pid_80048c99b9b534b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_80048c99b9b534b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_80048c99b9b534b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_80048c99b9b534b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_80048c99b9b534b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_80048c99b9b534b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_80048c99b9b534b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_80048c99b9b534b4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_80048c99b9b534b4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_80048c99b9b534b4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_80048c99b9b534b4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_80048c99b9b534b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_80048c99b9b534b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_80048c99b9b534b4)]
    fn rust_80048c99b9b534b4(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_80048c99b9b534b4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_80048c99b9b534b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_80048C99B9B534B4,
        GROUP_NAME,
        "count_rust_time_level_pid_pid_80048c99b9b534b4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_80048c99b9b534b4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_80048c99b9b534b4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_80048c99b9b534b4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_80048c99b9b534b4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_80048c99b9b534b4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_80048c99b9b534b4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_80048c99b9b534b4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_80048c99b9b534b4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_80048c99b9b534b4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_80048c99b9b534b4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_80048c99b9b534b4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_80048c99b9b534b4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_80048c99b9b534b4)]
    fn reference_80048c99b9b534b4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_80048c99b9b534b4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1ac3a1a9d6e574a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1AC3A1A9D6E574A4,
        GROUP_NAME,
        "count_pcre_bytes_s_s_d_1ac3a1a9d6e574a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1ac3a1a9d6e574a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1ac3a1a9d6e574a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1ac3a1a9d6e574a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1ac3a1a9d6e574a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1ac3a1a9d6e574a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1ac3a1a9d6e574a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1ac3a1a9d6e574a4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1ac3a1a9d6e574a4)]
    #[bench::space_run(args = (8usize), setup = setup_native_1ac3a1a9d6e574a4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1ac3a1a9d6e574a4)]
    #[bench::alternating(args = (10usize), setup = setup_native_1ac3a1a9d6e574a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1ac3a1a9d6e574a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1ac3a1a9d6e574a4)]
    fn native_1ac3a1a9d6e574a4(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1ac3a1a9d6e574a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1ac3a1a9d6e574a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1AC3A1A9D6E574A4,
        GROUP_NAME,
        "count_rust_bytes_s_s_d_1ac3a1a9d6e574a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1ac3a1a9d6e574a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1ac3a1a9d6e574a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1ac3a1a9d6e574a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1ac3a1a9d6e574a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1ac3a1a9d6e574a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1ac3a1a9d6e574a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1ac3a1a9d6e574a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1ac3a1a9d6e574a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1ac3a1a9d6e574a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1ac3a1a9d6e574a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1ac3a1a9d6e574a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1ac3a1a9d6e574a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1ac3a1a9d6e574a4)]
    fn rust_1ac3a1a9d6e574a4(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1ac3a1a9d6e574a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1ac3a1a9d6e574a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1AC3A1A9D6E574A4,
        GROUP_NAME,
        "count_rust_bytes_s_s_d_1ac3a1a9d6e574a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1ac3a1a9d6e574a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1ac3a1a9d6e574a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1ac3a1a9d6e574a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1ac3a1a9d6e574a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1ac3a1a9d6e574a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1ac3a1a9d6e574a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1ac3a1a9d6e574a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1ac3a1a9d6e574a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1ac3a1a9d6e574a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1ac3a1a9d6e574a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1ac3a1a9d6e574a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1ac3a1a9d6e574a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1ac3a1a9d6e574a4)]
    fn reference_1ac3a1a9d6e574a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1ac3a1a9d6e574a4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ae84307bdb155c5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AE84307BDB155C5F,
        GROUP_NAME,
        "count_pcre_p_leadspaces_s_p_ae84307bdb155c5f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ae84307bdb155c5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ae84307bdb155c5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ae84307bdb155c5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ae84307bdb155c5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ae84307bdb155c5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ae84307bdb155c5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ae84307bdb155c5f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ae84307bdb155c5f)]
    #[bench::space_run(args = (8usize), setup = setup_native_ae84307bdb155c5f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ae84307bdb155c5f)]
    #[bench::alternating(args = (10usize), setup = setup_native_ae84307bdb155c5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ae84307bdb155c5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ae84307bdb155c5f)]
    fn native_ae84307bdb155c5f(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ae84307bdb155c5f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ae84307bdb155c5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AE84307BDB155C5F,
        GROUP_NAME,
        "count_rust_p_leadspaces_s_p_ae84307bdb155c5f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ae84307bdb155c5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ae84307bdb155c5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ae84307bdb155c5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ae84307bdb155c5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ae84307bdb155c5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ae84307bdb155c5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ae84307bdb155c5f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ae84307bdb155c5f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ae84307bdb155c5f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ae84307bdb155c5f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ae84307bdb155c5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ae84307bdb155c5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ae84307bdb155c5f)]
    fn rust_ae84307bdb155c5f(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ae84307bdb155c5f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ae84307bdb155c5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AE84307BDB155C5F,
        GROUP_NAME,
        "count_rust_p_leadspaces_s_p_ae84307bdb155c5f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ae84307bdb155c5f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ae84307bdb155c5f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ae84307bdb155c5f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ae84307bdb155c5f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ae84307bdb155c5f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ae84307bdb155c5f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ae84307bdb155c5f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ae84307bdb155c5f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ae84307bdb155c5f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ae84307bdb155c5f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ae84307bdb155c5f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ae84307bdb155c5f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ae84307bdb155c5f)]
    fn reference_ae84307bdb155c5f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ae84307bdb155c5f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1a4327e0001d86bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1A4327E0001D86BB,
        GROUP_NAME,
        "count_pcre_gcc_d_1a4327e0001d86bb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1a4327e0001d86bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1a4327e0001d86bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1a4327e0001d86bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1a4327e0001d86bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1a4327e0001d86bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1a4327e0001d86bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1a4327e0001d86bb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1a4327e0001d86bb)]
    #[bench::space_run(args = (8usize), setup = setup_native_1a4327e0001d86bb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1a4327e0001d86bb)]
    #[bench::alternating(args = (10usize), setup = setup_native_1a4327e0001d86bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1a4327e0001d86bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1a4327e0001d86bb)]
    fn native_1a4327e0001d86bb(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1a4327e0001d86bb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1a4327e0001d86bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1A4327E0001D86BB, GROUP_NAME, "count_rust_gcc_d_1a4327e0001d86bb")]
    #[bench::empty(args = (0usize), setup = setup_rust_1a4327e0001d86bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1a4327e0001d86bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1a4327e0001d86bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1a4327e0001d86bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1a4327e0001d86bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1a4327e0001d86bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1a4327e0001d86bb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1a4327e0001d86bb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1a4327e0001d86bb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1a4327e0001d86bb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1a4327e0001d86bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1a4327e0001d86bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1a4327e0001d86bb)]
    fn rust_1a4327e0001d86bb(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1a4327e0001d86bb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1a4327e0001d86bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1A4327E0001D86BB,
        GROUP_NAME,
        "count_rust_gcc_d_1a4327e0001d86bb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1a4327e0001d86bb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1a4327e0001d86bb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1a4327e0001d86bb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1a4327e0001d86bb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1a4327e0001d86bb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1a4327e0001d86bb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1a4327e0001d86bb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1a4327e0001d86bb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1a4327e0001d86bb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1a4327e0001d86bb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1a4327e0001d86bb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1a4327e0001d86bb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1a4327e0001d86bb)]
    fn reference_1a4327e0001d86bb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1a4327e0001d86bb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e16a641170ca2fb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E16A641170CA2FB3,
        GROUP_NAME,
        "count_pcre_llvm_d_e16a641170ca2fb3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e16a641170ca2fb3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e16a641170ca2fb3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e16a641170ca2fb3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e16a641170ca2fb3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e16a641170ca2fb3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e16a641170ca2fb3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e16a641170ca2fb3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e16a641170ca2fb3)]
    #[bench::space_run(args = (8usize), setup = setup_native_e16a641170ca2fb3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e16a641170ca2fb3)]
    #[bench::alternating(args = (10usize), setup = setup_native_e16a641170ca2fb3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e16a641170ca2fb3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e16a641170ca2fb3)]
    fn native_e16a641170ca2fb3(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e16a641170ca2fb3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e16a641170ca2fb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E16A641170CA2FB3,
        GROUP_NAME,
        "count_rust_llvm_d_e16a641170ca2fb3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e16a641170ca2fb3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e16a641170ca2fb3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e16a641170ca2fb3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e16a641170ca2fb3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e16a641170ca2fb3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e16a641170ca2fb3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e16a641170ca2fb3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e16a641170ca2fb3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e16a641170ca2fb3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e16a641170ca2fb3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e16a641170ca2fb3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e16a641170ca2fb3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e16a641170ca2fb3)]
    fn rust_e16a641170ca2fb3(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e16a641170ca2fb3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e16a641170ca2fb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E16A641170CA2FB3,
        GROUP_NAME,
        "count_rust_llvm_d_e16a641170ca2fb3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e16a641170ca2fb3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e16a641170ca2fb3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e16a641170ca2fb3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e16a641170ca2fb3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e16a641170ca2fb3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e16a641170ca2fb3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e16a641170ca2fb3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e16a641170ca2fb3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e16a641170ca2fb3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e16a641170ca2fb3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e16a641170ca2fb3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e16a641170ca2fb3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e16a641170ca2fb3)]
    fn reference_e16a641170ca2fb3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e16a641170ca2fb3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_30b5eeff98ba9ba3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_30B5EEFF98BA9BA3,
        GROUP_NAME,
        "count_pcre_0_0_0_0_30b5eeff98ba9ba3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_30b5eeff98ba9ba3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_30b5eeff98ba9ba3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_30b5eeff98ba9ba3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_30b5eeff98ba9ba3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_30b5eeff98ba9ba3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_30b5eeff98ba9ba3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_30b5eeff98ba9ba3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_30b5eeff98ba9ba3)]
    #[bench::space_run(args = (8usize), setup = setup_native_30b5eeff98ba9ba3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_30b5eeff98ba9ba3)]
    #[bench::alternating(args = (10usize), setup = setup_native_30b5eeff98ba9ba3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_30b5eeff98ba9ba3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_30b5eeff98ba9ba3)]
    fn native_30b5eeff98ba9ba3(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_30b5eeff98ba9ba3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_30b5eeff98ba9ba3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_30B5EEFF98BA9BA3,
        GROUP_NAME,
        "count_rust_0_0_0_0_30b5eeff98ba9ba3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_30b5eeff98ba9ba3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_30b5eeff98ba9ba3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_30b5eeff98ba9ba3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_30b5eeff98ba9ba3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_30b5eeff98ba9ba3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_30b5eeff98ba9ba3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_30b5eeff98ba9ba3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_30b5eeff98ba9ba3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_30b5eeff98ba9ba3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_30b5eeff98ba9ba3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_30b5eeff98ba9ba3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_30b5eeff98ba9ba3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_30b5eeff98ba9ba3)]
    fn rust_30b5eeff98ba9ba3(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_30b5eeff98ba9ba3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_30b5eeff98ba9ba3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_30B5EEFF98BA9BA3,
        GROUP_NAME,
        "count_rust_0_0_0_0_30b5eeff98ba9ba3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_30b5eeff98ba9ba3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_30b5eeff98ba9ba3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_30b5eeff98ba9ba3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_30b5eeff98ba9ba3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_30b5eeff98ba9ba3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_30b5eeff98ba9ba3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_30b5eeff98ba9ba3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_30b5eeff98ba9ba3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_30b5eeff98ba9ba3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_30b5eeff98ba9ba3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_30b5eeff98ba9ba3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_30b5eeff98ba9ba3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_30b5eeff98ba9ba3)]
    fn reference_30b5eeff98ba9ba3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_30b5eeff98ba9ba3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1da286acb3229057(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1DA286ACB3229057,
        GROUP_NAME,
        "count_pcre_isysroot_1da286acb3229057"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1da286acb3229057)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1da286acb3229057)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1da286acb3229057)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1da286acb3229057)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1da286acb3229057)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1da286acb3229057)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1da286acb3229057)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1da286acb3229057)]
    #[bench::space_run(args = (8usize), setup = setup_native_1da286acb3229057)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1da286acb3229057)]
    #[bench::alternating(args = (10usize), setup = setup_native_1da286acb3229057)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1da286acb3229057)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1da286acb3229057)]
    fn native_1da286acb3229057(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1da286acb3229057"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1da286acb3229057(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1DA286ACB3229057,
        GROUP_NAME,
        "count_rust_isysroot_1da286acb3229057"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1da286acb3229057)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1da286acb3229057)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1da286acb3229057)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1da286acb3229057)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1da286acb3229057)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1da286acb3229057)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1da286acb3229057)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1da286acb3229057)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1da286acb3229057)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1da286acb3229057)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1da286acb3229057)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1da286acb3229057)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1da286acb3229057)]
    fn rust_1da286acb3229057(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1da286acb3229057"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1da286acb3229057(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1DA286ACB3229057,
        GROUP_NAME,
        "count_rust_isysroot_1da286acb3229057"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1da286acb3229057)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1da286acb3229057)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1da286acb3229057)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1da286acb3229057)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1da286acb3229057)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1da286acb3229057)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1da286acb3229057)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1da286acb3229057)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1da286acb3229057)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1da286acb3229057)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1da286acb3229057)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1da286acb3229057)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1da286acb3229057)]
    fn reference_1da286acb3229057(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1da286acb3229057"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d7305dd0825ca4e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D7305DD0825CA4E3,
        GROUP_NAME,
        "count_pcre_sysroot_d7305dd0825ca4e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d7305dd0825ca4e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d7305dd0825ca4e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d7305dd0825ca4e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d7305dd0825ca4e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d7305dd0825ca4e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d7305dd0825ca4e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d7305dd0825ca4e3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d7305dd0825ca4e3)]
    #[bench::space_run(args = (8usize), setup = setup_native_d7305dd0825ca4e3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d7305dd0825ca4e3)]
    #[bench::alternating(args = (10usize), setup = setup_native_d7305dd0825ca4e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d7305dd0825ca4e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d7305dd0825ca4e3)]
    fn native_d7305dd0825ca4e3(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d7305dd0825ca4e3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d7305dd0825ca4e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D7305DD0825CA4E3,
        GROUP_NAME,
        "count_rust_sysroot_d7305dd0825ca4e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d7305dd0825ca4e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d7305dd0825ca4e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d7305dd0825ca4e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d7305dd0825ca4e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d7305dd0825ca4e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d7305dd0825ca4e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d7305dd0825ca4e3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d7305dd0825ca4e3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d7305dd0825ca4e3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d7305dd0825ca4e3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d7305dd0825ca4e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d7305dd0825ca4e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d7305dd0825ca4e3)]
    fn rust_d7305dd0825ca4e3(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d7305dd0825ca4e3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d7305dd0825ca4e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D7305DD0825CA4E3,
        GROUP_NAME,
        "count_rust_sysroot_d7305dd0825ca4e3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d7305dd0825ca4e3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d7305dd0825ca4e3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d7305dd0825ca4e3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d7305dd0825ca4e3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d7305dd0825ca4e3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d7305dd0825ca4e3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d7305dd0825ca4e3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d7305dd0825ca4e3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d7305dd0825ca4e3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d7305dd0825ca4e3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d7305dd0825ca4e3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d7305dd0825ca4e3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d7305dd0825ca4e3)]
    fn reference_d7305dd0825ca4e3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d7305dd0825ca4e3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fbf30141afe6345e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FBF30141AFE6345E,
        GROUP_NAME,
        "count_rust_ahttps_registry_npmjs_org_fbf30141afe6345e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fbf30141afe6345e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fbf30141afe6345e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fbf30141afe6345e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fbf30141afe6345e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fbf30141afe6345e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fbf30141afe6345e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fbf30141afe6345e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fbf30141afe6345e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fbf30141afe6345e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fbf30141afe6345e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fbf30141afe6345e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fbf30141afe6345e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fbf30141afe6345e)]
    fn rust_fbf30141afe6345e(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fbf30141afe6345e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fbf30141afe6345e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FBF30141AFE6345E,
        GROUP_NAME,
        "count_rust_ahttps_registry_npmjs_org_fbf30141afe6345e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fbf30141afe6345e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fbf30141afe6345e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fbf30141afe6345e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fbf30141afe6345e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fbf30141afe6345e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fbf30141afe6345e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fbf30141afe6345e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fbf30141afe6345e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fbf30141afe6345e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fbf30141afe6345e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fbf30141afe6345e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fbf30141afe6345e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fbf30141afe6345e)]
    fn reference_fbf30141afe6345e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fbf30141afe6345e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a155773aa5adfc4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A155773AA5ADFC4F,
        GROUP_NAME,
        "count_pcre_d_0_0_s_a155773aa5adfc4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a155773aa5adfc4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a155773aa5adfc4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a155773aa5adfc4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a155773aa5adfc4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a155773aa5adfc4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a155773aa5adfc4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a155773aa5adfc4f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a155773aa5adfc4f)]
    #[bench::space_run(args = (8usize), setup = setup_native_a155773aa5adfc4f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a155773aa5adfc4f)]
    #[bench::alternating(args = (10usize), setup = setup_native_a155773aa5adfc4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a155773aa5adfc4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a155773aa5adfc4f)]
    fn native_a155773aa5adfc4f(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a155773aa5adfc4f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a155773aa5adfc4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A155773AA5ADFC4F,
        GROUP_NAME,
        "count_rust_d_0_0_s_a155773aa5adfc4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a155773aa5adfc4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a155773aa5adfc4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a155773aa5adfc4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a155773aa5adfc4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a155773aa5adfc4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a155773aa5adfc4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a155773aa5adfc4f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a155773aa5adfc4f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a155773aa5adfc4f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a155773aa5adfc4f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a155773aa5adfc4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a155773aa5adfc4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a155773aa5adfc4f)]
    fn rust_a155773aa5adfc4f(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a155773aa5adfc4f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a155773aa5adfc4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A155773AA5ADFC4F,
        GROUP_NAME,
        "count_rust_d_0_0_s_a155773aa5adfc4f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a155773aa5adfc4f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a155773aa5adfc4f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a155773aa5adfc4f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a155773aa5adfc4f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a155773aa5adfc4f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a155773aa5adfc4f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a155773aa5adfc4f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a155773aa5adfc4f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a155773aa5adfc4f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a155773aa5adfc4f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a155773aa5adfc4f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a155773aa5adfc4f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a155773aa5adfc4f)]
    fn reference_a155773aa5adfc4f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a155773aa5adfc4f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9b073a2bca3aca75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9B073A2BCA3ACA75, GROUP_NAME, "count_rust_s_z_9b073a2bca3aca75")]
    #[bench::empty(args = (0usize), setup = setup_rust_9b073a2bca3aca75)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9b073a2bca3aca75)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9b073a2bca3aca75)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9b073a2bca3aca75)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9b073a2bca3aca75)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9b073a2bca3aca75)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9b073a2bca3aca75)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9b073a2bca3aca75)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9b073a2bca3aca75)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9b073a2bca3aca75)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9b073a2bca3aca75)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9b073a2bca3aca75)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9b073a2bca3aca75)]
    fn rust_9b073a2bca3aca75(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9b073a2bca3aca75"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9b073a2bca3aca75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9B073A2BCA3ACA75,
        GROUP_NAME,
        "count_rust_s_z_9b073a2bca3aca75"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9b073a2bca3aca75)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9b073a2bca3aca75)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9b073a2bca3aca75)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9b073a2bca3aca75)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9b073a2bca3aca75)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9b073a2bca3aca75)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9b073a2bca3aca75)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9b073a2bca3aca75)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9b073a2bca3aca75)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9b073a2bca3aca75)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9b073a2bca3aca75)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9b073a2bca3aca75)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9b073a2bca3aca75)]
    fn reference_9b073a2bca3aca75(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9b073a2bca3aca75"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_63d27201af40c755(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_63D27201AF40C755,
        GROUP_NAME,
        "count_rust_ahttps_a_za_z0_63d27201af40c755"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_63d27201af40c755)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_63d27201af40c755)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_63d27201af40c755)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_63d27201af40c755)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_63d27201af40c755)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_63d27201af40c755)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_63d27201af40c755)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_63d27201af40c755)]
    #[bench::space_run(args = (8usize), setup = setup_rust_63d27201af40c755)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_63d27201af40c755)]
    #[bench::alternating(args = (10usize), setup = setup_rust_63d27201af40c755)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_63d27201af40c755)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_63d27201af40c755)]
    fn rust_63d27201af40c755(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_63d27201af40c755"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_63d27201af40c755(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_63D27201AF40C755,
        GROUP_NAME,
        "count_rust_ahttps_a_za_z0_63d27201af40c755"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_63d27201af40c755)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_63d27201af40c755)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_63d27201af40c755)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_63d27201af40c755)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_63d27201af40c755)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_63d27201af40c755)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_63d27201af40c755)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_63d27201af40c755)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_63d27201af40c755)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_63d27201af40c755)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_63d27201af40c755)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_63d27201af40c755)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_63d27201af40c755)]
    fn reference_63d27201af40c755(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_63d27201af40c755"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5d0c995a193de679(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5D0C995A193DE679,
        GROUP_NAME,
        "count_rust_http_archive_org_5d0c995a193de679"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5d0c995a193de679)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5d0c995a193de679)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5d0c995a193de679)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5d0c995a193de679)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5d0c995a193de679)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5d0c995a193de679)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5d0c995a193de679)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5d0c995a193de679)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5d0c995a193de679)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5d0c995a193de679)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5d0c995a193de679)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5d0c995a193de679)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5d0c995a193de679)]
    fn rust_5d0c995a193de679(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5d0c995a193de679"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5d0c995a193de679(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5D0C995A193DE679,
        GROUP_NAME,
        "count_rust_http_archive_org_5d0c995a193de679"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5d0c995a193de679)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5d0c995a193de679)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5d0c995a193de679)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5d0c995a193de679)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5d0c995a193de679)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5d0c995a193de679)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5d0c995a193de679)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5d0c995a193de679)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5d0c995a193de679)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5d0c995a193de679)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5d0c995a193de679)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5d0c995a193de679)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5d0c995a193de679)]
    fn reference_5d0c995a193de679(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5d0c995a193de679"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7aff82771d0b8a82(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7AFF82771D0B8A82,
        GROUP_NAME,
        "count_rust_http_mirrorservice_org_7aff82771d0b8a82"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7aff82771d0b8a82)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7aff82771d0b8a82)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7aff82771d0b8a82)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7aff82771d0b8a82)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7aff82771d0b8a82)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7aff82771d0b8a82)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7aff82771d0b8a82)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7aff82771d0b8a82)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7aff82771d0b8a82)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7aff82771d0b8a82)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7aff82771d0b8a82)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7aff82771d0b8a82)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7aff82771d0b8a82)]
    fn rust_7aff82771d0b8a82(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7aff82771d0b8a82"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7aff82771d0b8a82(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7AFF82771D0B8A82,
        GROUP_NAME,
        "count_rust_http_mirrorservice_org_7aff82771d0b8a82"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7aff82771d0b8a82)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7aff82771d0b8a82)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7aff82771d0b8a82)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7aff82771d0b8a82)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7aff82771d0b8a82)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7aff82771d0b8a82)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7aff82771d0b8a82)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7aff82771d0b8a82)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7aff82771d0b8a82)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7aff82771d0b8a82)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7aff82771d0b8a82)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7aff82771d0b8a82)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7aff82771d0b8a82)]
    fn reference_7aff82771d0b8a82(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7aff82771d0b8a82"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_92fc46760b4054b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_92FC46760B4054B0,
        GROUP_NAME,
        "count_rust_http_apache_org_92fc46760b4054b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_92fc46760b4054b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_92fc46760b4054b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_92fc46760b4054b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_92fc46760b4054b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_92fc46760b4054b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_92fc46760b4054b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_92fc46760b4054b0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_92fc46760b4054b0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_92fc46760b4054b0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_92fc46760b4054b0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_92fc46760b4054b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_92fc46760b4054b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_92fc46760b4054b0)]
    fn rust_92fc46760b4054b0(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_92fc46760b4054b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_92fc46760b4054b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_92FC46760B4054B0,
        GROUP_NAME,
        "count_rust_http_apache_org_92fc46760b4054b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_92fc46760b4054b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_92fc46760b4054b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_92fc46760b4054b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_92fc46760b4054b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_92fc46760b4054b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_92fc46760b4054b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_92fc46760b4054b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_92fc46760b4054b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_92fc46760b4054b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_92fc46760b4054b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_92fc46760b4054b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_92fc46760b4054b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_92fc46760b4054b0)]
    fn reference_92fc46760b4054b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_92fc46760b4054b0"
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
                criterion::BenchmarkId::new(NATIVE_B99750E97A1DD36C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b99750e97a1dd36c(regime);
                    bencher.iter(|| native_b99750e97a1dd36c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B99750E97A1DD36C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b99750e97a1dd36c(regime);
                    bencher.iter(|| rust_b99750e97a1dd36c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B99750E97A1DD36C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b99750e97a1dd36c(regime);
                    bencher.iter(|| reference_b99750e97a1dd36c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3A53571F99F38CCD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3a53571f99f38ccd(regime);
                    bencher.iter(|| native_3a53571f99f38ccd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3A53571F99F38CCD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3a53571f99f38ccd(regime);
                    bencher.iter(|| rust_3a53571f99f38ccd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3A53571F99F38CCD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3a53571f99f38ccd(regime);
                    bencher.iter(|| reference_3a53571f99f38ccd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EDF0459BAF0D498C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_edf0459baf0d498c(regime);
                    bencher.iter(|| rust_edf0459baf0d498c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EDF0459BAF0D498C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_edf0459baf0d498c(regime);
                    bencher.iter(|| reference_edf0459baf0d498c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_85415F49CDD3F53B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_85415f49cdd3f53b(regime);
                    bencher.iter(|| rust_85415f49cdd3f53b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_85415F49CDD3F53B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_85415f49cdd3f53b(regime);
                    bencher.iter(|| reference_85415f49cdd3f53b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CB7CD8788576529F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cb7cd8788576529f(regime);
                    bencher.iter(|| native_cb7cd8788576529f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CB7CD8788576529F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cb7cd8788576529f(regime);
                    bencher.iter(|| rust_cb7cd8788576529f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CB7CD8788576529F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cb7cd8788576529f(regime);
                    bencher.iter(|| reference_cb7cd8788576529f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A007E2D60A4F26DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a007e2d60a4f26db(regime);
                    bencher.iter(|| native_a007e2d60a4f26db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A007E2D60A4F26DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a007e2d60a4f26db(regime);
                    bencher.iter(|| rust_a007e2d60a4f26db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A007E2D60A4F26DB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a007e2d60a4f26db(regime);
                    bencher.iter(|| reference_a007e2d60a4f26db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C509BD63A7B25B97.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c509bd63a7b25b97(regime);
                    bencher.iter(|| native_c509bd63a7b25b97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C509BD63A7B25B97.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c509bd63a7b25b97(regime);
                    bencher.iter(|| rust_c509bd63a7b25b97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C509BD63A7B25B97.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c509bd63a7b25b97(regime);
                    bencher.iter(|| reference_c509bd63a7b25b97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E864451130C741E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e864451130c741e7(regime);
                    bencher.iter(|| rust_e864451130c741e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E864451130C741E7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e864451130c741e7(regime);
                    bencher.iter(|| reference_e864451130c741e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_297A7786D408DBCD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_297a7786d408dbcd(regime);
                    bencher.iter(|| native_297a7786d408dbcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_297A7786D408DBCD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_297a7786d408dbcd(regime);
                    bencher.iter(|| rust_297a7786d408dbcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_297A7786D408DBCD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_297a7786d408dbcd(regime);
                    bencher.iter(|| reference_297a7786d408dbcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BF71CFB3521E1FE1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bf71cfb3521e1fe1(regime);
                    bencher.iter(|| rust_bf71cfb3521e1fe1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BF71CFB3521E1FE1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bf71cfb3521e1fe1(regime);
                    bencher.iter(|| reference_bf71cfb3521e1fe1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0CE180890C5E29FE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0ce180890c5e29fe(regime);
                    bencher.iter(|| native_0ce180890c5e29fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0CE180890C5E29FE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0ce180890c5e29fe(regime);
                    bencher.iter(|| rust_0ce180890c5e29fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0CE180890C5E29FE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0ce180890c5e29fe(regime);
                    bencher.iter(|| reference_0ce180890c5e29fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C4304055DED2F650.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c4304055ded2f650(regime);
                    bencher.iter(|| native_c4304055ded2f650(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C4304055DED2F650.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c4304055ded2f650(regime);
                    bencher.iter(|| rust_c4304055ded2f650(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C4304055DED2F650.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c4304055ded2f650(regime);
                    bencher.iter(|| reference_c4304055ded2f650(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3F5A8C46DB1CDEF5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3f5a8c46db1cdef5(regime);
                    bencher.iter(|| native_3f5a8c46db1cdef5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3F5A8C46DB1CDEF5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3f5a8c46db1cdef5(regime);
                    bencher.iter(|| rust_3f5a8c46db1cdef5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3F5A8C46DB1CDEF5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3f5a8c46db1cdef5(regime);
                    bencher.iter(|| reference_3f5a8c46db1cdef5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CE1EB3018BDCB9A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ce1eb3018bdcb9a8(regime);
                    bencher.iter(|| native_ce1eb3018bdcb9a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CE1EB3018BDCB9A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ce1eb3018bdcb9a8(regime);
                    bencher.iter(|| rust_ce1eb3018bdcb9a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CE1EB3018BDCB9A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ce1eb3018bdcb9a8(regime);
                    bencher.iter(|| reference_ce1eb3018bdcb9a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_187069017B86F80F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_187069017b86f80f(regime);
                    bencher.iter(|| native_187069017b86f80f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_187069017B86F80F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_187069017b86f80f(regime);
                    bencher.iter(|| rust_187069017b86f80f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_187069017B86F80F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_187069017b86f80f(regime);
                    bencher.iter(|| reference_187069017b86f80f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_810F5BB31D6CD229.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_810f5bb31d6cd229(regime);
                    bencher.iter(|| rust_810f5bb31d6cd229(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_810F5BB31D6CD229.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_810f5bb31d6cd229(regime);
                    bencher.iter(|| reference_810f5bb31d6cd229(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BC3BAA4EA25D3E15.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bc3baa4ea25d3e15(regime);
                    bencher.iter(|| native_bc3baa4ea25d3e15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BC3BAA4EA25D3E15.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bc3baa4ea25d3e15(regime);
                    bencher.iter(|| rust_bc3baa4ea25d3e15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BC3BAA4EA25D3E15.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bc3baa4ea25d3e15(regime);
                    bencher.iter(|| reference_bc3baa4ea25d3e15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_80048C99B9B534B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_80048c99b9b534b4(regime);
                    bencher.iter(|| native_80048c99b9b534b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_80048C99B9B534B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_80048c99b9b534b4(regime);
                    bencher.iter(|| rust_80048c99b9b534b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_80048C99B9B534B4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_80048c99b9b534b4(regime);
                    bencher.iter(|| reference_80048c99b9b534b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1AC3A1A9D6E574A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1ac3a1a9d6e574a4(regime);
                    bencher.iter(|| native_1ac3a1a9d6e574a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1AC3A1A9D6E574A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1ac3a1a9d6e574a4(regime);
                    bencher.iter(|| rust_1ac3a1a9d6e574a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1AC3A1A9D6E574A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1ac3a1a9d6e574a4(regime);
                    bencher.iter(|| reference_1ac3a1a9d6e574a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AE84307BDB155C5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ae84307bdb155c5f(regime);
                    bencher.iter(|| native_ae84307bdb155c5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AE84307BDB155C5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ae84307bdb155c5f(regime);
                    bencher.iter(|| rust_ae84307bdb155c5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AE84307BDB155C5F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ae84307bdb155c5f(regime);
                    bencher.iter(|| reference_ae84307bdb155c5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1A4327E0001D86BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1a4327e0001d86bb(regime);
                    bencher.iter(|| native_1a4327e0001d86bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1A4327E0001D86BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1a4327e0001d86bb(regime);
                    bencher.iter(|| rust_1a4327e0001d86bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1A4327E0001D86BB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1a4327e0001d86bb(regime);
                    bencher.iter(|| reference_1a4327e0001d86bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E16A641170CA2FB3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e16a641170ca2fb3(regime);
                    bencher.iter(|| native_e16a641170ca2fb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E16A641170CA2FB3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e16a641170ca2fb3(regime);
                    bencher.iter(|| rust_e16a641170ca2fb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E16A641170CA2FB3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e16a641170ca2fb3(regime);
                    bencher.iter(|| reference_e16a641170ca2fb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_30B5EEFF98BA9BA3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_30b5eeff98ba9ba3(regime);
                    bencher.iter(|| native_30b5eeff98ba9ba3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_30B5EEFF98BA9BA3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_30b5eeff98ba9ba3(regime);
                    bencher.iter(|| rust_30b5eeff98ba9ba3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_30B5EEFF98BA9BA3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_30b5eeff98ba9ba3(regime);
                    bencher.iter(|| reference_30b5eeff98ba9ba3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1DA286ACB3229057.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1da286acb3229057(regime);
                    bencher.iter(|| native_1da286acb3229057(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1DA286ACB3229057.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1da286acb3229057(regime);
                    bencher.iter(|| rust_1da286acb3229057(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1DA286ACB3229057.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1da286acb3229057(regime);
                    bencher.iter(|| reference_1da286acb3229057(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D7305DD0825CA4E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d7305dd0825ca4e3(regime);
                    bencher.iter(|| native_d7305dd0825ca4e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D7305DD0825CA4E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d7305dd0825ca4e3(regime);
                    bencher.iter(|| rust_d7305dd0825ca4e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D7305DD0825CA4E3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d7305dd0825ca4e3(regime);
                    bencher.iter(|| reference_d7305dd0825ca4e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FBF30141AFE6345E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fbf30141afe6345e(regime);
                    bencher.iter(|| rust_fbf30141afe6345e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FBF30141AFE6345E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fbf30141afe6345e(regime);
                    bencher.iter(|| reference_fbf30141afe6345e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A155773AA5ADFC4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a155773aa5adfc4f(regime);
                    bencher.iter(|| native_a155773aa5adfc4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A155773AA5ADFC4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a155773aa5adfc4f(regime);
                    bencher.iter(|| rust_a155773aa5adfc4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A155773AA5ADFC4F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a155773aa5adfc4f(regime);
                    bencher.iter(|| reference_a155773aa5adfc4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9B073A2BCA3ACA75.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9b073a2bca3aca75(regime);
                    bencher.iter(|| rust_9b073a2bca3aca75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9B073A2BCA3ACA75.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9b073a2bca3aca75(regime);
                    bencher.iter(|| reference_9b073a2bca3aca75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_63D27201AF40C755.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_63d27201af40c755(regime);
                    bencher.iter(|| rust_63d27201af40c755(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_63D27201AF40C755.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_63d27201af40c755(regime);
                    bencher.iter(|| reference_63d27201af40c755(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5D0C995A193DE679.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5d0c995a193de679(regime);
                    bencher.iter(|| rust_5d0c995a193de679(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5D0C995A193DE679.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5d0c995a193de679(regime);
                    bencher.iter(|| reference_5d0c995a193de679(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7AFF82771D0B8A82.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7aff82771d0b8a82(regime);
                    bencher.iter(|| rust_7aff82771d0b8a82(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7AFF82771D0B8A82.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7aff82771d0b8a82(regime);
                    bencher.iter(|| reference_7aff82771d0b8a82(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_92FC46760B4054B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_92fc46760b4054b0(regime);
                    bencher.iter(|| rust_92fc46760b4054b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_92FC46760B4054B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_92fc46760b4054b0(regime);
                    bencher.iter(|| reference_92fc46760b4054b0(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_B99750E97A1DD36C , RUST_B99750E97A1DD36C , REFERENCE_B99750E97A1DD36C , NATIVE_3A53571F99F38CCD , RUST_3A53571F99F38CCD , REFERENCE_3A53571F99F38CCD , RUST_EDF0459BAF0D498C , REFERENCE_EDF0459BAF0D498C , RUST_85415F49CDD3F53B , REFERENCE_85415F49CDD3F53B , NATIVE_CB7CD8788576529F , RUST_CB7CD8788576529F , REFERENCE_CB7CD8788576529F , NATIVE_A007E2D60A4F26DB , RUST_A007E2D60A4F26DB , REFERENCE_A007E2D60A4F26DB , NATIVE_C509BD63A7B25B97 , RUST_C509BD63A7B25B97 , REFERENCE_C509BD63A7B25B97 , RUST_E864451130C741E7 , REFERENCE_E864451130C741E7 , NATIVE_297A7786D408DBCD , RUST_297A7786D408DBCD , REFERENCE_297A7786D408DBCD , RUST_BF71CFB3521E1FE1 , REFERENCE_BF71CFB3521E1FE1 , NATIVE_0CE180890C5E29FE , RUST_0CE180890C5E29FE , REFERENCE_0CE180890C5E29FE , NATIVE_C4304055DED2F650 , RUST_C4304055DED2F650 , REFERENCE_C4304055DED2F650 , NATIVE_3F5A8C46DB1CDEF5 , RUST_3F5A8C46DB1CDEF5 , REFERENCE_3F5A8C46DB1CDEF5 , NATIVE_CE1EB3018BDCB9A8 , RUST_CE1EB3018BDCB9A8 , REFERENCE_CE1EB3018BDCB9A8 , NATIVE_187069017B86F80F , RUST_187069017B86F80F , REFERENCE_187069017B86F80F , RUST_810F5BB31D6CD229 , REFERENCE_810F5BB31D6CD229 , NATIVE_BC3BAA4EA25D3E15 , RUST_BC3BAA4EA25D3E15 , REFERENCE_BC3BAA4EA25D3E15 , NATIVE_80048C99B9B534B4 , RUST_80048C99B9B534B4 , REFERENCE_80048C99B9B534B4 , NATIVE_1AC3A1A9D6E574A4 , RUST_1AC3A1A9D6E574A4 , REFERENCE_1AC3A1A9D6E574A4 , NATIVE_AE84307BDB155C5F , RUST_AE84307BDB155C5F , REFERENCE_AE84307BDB155C5F , NATIVE_1A4327E0001D86BB , RUST_1A4327E0001D86BB , REFERENCE_1A4327E0001D86BB , NATIVE_E16A641170CA2FB3 , RUST_E16A641170CA2FB3 , REFERENCE_E16A641170CA2FB3 , NATIVE_30B5EEFF98BA9BA3 , RUST_30B5EEFF98BA9BA3 , REFERENCE_30B5EEFF98BA9BA3 , NATIVE_1DA286ACB3229057 , RUST_1DA286ACB3229057 , REFERENCE_1DA286ACB3229057 , NATIVE_D7305DD0825CA4E3 , RUST_D7305DD0825CA4E3 , REFERENCE_D7305DD0825CA4E3 , RUST_FBF30141AFE6345E , REFERENCE_FBF30141AFE6345E , NATIVE_A155773AA5ADFC4F , RUST_A155773AA5ADFC4F , REFERENCE_A155773AA5ADFC4F , RUST_9B073A2BCA3ACA75 , REFERENCE_9B073A2BCA3ACA75 , RUST_63D27201AF40C755 , REFERENCE_63D27201AF40C755 , RUST_5D0C995A193DE679 , REFERENCE_5D0C995A193DE679 , RUST_7AFF82771D0B8A82 , REFERENCE_7AFF82771D0B8A82 , RUST_92FC46760B4054B0 , REFERENCE_92FC46760B4054B0] , } , } ,);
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
