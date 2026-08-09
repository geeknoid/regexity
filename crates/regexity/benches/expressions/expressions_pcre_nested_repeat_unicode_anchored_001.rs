//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_nested_repeat_unicode_anchored_001";
regexity::regex!(
    Native0,
    "^([5-9]+)\\.(\\d{1,2})\\.(\\d{1,2})(-([a-z0-9]+))?$",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "^([5-9]+)\\.(\\d{1,2})\\.(\\d{1,2})(-([a-z0-9]+))?$",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^([[:alnum:]]+)=\"?([^\"]*)\"?+", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^([[:alnum:]]+)=\"?([^\"]*)\"?+", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^(\\w+)\\s*(?:\\((.*)\\))?$", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^(\\w+)\\s*(?:\\((.*)\\))?$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^(?<type>\\S+)(\\s+\\$(?<name>\\w+))?(?<comment>.*)",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "^(?<type>\\S+)(\\s+\\$(?<name>\\w+))?(?<comment>.*)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^([-\\w]+)(:([-\\w]+))?$", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^([-\\w]+)(:([-\\w]+))?$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^([^:]+)(:(\\w*))?(:(.*))?$", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^([^:]+)(:(\\w*))?(:(.*))?$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^([^.,:]+)(?:.([^.,:]+)(?:.([^.,:]+))?)?",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "^([^.,:]+)(?:.([^.,:]+)(?:.([^.,:]+))?)?",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^(\\d+)(?:,(\\d+))?([adc])(\\d+)(?:,(\\d+))?$",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^(\\d+)(?:,(\\d+))?([adc])(\\d+)(?:,(\\d+))?$",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^([A-H\\d]{4,})(?:\\.\\.([A-H\\d]{4,}))? +; [W|F]",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "^([A-H\\d]{4,})(?:\\.\\.([A-H\\d]{4,}))? +; [W|F]",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^([A-H\\d]{4,})(?:\\.\\.([A-H\\d]{4,}))? *; (?:Me|Mn)",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^([A-H\\d]{4,})(?:\\.\\.([A-H\\d]{4,}))? *; (?:Me|Mn)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^(\\w+)(?:\\(([^\\)]+)\\))?", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^(\\w+)(?:\\(([^\\)]+)\\))?", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^([\\w ]+)(?:\\(([^\\)]+)\\))?$", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^([\\w ]+)(?:\\(([^\\)]+)\\))?$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^(\\w+)(?:\\(([^)]+)\\))?(!)?:\\s*(.*)",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^(\\w+)(?:\\(([^)]+)\\))?(!)?:\\s*(.*)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\A(.+)-(\\d+(?:\\.\\d+)*)\\z", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\A(.+)-(\\d+(?:\\.\\d+)*)\\z", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "\\A(.+)-(v?\\d[\\d._]*)(?:-TRIAL\\d*)?\\z",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "\\A(.+)-(v?\\d[\\d._]*)(?:-TRIAL\\d*)?\\z",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^([^:]+)://([^:/]+)(:[\\d]+)*(.*)",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^([^:]+)://([^:/]+)(:[\\d]+)*(.*)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^([^:=\"]+):([^:=\"]+)(=\"([^\"]+)\")?$",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "^([^:=\"]+):([^:=\"]+)(=\"([^\"]+)\")?$",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^(\\d+)x(\\d+)(?: \\((\\d+)x(\\d+)\\))?$",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^(\\d+)x(\\d+)(?: \\((\\d+)x(\\d+)\\))?$",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^([^\"' ]+)=([^\"' ]+)(?: (.*))?$",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^([^\"' ]+)=([^\"' ]+)(?: (.*))?$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^(.+); *name=\"([^\"]+)\"(; *filename=\"([^\"]+)\")?",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "^(.+); *name=\"([^\"]+)\"(; *filename=\"([^\"]+)\")?",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^([0-9]{4})((.{1})([0-9]{4}))? (.+)$",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "^([0-9]{4})((.{1})([0-9]{4}))? (.+)$",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "^(\\d{1,2})[.\\/-](\\d{1,2})[.\\/-](\\d{4})(\\s.*)?$",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "^(\\d{1,2})[.\\/-](\\d{1,2})[.\\/-](\\d{4})(\\s.*)?$",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^([\\d]{3})[ -](?:([\\d]\\.[\\d]\\.[\\d]{1,2}) )?",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^([\\d]{3})[ -](?:([\\d]\\.[\\d]\\.[\\d]{1,2}) )?",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^(\\d{3})(?:[ -]+(.*))?$", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^(\\d{3})(?:[ -]+(.*))?$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^(\\d{4})\\.(\\d{1,2})\\.(\\d{1,2})(\\s.*)?$",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "^(\\d{4})\\.(\\d{1,2})\\.(\\d{1,2})(\\s.*)?$",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^(.*?)#(\\d+)(?:-(\\d+))?$", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^(.*?)#(\\d+)(?:-(\\d+))?$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^((?:\\|?(?:array\\([^\\)]*\\)|[\\\\a-z0-9\\[\\]]+))*)( .*)?",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^((?:\\|?(?:array\\([^\\)]*\\)|[\\\\a-z0-9\\[\\]]+))*)( .*)?",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^(\\s*)(>?From|Subject:|Folder:)?\\s(\\S+)(\\s+)?(.*)",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^(\\s*)(>?From|Subject:|Folder:)?\\s(\\S+)(\\s+)?(.*)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "^(?<remote>[^ ]*) (?<host>[^ ]*) (?<user>[^ ]*) \\[(?<time>[^\\]]*)\\] \"(?<method>\\S+)(?: +(?<path>[^\\\"]*?)(?: +\\S*)?)?\" (?<code>[^ ]*) (?<size>[^ ]*)(?: \"(?<referer>[^\\\"]*)\" \"(?<agent>[^\\\"]*)\"(?:\\s+\\\"?(?<http_x_forwarded_for>[^\\\"]*)\\\"?)?)?$",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "^(?<remote>[^ ]*) (?<host>[^ ]*) (?<user>[^ ]*) \\[(?<time>[^\\]]*)\\] \"(?<method>\\S+)(?: +(?<path>[^\\\"]*?)(?: +\\S*)?)?\" (?<code>[^ ]*) (?<size>[^ ]*)(?: \"(?<referer>[^\\\"]*)\" \"(?<agent>[^\\\"]*)\"(?:\\s+\\\"?(?<http_x_forwarded_for>[^\\\"]*)\\\"?)?)?$",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "^(?<host>[^ ]*) [^ ]* (?<user>[^ ]*) \\[(?<time>[^\\]]*)\\] \"(?<method>\\S+)(?: +(?<path>(?:[^\\\"]|\\\\\")*?)(?: +\\S*)?)?\" (?<code>[^ ]*) (?<size>[^ ]*)(?: \"(?<referer>(?:[^\\\"]|\\\\\")*)\" \"(?<agent>(?:[^\\\"]|\\\\\")*)\")?$",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "^(?<host>[^ ]*) [^ ]* (?<user>[^ ]*) \\[(?<time>[^\\]]*)\\] \"(?<method>\\S+)(?: +(?<path>(?:[^\\\"]|\\\\\")*?)(?: +\\S*)?)?\" (?<code>[^ ]*) (?<size>[^ ]*)(?: \"(?<referer>(?:[^\\\"]|\\\\\")*)\" \"(?<agent>(?:[^\\\"]|\\\\\")*)\")?$",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "^(?<host>[^ ]*) [^ ]* (?<user>[^ ]*) \\[(?<time>[^\\]]*)\\] \"(?<method>\\S+)(?: +(?<path>[^ ]*) +\\S*)?\" (?<code>[^ ]*) (?<size>[^ ]*)(?: \"(?<referer>[^\\\"]*)\" \"(?<agent>[^\\\"]*)\")?$",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "^(?<host>[^ ]*) [^ ]* (?<user>[^ ]*) \\[(?<time>[^\\]]*)\\] \"(?<method>\\S+)(?: +(?<path>[^ ]*) +\\S*)?\" (?<code>[^ ]*) (?<size>[^ ]*)(?: \"(?<referer>[^\\\"]*)\" \"(?<agent>[^\\\"]*)\")?$",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "\\A((?:\"(?:[^\"\\\\]|\"\"|\\\\.)*\"|[^,\"])*),(.*)\\z",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "\\A((?:\"(?:[^\"\\\\]|\"\"|\\\\.)*\"|[^,\"])*),(.*)\\z",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 9697usize,
        id: "2ff048d7fc400b1d",
        pattern: "^([5-9]+)\\.(\\d{1,2})\\.(\\d{1,2})(-([a-z0-9]+))?$",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Command/SetVersionCommand.php",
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
        index: 9715usize,
        id: "5f60bcf431ae9fb7",
        pattern: "^([[:alnum:]]+)=\"?([^\"]*)\"?+",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_mime_decode.php",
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
        index: 10081usize,
        id: "1c0933ae5130e5d0",
        pattern: "^(\\w+)\\s*(?:\\((.*)\\))?$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/src/Core/ExtraProperty/Form/ConstraintRowPresenter.php",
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
        index: 9453usize,
        id: "08900c3c36d5fbd3",
        pattern: "^(?<type>\\S+)(\\s+\\$(?<name>\\w+))?(?<comment>.*)",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/console/Controller.php",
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
        index: 9641usize,
        id: "e9113ffbd14d1359",
        pattern: "^([-\\w]+)(:([-\\w]+))?$",
        engine: "PHP PCRE2",
        url: "https://github.com/octobercms/october/blob/22c0725ad6f2de7bcbf01745decdcd0c67338f62/modules/backend/behaviors/importexportcontroller/TranscodeFilter.php",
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
        index: 9783usize,
        id: "ee3d3011b3a01a2a",
        pattern: "^([^:]+)(:(\\w*))?(:(.*))?$",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/grid/GridView.php",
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
        index: 9771usize,
        id: "668a7c60337db3c3",
        pattern: "^([^.,:]+)(?:.([^.,:]+)(?:.([^.,:]+))?)?",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/cask/dsl/version.rb",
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
        index: 9955usize,
        id: "18bbe3d04e55acd6",
        pattern: "^(\\d+)(?:,(\\d+))?([adc])(\\d+)(?:,(\\d+))?$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/Text/Diff/Engine/shell.php",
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
        index: 9700usize,
        id: "0d0004e2cd90130d",
        pattern: "^([A-H\\d]{4,})(?:\\.\\.([A-H\\d]{4,}))? +; [W|F]",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/String/Resources/WcswidthDataGenerator.php",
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
        index: 9699usize,
        id: "e5e4c7cfffca58ae",
        pattern: "^([A-H\\d]{4,})(?:\\.\\.([A-H\\d]{4,}))? *; (?:Me|Mn)",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/String/Resources/WcswidthDataGenerator.php",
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
        index: 10073usize,
        id: "a7630d56ccfd83e1",
        pattern: "^(\\w+)(?:\\(([^\\)]+)\\))?",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/db/mysql/Schema.php",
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
        index: 9732usize,
        id: "330de1b975f2045b",
        pattern: "^([\\w ]+)(?:\\(([^\\)]+)\\))?$",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/db/cubrid/Schema.php",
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
        index: 10072usize,
        id: "bc803157323afdf6",
        pattern: "^(\\w+)(?:\\(([^)]+)\\))?(!)?:\\s*(.*)",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/dev_sync.pl",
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
        index: 6979usize,
        id: "1ae13a8b7a466222",
        pattern: "\\A(.+)-(\\d+(?:\\.\\d+)*)\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/vulns/identify.rb",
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
        index: 6980usize,
        id: "cface9d632182d46",
        pattern: "\\A(.+)-(v?\\d[\\d._]*)(?:-TRIAL\\d*)?\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/vulns/identify.rb",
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
        index: 9789usize,
        id: "1a864c584729cc5f",
        pattern: "^([^:]+)://([^:/]+)(:[\\d]+)*(.*)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-snoopy.php",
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
        index: 9780usize,
        id: "0c84d93d1b984272",
        pattern: "^([^:=\"]+):([^:=\"]+)(=\"([^\"]+)\")?$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Model/Taxonomy.php",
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
        index: 9981usize,
        id: "c7a38fc45c4f9715",
        pattern: "^(\\d+)x(\\d+)(?: \\((\\d+)x(\\d+)\\))?$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Console/Terminal.php",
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
        index: 9763usize,
        id: "702879c9e7d7d66e",
        pattern: "^([^\"' ]+)=([^\"' ]+)(?: (.*))?$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/lines.rb",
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
        index: 8916usize,
        id: "66d6e7839194cd23",
        pattern: "^(.+); *name=\"([^\"]+)\"(; *filename=\"([^\"]+)\")?",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Framework/RequestHandler/Middlewares/MultipartRequestSupport.php",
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
        index: 9672usize,
        id: "a982f7e4c14795bf",
        pattern: "^([0-9]{4})((.{1})([0-9]{4}))? (.+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/squizlabs/PHP_CodeSniffer/blob/c6c65ca0dc8608ba87631523b97b2f8d5351a854/src/Standards/PEAR/Sniffs/Commenting/FileCommentSniff.php",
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
        index: 9999usize,
        id: "171d660489a4a831",
        pattern: "^(\\d{1,2})[.\\/-](\\d{1,2})[.\\/-](\\d{4})(\\s.*)?$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_utils.php",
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
        index: 9727usize,
        id: "534ad7480af07d8b",
        pattern: "^([\\d]{3})[ -](?:([\\d]\\.[\\d]\\.[\\d]{1,2}) )?",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/PHPMailer/SMTP.php",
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
        index: 10004usize,
        id: "10ad8dbaf629f703",
        pattern: "^(\\d{3})(?:[ -]+(.*))?$",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Mailer/Transport/SmtpTransport.php",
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
        index: 10015usize,
        id: "381d6f721fa15c4d",
        pattern: "^(\\d{4})\\.(\\d{1,2})\\.(\\d{1,2})(\\s.*)?$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_utils.php",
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
        index: 8875usize,
        id: "0d35440d9b645720",
        pattern: "^(.*?)#(\\d+)(?:-(\\d+))?$",
        engine: "PHP PCRE2",
        url: "https://github.com/sebastianbergmann/phpunit/blob/20921d932420dd756331a2cae657b7b528933c4d/src/Runner/Filter/CompiledNameFilter.php",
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
        index: 8778usize,
        id: "0b66eae5815fd38b",
        pattern: "^((?:\\|?(?:array\\([^\\)]*\\)|[\\\\a-z0-9\\[\\]]+))*)( .*)?",
        engine: "PHP PCRE2",
        url: "https://github.com/squizlabs/PHP_CodeSniffer/blob/c6c65ca0dc8608ba87631523b97b2f8d5351a854/src/Standards/Squiz/Sniffs/Commenting/VariableCommentSniff.php",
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
        index: 10033usize,
        id: "e706ad0f9d33a831",
        pattern: "^(\\s*)(>?From|Subject:|Folder:)?\\s(\\S+)(\\s+)?(.*)",
        engine: "PCRE",
        url: "https://github.com/cornet/ccze/blob/da40b194db910de610faccbabe559ed79c0b4411/src/mod_procmail.c",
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
        index: 9376usize,
        id: "ca9a8c750ff0bd4e",
        pattern: "^(?<remote>[^ ]*) (?<host>[^ ]*) (?<user>[^ ]*) \\[(?<time>[^\\]]*)\\] \"(?<method>\\S+)(?: +(?<path>[^\\\"]*?)(?: +\\S*)?)?\" (?<code>[^ ]*) (?<size>[^ ]*)(?: \"(?<referer>[^\\\"]*)\" \"(?<agent>[^\\\"]*)\"(?:\\s+\\\"?(?<http_x_forwarded_for>[^\\\"]*)\\\"?)?)?$",
        engine: "Ruby Onigmo",
        url: "https://github.com/fluent/fluentd/blob/ed864f0e8dfae73a276d7f563cc3bb22f0a39df7/lib/fluent/plugin/parser_nginx.rb",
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
        index: 9348usize,
        id: "f0ee76020f9c52d3",
        pattern: "^(?<host>[^ ]*) [^ ]* (?<user>[^ ]*) \\[(?<time>[^\\]]*)\\] \"(?<method>\\S+)(?: +(?<path>(?:[^\\\"]|\\\\\")*?)(?: +\\S*)?)?\" (?<code>[^ ]*) (?<size>[^ ]*)(?: \"(?<referer>(?:[^\\\"]|\\\\\")*)\" \"(?<agent>(?:[^\\\"]|\\\\\")*)\")?$",
        engine: "Ruby Onigmo",
        url: "https://github.com/fluent/fluentd/blob/ed864f0e8dfae73a276d7f563cc3bb22f0a39df7/lib/fluent/plugin/parser_apache2.rb",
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
        index: 9349usize,
        id: "5a9637095c61c2ab",
        pattern: "^(?<host>[^ ]*) [^ ]* (?<user>[^ ]*) \\[(?<time>[^\\]]*)\\] \"(?<method>\\S+)(?: +(?<path>[^ ]*) +\\S*)?\" (?<code>[^ ]*) (?<size>[^ ]*)(?: \"(?<referer>[^\\\"]*)\" \"(?<agent>[^\\\"]*)\")?$",
        engine: "Ruby Onigmo",
        url: "https://github.com/fluent/fluentd/blob/ed864f0e8dfae73a276d7f563cc3bb22f0a39df7/lib/fluent/plugin/parser_apache.rb",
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
        index: 6974usize,
        id: "e2feeed6d85aeb7c",
        pattern: "\\A((?:\"(?:[^\"\\\\]|\"\"|\\\\.)*\"|[^,\"])*),(.*)\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activerecord/lib/active_record/connection_adapters/postgresql/oid/range.rb",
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
    fn setup_native_2ff048d7fc400b1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2FF048D7FC400B1D,
        GROUP_NAME,
        "count_pcre_5_9_d_1_2ff048d7fc400b1d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2ff048d7fc400b1d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2ff048d7fc400b1d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2ff048d7fc400b1d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2ff048d7fc400b1d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2ff048d7fc400b1d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2ff048d7fc400b1d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2ff048d7fc400b1d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2ff048d7fc400b1d)]
    #[bench::space_run(args = (8usize), setup = setup_native_2ff048d7fc400b1d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2ff048d7fc400b1d)]
    #[bench::alternating(args = (10usize), setup = setup_native_2ff048d7fc400b1d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2ff048d7fc400b1d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2ff048d7fc400b1d)]
    fn native_2ff048d7fc400b1d(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2ff048d7fc400b1d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2ff048d7fc400b1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2FF048D7FC400B1D,
        GROUP_NAME,
        "count_rust_5_9_d_1_2ff048d7fc400b1d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2ff048d7fc400b1d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2ff048d7fc400b1d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2ff048d7fc400b1d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2ff048d7fc400b1d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2ff048d7fc400b1d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2ff048d7fc400b1d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2ff048d7fc400b1d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2ff048d7fc400b1d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2ff048d7fc400b1d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2ff048d7fc400b1d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2ff048d7fc400b1d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2ff048d7fc400b1d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2ff048d7fc400b1d)]
    fn rust_2ff048d7fc400b1d(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2ff048d7fc400b1d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2ff048d7fc400b1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2FF048D7FC400B1D,
        GROUP_NAME,
        "count_rust_5_9_d_1_2ff048d7fc400b1d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2ff048d7fc400b1d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2ff048d7fc400b1d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2ff048d7fc400b1d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2ff048d7fc400b1d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2ff048d7fc400b1d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2ff048d7fc400b1d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2ff048d7fc400b1d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2ff048d7fc400b1d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2ff048d7fc400b1d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2ff048d7fc400b1d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2ff048d7fc400b1d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2ff048d7fc400b1d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2ff048d7fc400b1d)]
    fn reference_2ff048d7fc400b1d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2ff048d7fc400b1d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5f60bcf431ae9fb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5F60BCF431AE9FB7,
        GROUP_NAME,
        "count_pcre_alnum_5f60bcf431ae9fb7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5f60bcf431ae9fb7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5f60bcf431ae9fb7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5f60bcf431ae9fb7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5f60bcf431ae9fb7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5f60bcf431ae9fb7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5f60bcf431ae9fb7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5f60bcf431ae9fb7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5f60bcf431ae9fb7)]
    #[bench::space_run(args = (8usize), setup = setup_native_5f60bcf431ae9fb7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5f60bcf431ae9fb7)]
    #[bench::alternating(args = (10usize), setup = setup_native_5f60bcf431ae9fb7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5f60bcf431ae9fb7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5f60bcf431ae9fb7)]
    fn native_5f60bcf431ae9fb7(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5f60bcf431ae9fb7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5f60bcf431ae9fb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5F60BCF431AE9FB7, GROUP_NAME, "count_rust_alnum_5f60bcf431ae9fb7")]
    #[bench::empty(args = (0usize), setup = setup_rust_5f60bcf431ae9fb7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5f60bcf431ae9fb7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5f60bcf431ae9fb7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5f60bcf431ae9fb7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5f60bcf431ae9fb7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5f60bcf431ae9fb7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5f60bcf431ae9fb7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5f60bcf431ae9fb7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5f60bcf431ae9fb7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5f60bcf431ae9fb7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5f60bcf431ae9fb7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5f60bcf431ae9fb7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5f60bcf431ae9fb7)]
    fn rust_5f60bcf431ae9fb7(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5f60bcf431ae9fb7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5f60bcf431ae9fb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5F60BCF431AE9FB7,
        GROUP_NAME,
        "count_rust_alnum_5f60bcf431ae9fb7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5f60bcf431ae9fb7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5f60bcf431ae9fb7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5f60bcf431ae9fb7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5f60bcf431ae9fb7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5f60bcf431ae9fb7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5f60bcf431ae9fb7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5f60bcf431ae9fb7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5f60bcf431ae9fb7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5f60bcf431ae9fb7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5f60bcf431ae9fb7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5f60bcf431ae9fb7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5f60bcf431ae9fb7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5f60bcf431ae9fb7)]
    fn reference_5f60bcf431ae9fb7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5f60bcf431ae9fb7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1c0933ae5130e5d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_1C0933AE5130E5D0, GROUP_NAME, "count_pcre_w_s_1c0933ae5130e5d0")]
    #[bench::empty(args = (0usize), setup = setup_native_1c0933ae5130e5d0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1c0933ae5130e5d0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1c0933ae5130e5d0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1c0933ae5130e5d0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1c0933ae5130e5d0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1c0933ae5130e5d0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1c0933ae5130e5d0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1c0933ae5130e5d0)]
    #[bench::space_run(args = (8usize), setup = setup_native_1c0933ae5130e5d0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1c0933ae5130e5d0)]
    #[bench::alternating(args = (10usize), setup = setup_native_1c0933ae5130e5d0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1c0933ae5130e5d0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1c0933ae5130e5d0)]
    fn native_1c0933ae5130e5d0(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1c0933ae5130e5d0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1c0933ae5130e5d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1C0933AE5130E5D0, GROUP_NAME, "count_rust_w_s_1c0933ae5130e5d0")]
    #[bench::empty(args = (0usize), setup = setup_rust_1c0933ae5130e5d0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1c0933ae5130e5d0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1c0933ae5130e5d0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1c0933ae5130e5d0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1c0933ae5130e5d0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1c0933ae5130e5d0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1c0933ae5130e5d0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1c0933ae5130e5d0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1c0933ae5130e5d0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1c0933ae5130e5d0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1c0933ae5130e5d0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1c0933ae5130e5d0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1c0933ae5130e5d0)]
    fn rust_1c0933ae5130e5d0(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1c0933ae5130e5d0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1c0933ae5130e5d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1C0933AE5130E5D0,
        GROUP_NAME,
        "count_rust_w_s_1c0933ae5130e5d0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1c0933ae5130e5d0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1c0933ae5130e5d0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1c0933ae5130e5d0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1c0933ae5130e5d0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1c0933ae5130e5d0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1c0933ae5130e5d0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1c0933ae5130e5d0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1c0933ae5130e5d0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1c0933ae5130e5d0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1c0933ae5130e5d0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1c0933ae5130e5d0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1c0933ae5130e5d0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1c0933ae5130e5d0)]
    fn reference_1c0933ae5130e5d0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1c0933ae5130e5d0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_08900c3c36d5fbd3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_08900C3C36D5FBD3,
        GROUP_NAME,
        "count_pcre_type_s_s_name_08900c3c36d5fbd3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_08900c3c36d5fbd3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_08900c3c36d5fbd3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_08900c3c36d5fbd3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_08900c3c36d5fbd3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_08900c3c36d5fbd3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_08900c3c36d5fbd3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_08900c3c36d5fbd3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_08900c3c36d5fbd3)]
    #[bench::space_run(args = (8usize), setup = setup_native_08900c3c36d5fbd3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_08900c3c36d5fbd3)]
    #[bench::alternating(args = (10usize), setup = setup_native_08900c3c36d5fbd3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_08900c3c36d5fbd3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_08900c3c36d5fbd3)]
    fn native_08900c3c36d5fbd3(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_08900c3c36d5fbd3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_08900c3c36d5fbd3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_08900C3C36D5FBD3,
        GROUP_NAME,
        "count_rust_type_s_s_name_08900c3c36d5fbd3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_08900c3c36d5fbd3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_08900c3c36d5fbd3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_08900c3c36d5fbd3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_08900c3c36d5fbd3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_08900c3c36d5fbd3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_08900c3c36d5fbd3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_08900c3c36d5fbd3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_08900c3c36d5fbd3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_08900c3c36d5fbd3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_08900c3c36d5fbd3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_08900c3c36d5fbd3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_08900c3c36d5fbd3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_08900c3c36d5fbd3)]
    fn rust_08900c3c36d5fbd3(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_08900c3c36d5fbd3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08900c3c36d5fbd3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08900C3C36D5FBD3,
        GROUP_NAME,
        "count_rust_type_s_s_name_08900c3c36d5fbd3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08900c3c36d5fbd3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08900c3c36d5fbd3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08900c3c36d5fbd3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08900c3c36d5fbd3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08900c3c36d5fbd3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08900c3c36d5fbd3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08900c3c36d5fbd3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08900c3c36d5fbd3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08900c3c36d5fbd3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08900c3c36d5fbd3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08900c3c36d5fbd3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08900c3c36d5fbd3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08900c3c36d5fbd3)]
    fn reference_08900c3c36d5fbd3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08900c3c36d5fbd3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e9113ffbd14d1359(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_E9113FFBD14D1359, GROUP_NAME, "count_pcre_w_w_e9113ffbd14d1359")]
    #[bench::empty(args = (0usize), setup = setup_native_e9113ffbd14d1359)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e9113ffbd14d1359)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e9113ffbd14d1359)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e9113ffbd14d1359)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e9113ffbd14d1359)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e9113ffbd14d1359)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e9113ffbd14d1359)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e9113ffbd14d1359)]
    #[bench::space_run(args = (8usize), setup = setup_native_e9113ffbd14d1359)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e9113ffbd14d1359)]
    #[bench::alternating(args = (10usize), setup = setup_native_e9113ffbd14d1359)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e9113ffbd14d1359)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e9113ffbd14d1359)]
    fn native_e9113ffbd14d1359(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e9113ffbd14d1359"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e9113ffbd14d1359(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E9113FFBD14D1359, GROUP_NAME, "count_rust_w_w_e9113ffbd14d1359")]
    #[bench::empty(args = (0usize), setup = setup_rust_e9113ffbd14d1359)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e9113ffbd14d1359)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e9113ffbd14d1359)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e9113ffbd14d1359)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e9113ffbd14d1359)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e9113ffbd14d1359)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e9113ffbd14d1359)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e9113ffbd14d1359)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e9113ffbd14d1359)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e9113ffbd14d1359)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e9113ffbd14d1359)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e9113ffbd14d1359)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e9113ffbd14d1359)]
    fn rust_e9113ffbd14d1359(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e9113ffbd14d1359"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9113ffbd14d1359(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9113FFBD14D1359,
        GROUP_NAME,
        "count_rust_w_w_e9113ffbd14d1359"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9113ffbd14d1359)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9113ffbd14d1359)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9113ffbd14d1359)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9113ffbd14d1359)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9113ffbd14d1359)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9113ffbd14d1359)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9113ffbd14d1359)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9113ffbd14d1359)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9113ffbd14d1359)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9113ffbd14d1359)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9113ffbd14d1359)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9113ffbd14d1359)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9113ffbd14d1359)]
    fn reference_e9113ffbd14d1359(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9113ffbd14d1359"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ee3d3011b3a01a2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_EE3D3011B3A01A2A, GROUP_NAME, "count_pcre_w_ee3d3011b3a01a2a")]
    #[bench::empty(args = (0usize), setup = setup_native_ee3d3011b3a01a2a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ee3d3011b3a01a2a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ee3d3011b3a01a2a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ee3d3011b3a01a2a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ee3d3011b3a01a2a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ee3d3011b3a01a2a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ee3d3011b3a01a2a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ee3d3011b3a01a2a)]
    #[bench::space_run(args = (8usize), setup = setup_native_ee3d3011b3a01a2a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ee3d3011b3a01a2a)]
    #[bench::alternating(args = (10usize), setup = setup_native_ee3d3011b3a01a2a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ee3d3011b3a01a2a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ee3d3011b3a01a2a)]
    fn native_ee3d3011b3a01a2a(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ee3d3011b3a01a2a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ee3d3011b3a01a2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EE3D3011B3A01A2A, GROUP_NAME, "count_rust_w_ee3d3011b3a01a2a")]
    #[bench::empty(args = (0usize), setup = setup_rust_ee3d3011b3a01a2a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ee3d3011b3a01a2a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ee3d3011b3a01a2a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ee3d3011b3a01a2a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ee3d3011b3a01a2a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ee3d3011b3a01a2a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ee3d3011b3a01a2a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ee3d3011b3a01a2a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ee3d3011b3a01a2a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ee3d3011b3a01a2a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ee3d3011b3a01a2a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ee3d3011b3a01a2a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ee3d3011b3a01a2a)]
    fn rust_ee3d3011b3a01a2a(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ee3d3011b3a01a2a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ee3d3011b3a01a2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EE3D3011B3A01A2A,
        GROUP_NAME,
        "count_rust_w_ee3d3011b3a01a2a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ee3d3011b3a01a2a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ee3d3011b3a01a2a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ee3d3011b3a01a2a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ee3d3011b3a01a2a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ee3d3011b3a01a2a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ee3d3011b3a01a2a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ee3d3011b3a01a2a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ee3d3011b3a01a2a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ee3d3011b3a01a2a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ee3d3011b3a01a2a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ee3d3011b3a01a2a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ee3d3011b3a01a2a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ee3d3011b3a01a2a)]
    fn reference_ee3d3011b3a01a2a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ee3d3011b3a01a2a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_668a7c60337db3c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_668A7C60337DB3C3,
        GROUP_NAME,
        "count_pcre_pattern_668a7c60337db3c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_668a7c60337db3c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_668a7c60337db3c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_668a7c60337db3c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_668a7c60337db3c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_668a7c60337db3c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_668a7c60337db3c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_668a7c60337db3c3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_668a7c60337db3c3)]
    #[bench::space_run(args = (8usize), setup = setup_native_668a7c60337db3c3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_668a7c60337db3c3)]
    #[bench::alternating(args = (10usize), setup = setup_native_668a7c60337db3c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_668a7c60337db3c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_668a7c60337db3c3)]
    fn native_668a7c60337db3c3(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_668a7c60337db3c3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_668a7c60337db3c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_668A7C60337DB3C3,
        GROUP_NAME,
        "count_rust_pattern_668a7c60337db3c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_668a7c60337db3c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_668a7c60337db3c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_668a7c60337db3c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_668a7c60337db3c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_668a7c60337db3c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_668a7c60337db3c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_668a7c60337db3c3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_668a7c60337db3c3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_668a7c60337db3c3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_668a7c60337db3c3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_668a7c60337db3c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_668a7c60337db3c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_668a7c60337db3c3)]
    fn rust_668a7c60337db3c3(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_668a7c60337db3c3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_668a7c60337db3c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_668A7C60337DB3C3,
        GROUP_NAME,
        "count_rust_pattern_668a7c60337db3c3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_668a7c60337db3c3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_668a7c60337db3c3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_668a7c60337db3c3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_668a7c60337db3c3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_668a7c60337db3c3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_668a7c60337db3c3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_668a7c60337db3c3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_668a7c60337db3c3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_668a7c60337db3c3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_668a7c60337db3c3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_668a7c60337db3c3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_668a7c60337db3c3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_668a7c60337db3c3)]
    fn reference_668a7c60337db3c3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_668a7c60337db3c3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_18bbe3d04e55acd6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_18BBE3D04E55ACD6,
        GROUP_NAME,
        "count_pcre_d_d_adc_d_18bbe3d04e55acd6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_18bbe3d04e55acd6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_18bbe3d04e55acd6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_18bbe3d04e55acd6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_18bbe3d04e55acd6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_18bbe3d04e55acd6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_18bbe3d04e55acd6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_18bbe3d04e55acd6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_18bbe3d04e55acd6)]
    #[bench::space_run(args = (8usize), setup = setup_native_18bbe3d04e55acd6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_18bbe3d04e55acd6)]
    #[bench::alternating(args = (10usize), setup = setup_native_18bbe3d04e55acd6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_18bbe3d04e55acd6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_18bbe3d04e55acd6)]
    fn native_18bbe3d04e55acd6(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_18bbe3d04e55acd6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_18bbe3d04e55acd6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_18BBE3D04E55ACD6,
        GROUP_NAME,
        "count_rust_d_d_adc_d_18bbe3d04e55acd6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_18bbe3d04e55acd6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_18bbe3d04e55acd6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_18bbe3d04e55acd6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_18bbe3d04e55acd6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_18bbe3d04e55acd6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_18bbe3d04e55acd6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_18bbe3d04e55acd6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_18bbe3d04e55acd6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_18bbe3d04e55acd6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_18bbe3d04e55acd6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_18bbe3d04e55acd6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_18bbe3d04e55acd6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_18bbe3d04e55acd6)]
    fn rust_18bbe3d04e55acd6(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_18bbe3d04e55acd6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_18bbe3d04e55acd6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_18BBE3D04E55ACD6,
        GROUP_NAME,
        "count_rust_d_d_adc_d_18bbe3d04e55acd6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_18bbe3d04e55acd6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_18bbe3d04e55acd6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_18bbe3d04e55acd6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_18bbe3d04e55acd6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_18bbe3d04e55acd6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_18bbe3d04e55acd6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_18bbe3d04e55acd6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_18bbe3d04e55acd6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_18bbe3d04e55acd6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_18bbe3d04e55acd6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_18bbe3d04e55acd6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_18bbe3d04e55acd6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_18bbe3d04e55acd6)]
    fn reference_18bbe3d04e55acd6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_18bbe3d04e55acd6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0d0004e2cd90130d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0D0004E2CD90130D,
        GROUP_NAME,
        "count_pcre_a_h_d_4_0d0004e2cd90130d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0d0004e2cd90130d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0d0004e2cd90130d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0d0004e2cd90130d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0d0004e2cd90130d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0d0004e2cd90130d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0d0004e2cd90130d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0d0004e2cd90130d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0d0004e2cd90130d)]
    #[bench::space_run(args = (8usize), setup = setup_native_0d0004e2cd90130d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0d0004e2cd90130d)]
    #[bench::alternating(args = (10usize), setup = setup_native_0d0004e2cd90130d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0d0004e2cd90130d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0d0004e2cd90130d)]
    fn native_0d0004e2cd90130d(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0d0004e2cd90130d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0d0004e2cd90130d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0D0004E2CD90130D,
        GROUP_NAME,
        "count_rust_a_h_d_4_0d0004e2cd90130d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0d0004e2cd90130d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0d0004e2cd90130d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0d0004e2cd90130d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0d0004e2cd90130d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0d0004e2cd90130d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0d0004e2cd90130d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0d0004e2cd90130d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0d0004e2cd90130d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0d0004e2cd90130d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0d0004e2cd90130d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0d0004e2cd90130d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0d0004e2cd90130d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0d0004e2cd90130d)]
    fn rust_0d0004e2cd90130d(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0d0004e2cd90130d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0d0004e2cd90130d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0D0004E2CD90130D,
        GROUP_NAME,
        "count_rust_a_h_d_4_0d0004e2cd90130d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0d0004e2cd90130d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0d0004e2cd90130d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0d0004e2cd90130d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0d0004e2cd90130d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0d0004e2cd90130d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0d0004e2cd90130d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0d0004e2cd90130d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0d0004e2cd90130d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0d0004e2cd90130d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0d0004e2cd90130d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0d0004e2cd90130d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0d0004e2cd90130d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0d0004e2cd90130d)]
    fn reference_0d0004e2cd90130d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0d0004e2cd90130d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e5e4c7cfffca58ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E5E4C7CFFFCA58AE,
        GROUP_NAME,
        "count_pcre_a_h_d_4_e5e4c7cfffca58ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e5e4c7cfffca58ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e5e4c7cfffca58ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e5e4c7cfffca58ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e5e4c7cfffca58ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e5e4c7cfffca58ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e5e4c7cfffca58ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e5e4c7cfffca58ae)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e5e4c7cfffca58ae)]
    #[bench::space_run(args = (8usize), setup = setup_native_e5e4c7cfffca58ae)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e5e4c7cfffca58ae)]
    #[bench::alternating(args = (10usize), setup = setup_native_e5e4c7cfffca58ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e5e4c7cfffca58ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e5e4c7cfffca58ae)]
    fn native_e5e4c7cfffca58ae(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e5e4c7cfffca58ae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e5e4c7cfffca58ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E5E4C7CFFFCA58AE,
        GROUP_NAME,
        "count_rust_a_h_d_4_e5e4c7cfffca58ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e5e4c7cfffca58ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e5e4c7cfffca58ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e5e4c7cfffca58ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e5e4c7cfffca58ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e5e4c7cfffca58ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e5e4c7cfffca58ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e5e4c7cfffca58ae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e5e4c7cfffca58ae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e5e4c7cfffca58ae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e5e4c7cfffca58ae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e5e4c7cfffca58ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e5e4c7cfffca58ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e5e4c7cfffca58ae)]
    fn rust_e5e4c7cfffca58ae(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e5e4c7cfffca58ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e5e4c7cfffca58ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E5E4C7CFFFCA58AE,
        GROUP_NAME,
        "count_rust_a_h_d_4_e5e4c7cfffca58ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e5e4c7cfffca58ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e5e4c7cfffca58ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e5e4c7cfffca58ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e5e4c7cfffca58ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e5e4c7cfffca58ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e5e4c7cfffca58ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e5e4c7cfffca58ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e5e4c7cfffca58ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e5e4c7cfffca58ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e5e4c7cfffca58ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e5e4c7cfffca58ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e5e4c7cfffca58ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e5e4c7cfffca58ae)]
    fn reference_e5e4c7cfffca58ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e5e4c7cfffca58ae"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a7630d56ccfd83e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_A7630D56CCFD83E1, GROUP_NAME, "count_pcre_w_a7630d56ccfd83e1")]
    #[bench::empty(args = (0usize), setup = setup_native_a7630d56ccfd83e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a7630d56ccfd83e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a7630d56ccfd83e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a7630d56ccfd83e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a7630d56ccfd83e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a7630d56ccfd83e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a7630d56ccfd83e1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a7630d56ccfd83e1)]
    #[bench::space_run(args = (8usize), setup = setup_native_a7630d56ccfd83e1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a7630d56ccfd83e1)]
    #[bench::alternating(args = (10usize), setup = setup_native_a7630d56ccfd83e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a7630d56ccfd83e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a7630d56ccfd83e1)]
    fn native_a7630d56ccfd83e1(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a7630d56ccfd83e1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a7630d56ccfd83e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A7630D56CCFD83E1, GROUP_NAME, "count_rust_w_a7630d56ccfd83e1")]
    #[bench::empty(args = (0usize), setup = setup_rust_a7630d56ccfd83e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a7630d56ccfd83e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a7630d56ccfd83e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a7630d56ccfd83e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a7630d56ccfd83e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a7630d56ccfd83e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a7630d56ccfd83e1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a7630d56ccfd83e1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a7630d56ccfd83e1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a7630d56ccfd83e1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a7630d56ccfd83e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a7630d56ccfd83e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a7630d56ccfd83e1)]
    fn rust_a7630d56ccfd83e1(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a7630d56ccfd83e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a7630d56ccfd83e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A7630D56CCFD83E1,
        GROUP_NAME,
        "count_rust_w_a7630d56ccfd83e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a7630d56ccfd83e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a7630d56ccfd83e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a7630d56ccfd83e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a7630d56ccfd83e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a7630d56ccfd83e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a7630d56ccfd83e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a7630d56ccfd83e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a7630d56ccfd83e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a7630d56ccfd83e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a7630d56ccfd83e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a7630d56ccfd83e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a7630d56ccfd83e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a7630d56ccfd83e1)]
    fn reference_a7630d56ccfd83e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a7630d56ccfd83e1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_330de1b975f2045b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_330DE1B975F2045B, GROUP_NAME, "count_pcre_w_330de1b975f2045b")]
    #[bench::empty(args = (0usize), setup = setup_native_330de1b975f2045b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_330de1b975f2045b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_330de1b975f2045b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_330de1b975f2045b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_330de1b975f2045b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_330de1b975f2045b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_330de1b975f2045b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_330de1b975f2045b)]
    #[bench::space_run(args = (8usize), setup = setup_native_330de1b975f2045b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_330de1b975f2045b)]
    #[bench::alternating(args = (10usize), setup = setup_native_330de1b975f2045b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_330de1b975f2045b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_330de1b975f2045b)]
    fn native_330de1b975f2045b(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_330de1b975f2045b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_330de1b975f2045b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_330DE1B975F2045B, GROUP_NAME, "count_rust_w_330de1b975f2045b")]
    #[bench::empty(args = (0usize), setup = setup_rust_330de1b975f2045b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_330de1b975f2045b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_330de1b975f2045b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_330de1b975f2045b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_330de1b975f2045b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_330de1b975f2045b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_330de1b975f2045b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_330de1b975f2045b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_330de1b975f2045b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_330de1b975f2045b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_330de1b975f2045b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_330de1b975f2045b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_330de1b975f2045b)]
    fn rust_330de1b975f2045b(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_330de1b975f2045b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_330de1b975f2045b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_330DE1B975F2045B,
        GROUP_NAME,
        "count_rust_w_330de1b975f2045b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_330de1b975f2045b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_330de1b975f2045b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_330de1b975f2045b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_330de1b975f2045b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_330de1b975f2045b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_330de1b975f2045b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_330de1b975f2045b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_330de1b975f2045b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_330de1b975f2045b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_330de1b975f2045b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_330de1b975f2045b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_330de1b975f2045b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_330de1b975f2045b)]
    fn reference_330de1b975f2045b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_330de1b975f2045b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bc803157323afdf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_BC803157323AFDF6, GROUP_NAME, "count_pcre_w_s_bc803157323afdf6")]
    #[bench::empty(args = (0usize), setup = setup_native_bc803157323afdf6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bc803157323afdf6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bc803157323afdf6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bc803157323afdf6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bc803157323afdf6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bc803157323afdf6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bc803157323afdf6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bc803157323afdf6)]
    #[bench::space_run(args = (8usize), setup = setup_native_bc803157323afdf6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bc803157323afdf6)]
    #[bench::alternating(args = (10usize), setup = setup_native_bc803157323afdf6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bc803157323afdf6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bc803157323afdf6)]
    fn native_bc803157323afdf6(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bc803157323afdf6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bc803157323afdf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BC803157323AFDF6, GROUP_NAME, "count_rust_w_s_bc803157323afdf6")]
    #[bench::empty(args = (0usize), setup = setup_rust_bc803157323afdf6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bc803157323afdf6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bc803157323afdf6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bc803157323afdf6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bc803157323afdf6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bc803157323afdf6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bc803157323afdf6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bc803157323afdf6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bc803157323afdf6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bc803157323afdf6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bc803157323afdf6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bc803157323afdf6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bc803157323afdf6)]
    fn rust_bc803157323afdf6(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bc803157323afdf6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bc803157323afdf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BC803157323AFDF6,
        GROUP_NAME,
        "count_rust_w_s_bc803157323afdf6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bc803157323afdf6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bc803157323afdf6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bc803157323afdf6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bc803157323afdf6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bc803157323afdf6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bc803157323afdf6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bc803157323afdf6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bc803157323afdf6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bc803157323afdf6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bc803157323afdf6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bc803157323afdf6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bc803157323afdf6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bc803157323afdf6)]
    fn reference_bc803157323afdf6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bc803157323afdf6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1ae13a8b7a466222(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1AE13A8B7A466222,
        GROUP_NAME,
        "count_pcre_a_d_d_z_1ae13a8b7a466222"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1ae13a8b7a466222)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1ae13a8b7a466222)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1ae13a8b7a466222)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1ae13a8b7a466222)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1ae13a8b7a466222)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1ae13a8b7a466222)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1ae13a8b7a466222)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1ae13a8b7a466222)]
    #[bench::space_run(args = (8usize), setup = setup_native_1ae13a8b7a466222)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1ae13a8b7a466222)]
    #[bench::alternating(args = (10usize), setup = setup_native_1ae13a8b7a466222)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1ae13a8b7a466222)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1ae13a8b7a466222)]
    fn native_1ae13a8b7a466222(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1ae13a8b7a466222"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1ae13a8b7a466222(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1AE13A8B7A466222,
        GROUP_NAME,
        "count_rust_a_d_d_z_1ae13a8b7a466222"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1ae13a8b7a466222)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1ae13a8b7a466222)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1ae13a8b7a466222)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1ae13a8b7a466222)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1ae13a8b7a466222)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1ae13a8b7a466222)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1ae13a8b7a466222)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1ae13a8b7a466222)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1ae13a8b7a466222)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1ae13a8b7a466222)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1ae13a8b7a466222)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1ae13a8b7a466222)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1ae13a8b7a466222)]
    fn rust_1ae13a8b7a466222(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1ae13a8b7a466222"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1ae13a8b7a466222(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1AE13A8B7A466222,
        GROUP_NAME,
        "count_rust_a_d_d_z_1ae13a8b7a466222"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1ae13a8b7a466222)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1ae13a8b7a466222)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1ae13a8b7a466222)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1ae13a8b7a466222)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1ae13a8b7a466222)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1ae13a8b7a466222)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1ae13a8b7a466222)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1ae13a8b7a466222)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1ae13a8b7a466222)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1ae13a8b7a466222)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1ae13a8b7a466222)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1ae13a8b7a466222)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1ae13a8b7a466222)]
    fn reference_1ae13a8b7a466222(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1ae13a8b7a466222"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cface9d632182d46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CFACE9D632182D46,
        GROUP_NAME,
        "count_pcre_a_v_d_d_cface9d632182d46"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cface9d632182d46)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cface9d632182d46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cface9d632182d46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cface9d632182d46)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cface9d632182d46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cface9d632182d46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cface9d632182d46)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cface9d632182d46)]
    #[bench::space_run(args = (8usize), setup = setup_native_cface9d632182d46)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cface9d632182d46)]
    #[bench::alternating(args = (10usize), setup = setup_native_cface9d632182d46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cface9d632182d46)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cface9d632182d46)]
    fn native_cface9d632182d46(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cface9d632182d46"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cface9d632182d46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CFACE9D632182D46,
        GROUP_NAME,
        "count_rust_a_v_d_d_cface9d632182d46"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cface9d632182d46)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cface9d632182d46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cface9d632182d46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cface9d632182d46)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cface9d632182d46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cface9d632182d46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cface9d632182d46)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cface9d632182d46)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cface9d632182d46)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cface9d632182d46)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cface9d632182d46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cface9d632182d46)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cface9d632182d46)]
    fn rust_cface9d632182d46(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cface9d632182d46"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cface9d632182d46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CFACE9D632182D46,
        GROUP_NAME,
        "count_rust_a_v_d_d_cface9d632182d46"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cface9d632182d46)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cface9d632182d46)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cface9d632182d46)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cface9d632182d46)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cface9d632182d46)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cface9d632182d46)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cface9d632182d46)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cface9d632182d46)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cface9d632182d46)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cface9d632182d46)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cface9d632182d46)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cface9d632182d46)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cface9d632182d46)]
    fn reference_cface9d632182d46(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cface9d632182d46"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1a864c584729cc5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1A864C584729CC5F, GROUP_NAME, "count_rust_d_1a864c584729cc5f")]
    #[bench::empty(args = (0usize), setup = setup_rust_1a864c584729cc5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1a864c584729cc5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1a864c584729cc5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1a864c584729cc5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1a864c584729cc5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1a864c584729cc5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1a864c584729cc5f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1a864c584729cc5f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1a864c584729cc5f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1a864c584729cc5f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1a864c584729cc5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1a864c584729cc5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1a864c584729cc5f)]
    fn rust_1a864c584729cc5f(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1a864c584729cc5f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1a864c584729cc5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1A864C584729CC5F,
        GROUP_NAME,
        "count_rust_d_1a864c584729cc5f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1a864c584729cc5f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1a864c584729cc5f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1a864c584729cc5f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1a864c584729cc5f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1a864c584729cc5f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1a864c584729cc5f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1a864c584729cc5f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1a864c584729cc5f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1a864c584729cc5f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1a864c584729cc5f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1a864c584729cc5f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1a864c584729cc5f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1a864c584729cc5f)]
    fn reference_1a864c584729cc5f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1a864c584729cc5f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0c84d93d1b984272(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0C84D93D1B984272,
        GROUP_NAME,
        "count_pcre_pattern_0c84d93d1b984272"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0c84d93d1b984272)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0c84d93d1b984272)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0c84d93d1b984272)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0c84d93d1b984272)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0c84d93d1b984272)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0c84d93d1b984272)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0c84d93d1b984272)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0c84d93d1b984272)]
    #[bench::space_run(args = (8usize), setup = setup_native_0c84d93d1b984272)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0c84d93d1b984272)]
    #[bench::alternating(args = (10usize), setup = setup_native_0c84d93d1b984272)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0c84d93d1b984272)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0c84d93d1b984272)]
    fn native_0c84d93d1b984272(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0c84d93d1b984272"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0c84d93d1b984272(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0C84D93D1B984272,
        GROUP_NAME,
        "count_rust_pattern_0c84d93d1b984272"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0c84d93d1b984272)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0c84d93d1b984272)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0c84d93d1b984272)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0c84d93d1b984272)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0c84d93d1b984272)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0c84d93d1b984272)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0c84d93d1b984272)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0c84d93d1b984272)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0c84d93d1b984272)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0c84d93d1b984272)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0c84d93d1b984272)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0c84d93d1b984272)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0c84d93d1b984272)]
    fn rust_0c84d93d1b984272(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0c84d93d1b984272"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0c84d93d1b984272(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0C84D93D1B984272,
        GROUP_NAME,
        "count_rust_pattern_0c84d93d1b984272"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0c84d93d1b984272)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0c84d93d1b984272)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0c84d93d1b984272)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0c84d93d1b984272)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0c84d93d1b984272)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0c84d93d1b984272)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0c84d93d1b984272)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0c84d93d1b984272)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0c84d93d1b984272)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0c84d93d1b984272)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0c84d93d1b984272)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0c84d93d1b984272)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0c84d93d1b984272)]
    fn reference_0c84d93d1b984272(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0c84d93d1b984272"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c7a38fc45c4f9715(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C7A38FC45C4F9715,
        GROUP_NAME,
        "count_pcre_d_x_d_d_c7a38fc45c4f9715"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c7a38fc45c4f9715)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c7a38fc45c4f9715)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c7a38fc45c4f9715)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c7a38fc45c4f9715)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c7a38fc45c4f9715)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c7a38fc45c4f9715)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c7a38fc45c4f9715)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c7a38fc45c4f9715)]
    #[bench::space_run(args = (8usize), setup = setup_native_c7a38fc45c4f9715)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c7a38fc45c4f9715)]
    #[bench::alternating(args = (10usize), setup = setup_native_c7a38fc45c4f9715)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c7a38fc45c4f9715)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c7a38fc45c4f9715)]
    fn native_c7a38fc45c4f9715(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c7a38fc45c4f9715"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c7a38fc45c4f9715(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C7A38FC45C4F9715,
        GROUP_NAME,
        "count_rust_d_x_d_d_c7a38fc45c4f9715"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c7a38fc45c4f9715)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c7a38fc45c4f9715)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c7a38fc45c4f9715)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c7a38fc45c4f9715)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c7a38fc45c4f9715)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c7a38fc45c4f9715)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c7a38fc45c4f9715)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c7a38fc45c4f9715)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c7a38fc45c4f9715)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c7a38fc45c4f9715)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c7a38fc45c4f9715)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c7a38fc45c4f9715)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c7a38fc45c4f9715)]
    fn rust_c7a38fc45c4f9715(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c7a38fc45c4f9715"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c7a38fc45c4f9715(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C7A38FC45C4F9715,
        GROUP_NAME,
        "count_rust_d_x_d_d_c7a38fc45c4f9715"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c7a38fc45c4f9715)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c7a38fc45c4f9715)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c7a38fc45c4f9715)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c7a38fc45c4f9715)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c7a38fc45c4f9715)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c7a38fc45c4f9715)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c7a38fc45c4f9715)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c7a38fc45c4f9715)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c7a38fc45c4f9715)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c7a38fc45c4f9715)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c7a38fc45c4f9715)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c7a38fc45c4f9715)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c7a38fc45c4f9715)]
    fn reference_c7a38fc45c4f9715(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c7a38fc45c4f9715"
        );
        std::hint::black_box(result)
    }
    fn setup_native_702879c9e7d7d66e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_702879C9E7D7D66E,
        GROUP_NAME,
        "count_pcre_pattern_702879c9e7d7d66e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_702879c9e7d7d66e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_702879c9e7d7d66e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_702879c9e7d7d66e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_702879c9e7d7d66e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_702879c9e7d7d66e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_702879c9e7d7d66e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_702879c9e7d7d66e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_702879c9e7d7d66e)]
    #[bench::space_run(args = (8usize), setup = setup_native_702879c9e7d7d66e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_702879c9e7d7d66e)]
    #[bench::alternating(args = (10usize), setup = setup_native_702879c9e7d7d66e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_702879c9e7d7d66e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_702879c9e7d7d66e)]
    fn native_702879c9e7d7d66e(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_702879c9e7d7d66e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_702879c9e7d7d66e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_702879C9E7D7D66E,
        GROUP_NAME,
        "count_rust_pattern_702879c9e7d7d66e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_702879c9e7d7d66e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_702879c9e7d7d66e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_702879c9e7d7d66e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_702879c9e7d7d66e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_702879c9e7d7d66e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_702879c9e7d7d66e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_702879c9e7d7d66e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_702879c9e7d7d66e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_702879c9e7d7d66e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_702879c9e7d7d66e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_702879c9e7d7d66e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_702879c9e7d7d66e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_702879c9e7d7d66e)]
    fn rust_702879c9e7d7d66e(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_702879c9e7d7d66e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_702879c9e7d7d66e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_702879C9E7D7D66E,
        GROUP_NAME,
        "count_rust_pattern_702879c9e7d7d66e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_702879c9e7d7d66e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_702879c9e7d7d66e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_702879c9e7d7d66e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_702879c9e7d7d66e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_702879c9e7d7d66e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_702879c9e7d7d66e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_702879c9e7d7d66e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_702879c9e7d7d66e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_702879c9e7d7d66e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_702879c9e7d7d66e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_702879c9e7d7d66e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_702879c9e7d7d66e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_702879c9e7d7d66e)]
    fn reference_702879c9e7d7d66e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_702879c9e7d7d66e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_66d6e7839194cd23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_66D6E7839194CD23,
        GROUP_NAME,
        "count_pcre_name_filename_66d6e7839194cd23"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_66d6e7839194cd23)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_66d6e7839194cd23)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_66d6e7839194cd23)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_66d6e7839194cd23)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_66d6e7839194cd23)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_66d6e7839194cd23)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_66d6e7839194cd23)]
    #[bench::zero_run(args = (7usize), setup = setup_native_66d6e7839194cd23)]
    #[bench::space_run(args = (8usize), setup = setup_native_66d6e7839194cd23)]
    #[bench::newline_run(args = (9usize), setup = setup_native_66d6e7839194cd23)]
    #[bench::alternating(args = (10usize), setup = setup_native_66d6e7839194cd23)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_66d6e7839194cd23)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_66d6e7839194cd23)]
    fn native_66d6e7839194cd23(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_66d6e7839194cd23"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_66d6e7839194cd23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_66D6E7839194CD23,
        GROUP_NAME,
        "count_rust_name_filename_66d6e7839194cd23"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_66d6e7839194cd23)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_66d6e7839194cd23)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_66d6e7839194cd23)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_66d6e7839194cd23)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_66d6e7839194cd23)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_66d6e7839194cd23)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_66d6e7839194cd23)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_66d6e7839194cd23)]
    #[bench::space_run(args = (8usize), setup = setup_rust_66d6e7839194cd23)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_66d6e7839194cd23)]
    #[bench::alternating(args = (10usize), setup = setup_rust_66d6e7839194cd23)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_66d6e7839194cd23)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_66d6e7839194cd23)]
    fn rust_66d6e7839194cd23(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_66d6e7839194cd23"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_66d6e7839194cd23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_66D6E7839194CD23,
        GROUP_NAME,
        "count_rust_name_filename_66d6e7839194cd23"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_66d6e7839194cd23)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_66d6e7839194cd23)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_66d6e7839194cd23)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_66d6e7839194cd23)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_66d6e7839194cd23)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_66d6e7839194cd23)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_66d6e7839194cd23)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_66d6e7839194cd23)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_66d6e7839194cd23)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_66d6e7839194cd23)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_66d6e7839194cd23)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_66d6e7839194cd23)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_66d6e7839194cd23)]
    fn reference_66d6e7839194cd23(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_66d6e7839194cd23"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a982f7e4c14795bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A982F7E4C14795BF,
        GROUP_NAME,
        "count_pcre_0_9_4_1_a982f7e4c14795bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a982f7e4c14795bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a982f7e4c14795bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a982f7e4c14795bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a982f7e4c14795bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a982f7e4c14795bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a982f7e4c14795bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a982f7e4c14795bf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a982f7e4c14795bf)]
    #[bench::space_run(args = (8usize), setup = setup_native_a982f7e4c14795bf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a982f7e4c14795bf)]
    #[bench::alternating(args = (10usize), setup = setup_native_a982f7e4c14795bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a982f7e4c14795bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a982f7e4c14795bf)]
    fn native_a982f7e4c14795bf(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a982f7e4c14795bf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a982f7e4c14795bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A982F7E4C14795BF,
        GROUP_NAME,
        "count_rust_0_9_4_1_a982f7e4c14795bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a982f7e4c14795bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a982f7e4c14795bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a982f7e4c14795bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a982f7e4c14795bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a982f7e4c14795bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a982f7e4c14795bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a982f7e4c14795bf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a982f7e4c14795bf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a982f7e4c14795bf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a982f7e4c14795bf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a982f7e4c14795bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a982f7e4c14795bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a982f7e4c14795bf)]
    fn rust_a982f7e4c14795bf(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a982f7e4c14795bf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a982f7e4c14795bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A982F7E4C14795BF,
        GROUP_NAME,
        "count_rust_0_9_4_1_a982f7e4c14795bf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a982f7e4c14795bf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a982f7e4c14795bf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a982f7e4c14795bf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a982f7e4c14795bf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a982f7e4c14795bf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a982f7e4c14795bf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a982f7e4c14795bf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a982f7e4c14795bf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a982f7e4c14795bf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a982f7e4c14795bf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a982f7e4c14795bf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a982f7e4c14795bf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a982f7e4c14795bf)]
    fn reference_a982f7e4c14795bf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a982f7e4c14795bf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_171d660489a4a831(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_171D660489A4A831,
        GROUP_NAME,
        "count_pcre_d_1_2_d_171d660489a4a831"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_171d660489a4a831)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_171d660489a4a831)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_171d660489a4a831)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_171d660489a4a831)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_171d660489a4a831)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_171d660489a4a831)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_171d660489a4a831)]
    #[bench::zero_run(args = (7usize), setup = setup_native_171d660489a4a831)]
    #[bench::space_run(args = (8usize), setup = setup_native_171d660489a4a831)]
    #[bench::newline_run(args = (9usize), setup = setup_native_171d660489a4a831)]
    #[bench::alternating(args = (10usize), setup = setup_native_171d660489a4a831)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_171d660489a4a831)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_171d660489a4a831)]
    fn native_171d660489a4a831(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_171d660489a4a831"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_171d660489a4a831(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_171D660489A4A831,
        GROUP_NAME,
        "count_rust_d_1_2_d_171d660489a4a831"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_171d660489a4a831)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_171d660489a4a831)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_171d660489a4a831)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_171d660489a4a831)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_171d660489a4a831)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_171d660489a4a831)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_171d660489a4a831)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_171d660489a4a831)]
    #[bench::space_run(args = (8usize), setup = setup_rust_171d660489a4a831)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_171d660489a4a831)]
    #[bench::alternating(args = (10usize), setup = setup_rust_171d660489a4a831)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_171d660489a4a831)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_171d660489a4a831)]
    fn rust_171d660489a4a831(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_171d660489a4a831"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_171d660489a4a831(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_171D660489A4A831,
        GROUP_NAME,
        "count_rust_d_1_2_d_171d660489a4a831"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_171d660489a4a831)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_171d660489a4a831)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_171d660489a4a831)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_171d660489a4a831)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_171d660489a4a831)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_171d660489a4a831)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_171d660489a4a831)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_171d660489a4a831)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_171d660489a4a831)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_171d660489a4a831)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_171d660489a4a831)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_171d660489a4a831)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_171d660489a4a831)]
    fn reference_171d660489a4a831(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_171d660489a4a831"
        );
        std::hint::black_box(result)
    }
    fn setup_native_534ad7480af07d8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_534AD7480AF07D8B,
        GROUP_NAME,
        "count_pcre_d_3_d_d_534ad7480af07d8b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_534ad7480af07d8b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_534ad7480af07d8b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_534ad7480af07d8b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_534ad7480af07d8b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_534ad7480af07d8b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_534ad7480af07d8b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_534ad7480af07d8b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_534ad7480af07d8b)]
    #[bench::space_run(args = (8usize), setup = setup_native_534ad7480af07d8b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_534ad7480af07d8b)]
    #[bench::alternating(args = (10usize), setup = setup_native_534ad7480af07d8b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_534ad7480af07d8b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_534ad7480af07d8b)]
    fn native_534ad7480af07d8b(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_534ad7480af07d8b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_534ad7480af07d8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_534AD7480AF07D8B,
        GROUP_NAME,
        "count_rust_d_3_d_d_534ad7480af07d8b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_534ad7480af07d8b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_534ad7480af07d8b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_534ad7480af07d8b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_534ad7480af07d8b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_534ad7480af07d8b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_534ad7480af07d8b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_534ad7480af07d8b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_534ad7480af07d8b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_534ad7480af07d8b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_534ad7480af07d8b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_534ad7480af07d8b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_534ad7480af07d8b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_534ad7480af07d8b)]
    fn rust_534ad7480af07d8b(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_534ad7480af07d8b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_534ad7480af07d8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_534AD7480AF07D8B,
        GROUP_NAME,
        "count_rust_d_3_d_d_534ad7480af07d8b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_534ad7480af07d8b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_534ad7480af07d8b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_534ad7480af07d8b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_534ad7480af07d8b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_534ad7480af07d8b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_534ad7480af07d8b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_534ad7480af07d8b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_534ad7480af07d8b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_534ad7480af07d8b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_534ad7480af07d8b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_534ad7480af07d8b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_534ad7480af07d8b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_534ad7480af07d8b)]
    fn reference_534ad7480af07d8b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_534ad7480af07d8b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_10ad8dbaf629f703(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_10AD8DBAF629F703, GROUP_NAME, "count_pcre_d_3_10ad8dbaf629f703")]
    #[bench::empty(args = (0usize), setup = setup_native_10ad8dbaf629f703)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_10ad8dbaf629f703)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_10ad8dbaf629f703)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_10ad8dbaf629f703)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_10ad8dbaf629f703)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_10ad8dbaf629f703)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_10ad8dbaf629f703)]
    #[bench::zero_run(args = (7usize), setup = setup_native_10ad8dbaf629f703)]
    #[bench::space_run(args = (8usize), setup = setup_native_10ad8dbaf629f703)]
    #[bench::newline_run(args = (9usize), setup = setup_native_10ad8dbaf629f703)]
    #[bench::alternating(args = (10usize), setup = setup_native_10ad8dbaf629f703)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_10ad8dbaf629f703)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_10ad8dbaf629f703)]
    fn native_10ad8dbaf629f703(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_10ad8dbaf629f703"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_10ad8dbaf629f703(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_10AD8DBAF629F703, GROUP_NAME, "count_rust_d_3_10ad8dbaf629f703")]
    #[bench::empty(args = (0usize), setup = setup_rust_10ad8dbaf629f703)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_10ad8dbaf629f703)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_10ad8dbaf629f703)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_10ad8dbaf629f703)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_10ad8dbaf629f703)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_10ad8dbaf629f703)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_10ad8dbaf629f703)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_10ad8dbaf629f703)]
    #[bench::space_run(args = (8usize), setup = setup_rust_10ad8dbaf629f703)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_10ad8dbaf629f703)]
    #[bench::alternating(args = (10usize), setup = setup_rust_10ad8dbaf629f703)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_10ad8dbaf629f703)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_10ad8dbaf629f703)]
    fn rust_10ad8dbaf629f703(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_10ad8dbaf629f703"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_10ad8dbaf629f703(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_10AD8DBAF629F703,
        GROUP_NAME,
        "count_rust_d_3_10ad8dbaf629f703"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_10ad8dbaf629f703)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_10ad8dbaf629f703)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_10ad8dbaf629f703)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_10ad8dbaf629f703)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_10ad8dbaf629f703)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_10ad8dbaf629f703)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_10ad8dbaf629f703)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_10ad8dbaf629f703)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_10ad8dbaf629f703)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_10ad8dbaf629f703)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_10ad8dbaf629f703)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_10ad8dbaf629f703)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_10ad8dbaf629f703)]
    fn reference_10ad8dbaf629f703(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_10ad8dbaf629f703"
        );
        std::hint::black_box(result)
    }
    fn setup_native_381d6f721fa15c4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_381D6F721FA15C4D,
        GROUP_NAME,
        "count_pcre_d_4_d_1_381d6f721fa15c4d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_381d6f721fa15c4d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_381d6f721fa15c4d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_381d6f721fa15c4d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_381d6f721fa15c4d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_381d6f721fa15c4d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_381d6f721fa15c4d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_381d6f721fa15c4d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_381d6f721fa15c4d)]
    #[bench::space_run(args = (8usize), setup = setup_native_381d6f721fa15c4d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_381d6f721fa15c4d)]
    #[bench::alternating(args = (10usize), setup = setup_native_381d6f721fa15c4d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_381d6f721fa15c4d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_381d6f721fa15c4d)]
    fn native_381d6f721fa15c4d(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_381d6f721fa15c4d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_381d6f721fa15c4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_381D6F721FA15C4D,
        GROUP_NAME,
        "count_rust_d_4_d_1_381d6f721fa15c4d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_381d6f721fa15c4d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_381d6f721fa15c4d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_381d6f721fa15c4d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_381d6f721fa15c4d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_381d6f721fa15c4d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_381d6f721fa15c4d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_381d6f721fa15c4d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_381d6f721fa15c4d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_381d6f721fa15c4d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_381d6f721fa15c4d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_381d6f721fa15c4d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_381d6f721fa15c4d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_381d6f721fa15c4d)]
    fn rust_381d6f721fa15c4d(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_381d6f721fa15c4d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_381d6f721fa15c4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_381D6F721FA15C4D,
        GROUP_NAME,
        "count_rust_d_4_d_1_381d6f721fa15c4d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_381d6f721fa15c4d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_381d6f721fa15c4d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_381d6f721fa15c4d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_381d6f721fa15c4d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_381d6f721fa15c4d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_381d6f721fa15c4d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_381d6f721fa15c4d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_381d6f721fa15c4d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_381d6f721fa15c4d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_381d6f721fa15c4d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_381d6f721fa15c4d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_381d6f721fa15c4d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_381d6f721fa15c4d)]
    fn reference_381d6f721fa15c4d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_381d6f721fa15c4d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0d35440d9b645720(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_0D35440D9B645720, GROUP_NAME, "count_pcre_d_d_0d35440d9b645720")]
    #[bench::empty(args = (0usize), setup = setup_native_0d35440d9b645720)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0d35440d9b645720)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0d35440d9b645720)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0d35440d9b645720)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0d35440d9b645720)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0d35440d9b645720)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0d35440d9b645720)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0d35440d9b645720)]
    #[bench::space_run(args = (8usize), setup = setup_native_0d35440d9b645720)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0d35440d9b645720)]
    #[bench::alternating(args = (10usize), setup = setup_native_0d35440d9b645720)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0d35440d9b645720)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0d35440d9b645720)]
    fn native_0d35440d9b645720(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0d35440d9b645720"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0d35440d9b645720(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0D35440D9B645720, GROUP_NAME, "count_rust_d_d_0d35440d9b645720")]
    #[bench::empty(args = (0usize), setup = setup_rust_0d35440d9b645720)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0d35440d9b645720)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0d35440d9b645720)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0d35440d9b645720)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0d35440d9b645720)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0d35440d9b645720)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0d35440d9b645720)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0d35440d9b645720)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0d35440d9b645720)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0d35440d9b645720)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0d35440d9b645720)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0d35440d9b645720)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0d35440d9b645720)]
    fn rust_0d35440d9b645720(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0d35440d9b645720"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0d35440d9b645720(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0D35440D9B645720,
        GROUP_NAME,
        "count_rust_d_d_0d35440d9b645720"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0d35440d9b645720)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0d35440d9b645720)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0d35440d9b645720)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0d35440d9b645720)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0d35440d9b645720)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0d35440d9b645720)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0d35440d9b645720)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0d35440d9b645720)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0d35440d9b645720)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0d35440d9b645720)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0d35440d9b645720)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0d35440d9b645720)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0d35440d9b645720)]
    fn reference_0d35440d9b645720(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0d35440d9b645720"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0b66eae5815fd38b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0B66EAE5815FD38B,
        GROUP_NAME,
        "count_rust_array_a_z0_9_0b66eae5815fd38b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0b66eae5815fd38b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0b66eae5815fd38b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0b66eae5815fd38b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0b66eae5815fd38b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0b66eae5815fd38b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0b66eae5815fd38b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0b66eae5815fd38b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0b66eae5815fd38b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0b66eae5815fd38b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0b66eae5815fd38b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0b66eae5815fd38b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0b66eae5815fd38b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0b66eae5815fd38b)]
    fn rust_0b66eae5815fd38b(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0b66eae5815fd38b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0b66eae5815fd38b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0B66EAE5815FD38B,
        GROUP_NAME,
        "count_rust_array_a_z0_9_0b66eae5815fd38b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0b66eae5815fd38b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0b66eae5815fd38b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0b66eae5815fd38b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0b66eae5815fd38b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0b66eae5815fd38b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0b66eae5815fd38b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0b66eae5815fd38b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0b66eae5815fd38b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0b66eae5815fd38b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0b66eae5815fd38b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0b66eae5815fd38b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0b66eae5815fd38b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0b66eae5815fd38b)]
    fn reference_0b66eae5815fd38b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0b66eae5815fd38b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e706ad0f9d33a831(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E706AD0F9D33A831,
        GROUP_NAME,
        "count_pcre_s_from_subject_folder_e706ad0f9d33a831"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e706ad0f9d33a831)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e706ad0f9d33a831)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e706ad0f9d33a831)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e706ad0f9d33a831)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e706ad0f9d33a831)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e706ad0f9d33a831)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e706ad0f9d33a831)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e706ad0f9d33a831)]
    #[bench::space_run(args = (8usize), setup = setup_native_e706ad0f9d33a831)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e706ad0f9d33a831)]
    #[bench::alternating(args = (10usize), setup = setup_native_e706ad0f9d33a831)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e706ad0f9d33a831)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e706ad0f9d33a831)]
    fn native_e706ad0f9d33a831(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e706ad0f9d33a831"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e706ad0f9d33a831(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E706AD0F9D33A831,
        GROUP_NAME,
        "count_rust_s_from_subject_folder_e706ad0f9d33a831"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e706ad0f9d33a831)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e706ad0f9d33a831)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e706ad0f9d33a831)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e706ad0f9d33a831)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e706ad0f9d33a831)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e706ad0f9d33a831)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e706ad0f9d33a831)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e706ad0f9d33a831)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e706ad0f9d33a831)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e706ad0f9d33a831)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e706ad0f9d33a831)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e706ad0f9d33a831)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e706ad0f9d33a831)]
    fn rust_e706ad0f9d33a831(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e706ad0f9d33a831"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e706ad0f9d33a831(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E706AD0F9D33A831,
        GROUP_NAME,
        "count_rust_s_from_subject_folder_e706ad0f9d33a831"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e706ad0f9d33a831)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e706ad0f9d33a831)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e706ad0f9d33a831)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e706ad0f9d33a831)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e706ad0f9d33a831)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e706ad0f9d33a831)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e706ad0f9d33a831)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e706ad0f9d33a831)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e706ad0f9d33a831)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e706ad0f9d33a831)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e706ad0f9d33a831)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e706ad0f9d33a831)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e706ad0f9d33a831)]
    fn reference_e706ad0f9d33a831(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e706ad0f9d33a831"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ca9a8c750ff0bd4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CA9A8C750FF0BD4E,
        GROUP_NAME,
        "count_pcre_remote_host_user_time_ca9a8c750ff0bd4e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ca9a8c750ff0bd4e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ca9a8c750ff0bd4e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ca9a8c750ff0bd4e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ca9a8c750ff0bd4e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ca9a8c750ff0bd4e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ca9a8c750ff0bd4e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ca9a8c750ff0bd4e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ca9a8c750ff0bd4e)]
    #[bench::space_run(args = (8usize), setup = setup_native_ca9a8c750ff0bd4e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ca9a8c750ff0bd4e)]
    #[bench::alternating(args = (10usize), setup = setup_native_ca9a8c750ff0bd4e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ca9a8c750ff0bd4e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ca9a8c750ff0bd4e)]
    fn native_ca9a8c750ff0bd4e(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ca9a8c750ff0bd4e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ca9a8c750ff0bd4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CA9A8C750FF0BD4E,
        GROUP_NAME,
        "count_rust_remote_host_user_time_ca9a8c750ff0bd4e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ca9a8c750ff0bd4e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ca9a8c750ff0bd4e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ca9a8c750ff0bd4e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ca9a8c750ff0bd4e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ca9a8c750ff0bd4e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ca9a8c750ff0bd4e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ca9a8c750ff0bd4e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ca9a8c750ff0bd4e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ca9a8c750ff0bd4e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ca9a8c750ff0bd4e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ca9a8c750ff0bd4e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ca9a8c750ff0bd4e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ca9a8c750ff0bd4e)]
    fn rust_ca9a8c750ff0bd4e(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ca9a8c750ff0bd4e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca9a8c750ff0bd4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA9A8C750FF0BD4E,
        GROUP_NAME,
        "count_rust_remote_host_user_time_ca9a8c750ff0bd4e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca9a8c750ff0bd4e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca9a8c750ff0bd4e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca9a8c750ff0bd4e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca9a8c750ff0bd4e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca9a8c750ff0bd4e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca9a8c750ff0bd4e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca9a8c750ff0bd4e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca9a8c750ff0bd4e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca9a8c750ff0bd4e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca9a8c750ff0bd4e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca9a8c750ff0bd4e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca9a8c750ff0bd4e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca9a8c750ff0bd4e)]
    fn reference_ca9a8c750ff0bd4e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca9a8c750ff0bd4e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f0ee76020f9c52d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F0EE76020F9C52D3,
        GROUP_NAME,
        "count_pcre_host_user_time_method_f0ee76020f9c52d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f0ee76020f9c52d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f0ee76020f9c52d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f0ee76020f9c52d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f0ee76020f9c52d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f0ee76020f9c52d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f0ee76020f9c52d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f0ee76020f9c52d3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f0ee76020f9c52d3)]
    #[bench::space_run(args = (8usize), setup = setup_native_f0ee76020f9c52d3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f0ee76020f9c52d3)]
    #[bench::alternating(args = (10usize), setup = setup_native_f0ee76020f9c52d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f0ee76020f9c52d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f0ee76020f9c52d3)]
    fn native_f0ee76020f9c52d3(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f0ee76020f9c52d3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f0ee76020f9c52d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F0EE76020F9C52D3,
        GROUP_NAME,
        "count_rust_host_user_time_method_f0ee76020f9c52d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f0ee76020f9c52d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f0ee76020f9c52d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f0ee76020f9c52d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f0ee76020f9c52d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f0ee76020f9c52d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f0ee76020f9c52d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f0ee76020f9c52d3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f0ee76020f9c52d3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f0ee76020f9c52d3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f0ee76020f9c52d3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f0ee76020f9c52d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f0ee76020f9c52d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f0ee76020f9c52d3)]
    fn rust_f0ee76020f9c52d3(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f0ee76020f9c52d3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f0ee76020f9c52d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F0EE76020F9C52D3,
        GROUP_NAME,
        "count_rust_host_user_time_method_f0ee76020f9c52d3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f0ee76020f9c52d3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f0ee76020f9c52d3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f0ee76020f9c52d3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f0ee76020f9c52d3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f0ee76020f9c52d3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f0ee76020f9c52d3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f0ee76020f9c52d3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f0ee76020f9c52d3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f0ee76020f9c52d3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f0ee76020f9c52d3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f0ee76020f9c52d3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f0ee76020f9c52d3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f0ee76020f9c52d3)]
    fn reference_f0ee76020f9c52d3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f0ee76020f9c52d3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5a9637095c61c2ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5A9637095C61C2AB,
        GROUP_NAME,
        "count_pcre_host_user_time_method_5a9637095c61c2ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5a9637095c61c2ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5a9637095c61c2ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5a9637095c61c2ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5a9637095c61c2ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5a9637095c61c2ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5a9637095c61c2ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5a9637095c61c2ab)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5a9637095c61c2ab)]
    #[bench::space_run(args = (8usize), setup = setup_native_5a9637095c61c2ab)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5a9637095c61c2ab)]
    #[bench::alternating(args = (10usize), setup = setup_native_5a9637095c61c2ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5a9637095c61c2ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5a9637095c61c2ab)]
    fn native_5a9637095c61c2ab(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5a9637095c61c2ab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5a9637095c61c2ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5A9637095C61C2AB,
        GROUP_NAME,
        "count_rust_host_user_time_method_5a9637095c61c2ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5a9637095c61c2ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5a9637095c61c2ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5a9637095c61c2ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5a9637095c61c2ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5a9637095c61c2ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5a9637095c61c2ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5a9637095c61c2ab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5a9637095c61c2ab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5a9637095c61c2ab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5a9637095c61c2ab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5a9637095c61c2ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5a9637095c61c2ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5a9637095c61c2ab)]
    fn rust_5a9637095c61c2ab(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5a9637095c61c2ab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5a9637095c61c2ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5A9637095C61C2AB,
        GROUP_NAME,
        "count_rust_host_user_time_method_5a9637095c61c2ab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5a9637095c61c2ab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5a9637095c61c2ab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5a9637095c61c2ab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5a9637095c61c2ab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5a9637095c61c2ab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5a9637095c61c2ab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5a9637095c61c2ab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5a9637095c61c2ab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5a9637095c61c2ab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5a9637095c61c2ab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5a9637095c61c2ab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5a9637095c61c2ab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5a9637095c61c2ab)]
    fn reference_5a9637095c61c2ab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5a9637095c61c2ab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e2feeed6d85aeb7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E2FEEED6D85AEB7C, GROUP_NAME, "count_rust_a_z_e2feeed6d85aeb7c")]
    #[bench::empty(args = (0usize), setup = setup_rust_e2feeed6d85aeb7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e2feeed6d85aeb7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e2feeed6d85aeb7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e2feeed6d85aeb7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e2feeed6d85aeb7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e2feeed6d85aeb7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e2feeed6d85aeb7c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e2feeed6d85aeb7c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e2feeed6d85aeb7c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e2feeed6d85aeb7c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e2feeed6d85aeb7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e2feeed6d85aeb7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e2feeed6d85aeb7c)]
    fn rust_e2feeed6d85aeb7c(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e2feeed6d85aeb7c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e2feeed6d85aeb7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E2FEEED6D85AEB7C,
        GROUP_NAME,
        "count_rust_a_z_e2feeed6d85aeb7c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e2feeed6d85aeb7c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e2feeed6d85aeb7c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e2feeed6d85aeb7c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e2feeed6d85aeb7c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e2feeed6d85aeb7c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e2feeed6d85aeb7c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e2feeed6d85aeb7c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e2feeed6d85aeb7c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e2feeed6d85aeb7c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e2feeed6d85aeb7c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e2feeed6d85aeb7c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e2feeed6d85aeb7c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e2feeed6d85aeb7c)]
    fn reference_e2feeed6d85aeb7c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e2feeed6d85aeb7c"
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
                criterion::BenchmarkId::new(NATIVE_2FF048D7FC400B1D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2ff048d7fc400b1d(regime);
                    bencher.iter(|| native_2ff048d7fc400b1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2FF048D7FC400B1D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2ff048d7fc400b1d(regime);
                    bencher.iter(|| rust_2ff048d7fc400b1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2FF048D7FC400B1D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2ff048d7fc400b1d(regime);
                    bencher.iter(|| reference_2ff048d7fc400b1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5F60BCF431AE9FB7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5f60bcf431ae9fb7(regime);
                    bencher.iter(|| native_5f60bcf431ae9fb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5F60BCF431AE9FB7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5f60bcf431ae9fb7(regime);
                    bencher.iter(|| rust_5f60bcf431ae9fb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5F60BCF431AE9FB7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5f60bcf431ae9fb7(regime);
                    bencher.iter(|| reference_5f60bcf431ae9fb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1C0933AE5130E5D0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1c0933ae5130e5d0(regime);
                    bencher.iter(|| native_1c0933ae5130e5d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1C0933AE5130E5D0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1c0933ae5130e5d0(regime);
                    bencher.iter(|| rust_1c0933ae5130e5d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1C0933AE5130E5D0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1c0933ae5130e5d0(regime);
                    bencher.iter(|| reference_1c0933ae5130e5d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_08900C3C36D5FBD3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_08900c3c36d5fbd3(regime);
                    bencher.iter(|| native_08900c3c36d5fbd3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_08900C3C36D5FBD3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_08900c3c36d5fbd3(regime);
                    bencher.iter(|| rust_08900c3c36d5fbd3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08900C3C36D5FBD3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08900c3c36d5fbd3(regime);
                    bencher.iter(|| reference_08900c3c36d5fbd3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E9113FFBD14D1359.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e9113ffbd14d1359(regime);
                    bencher.iter(|| native_e9113ffbd14d1359(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E9113FFBD14D1359.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e9113ffbd14d1359(regime);
                    bencher.iter(|| rust_e9113ffbd14d1359(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9113FFBD14D1359.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9113ffbd14d1359(regime);
                    bencher.iter(|| reference_e9113ffbd14d1359(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EE3D3011B3A01A2A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ee3d3011b3a01a2a(regime);
                    bencher.iter(|| native_ee3d3011b3a01a2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EE3D3011B3A01A2A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ee3d3011b3a01a2a(regime);
                    bencher.iter(|| rust_ee3d3011b3a01a2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EE3D3011B3A01A2A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ee3d3011b3a01a2a(regime);
                    bencher.iter(|| reference_ee3d3011b3a01a2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_668A7C60337DB3C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_668a7c60337db3c3(regime);
                    bencher.iter(|| native_668a7c60337db3c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_668A7C60337DB3C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_668a7c60337db3c3(regime);
                    bencher.iter(|| rust_668a7c60337db3c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_668A7C60337DB3C3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_668a7c60337db3c3(regime);
                    bencher.iter(|| reference_668a7c60337db3c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_18BBE3D04E55ACD6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_18bbe3d04e55acd6(regime);
                    bencher.iter(|| native_18bbe3d04e55acd6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_18BBE3D04E55ACD6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_18bbe3d04e55acd6(regime);
                    bencher.iter(|| rust_18bbe3d04e55acd6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_18BBE3D04E55ACD6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_18bbe3d04e55acd6(regime);
                    bencher.iter(|| reference_18bbe3d04e55acd6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0D0004E2CD90130D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0d0004e2cd90130d(regime);
                    bencher.iter(|| native_0d0004e2cd90130d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0D0004E2CD90130D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0d0004e2cd90130d(regime);
                    bencher.iter(|| rust_0d0004e2cd90130d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0D0004E2CD90130D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0d0004e2cd90130d(regime);
                    bencher.iter(|| reference_0d0004e2cd90130d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E5E4C7CFFFCA58AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e5e4c7cfffca58ae(regime);
                    bencher.iter(|| native_e5e4c7cfffca58ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E5E4C7CFFFCA58AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e5e4c7cfffca58ae(regime);
                    bencher.iter(|| rust_e5e4c7cfffca58ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E5E4C7CFFFCA58AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e5e4c7cfffca58ae(regime);
                    bencher.iter(|| reference_e5e4c7cfffca58ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A7630D56CCFD83E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a7630d56ccfd83e1(regime);
                    bencher.iter(|| native_a7630d56ccfd83e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A7630D56CCFD83E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a7630d56ccfd83e1(regime);
                    bencher.iter(|| rust_a7630d56ccfd83e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A7630D56CCFD83E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a7630d56ccfd83e1(regime);
                    bencher.iter(|| reference_a7630d56ccfd83e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_330DE1B975F2045B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_330de1b975f2045b(regime);
                    bencher.iter(|| native_330de1b975f2045b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_330DE1B975F2045B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_330de1b975f2045b(regime);
                    bencher.iter(|| rust_330de1b975f2045b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_330DE1B975F2045B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_330de1b975f2045b(regime);
                    bencher.iter(|| reference_330de1b975f2045b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BC803157323AFDF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bc803157323afdf6(regime);
                    bencher.iter(|| native_bc803157323afdf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BC803157323AFDF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bc803157323afdf6(regime);
                    bencher.iter(|| rust_bc803157323afdf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BC803157323AFDF6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bc803157323afdf6(regime);
                    bencher.iter(|| reference_bc803157323afdf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1AE13A8B7A466222.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1ae13a8b7a466222(regime);
                    bencher.iter(|| native_1ae13a8b7a466222(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1AE13A8B7A466222.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1ae13a8b7a466222(regime);
                    bencher.iter(|| rust_1ae13a8b7a466222(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1AE13A8B7A466222.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1ae13a8b7a466222(regime);
                    bencher.iter(|| reference_1ae13a8b7a466222(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CFACE9D632182D46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cface9d632182d46(regime);
                    bencher.iter(|| native_cface9d632182d46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CFACE9D632182D46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cface9d632182d46(regime);
                    bencher.iter(|| rust_cface9d632182d46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CFACE9D632182D46.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cface9d632182d46(regime);
                    bencher.iter(|| reference_cface9d632182d46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1A864C584729CC5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1a864c584729cc5f(regime);
                    bencher.iter(|| rust_1a864c584729cc5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1A864C584729CC5F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1a864c584729cc5f(regime);
                    bencher.iter(|| reference_1a864c584729cc5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0C84D93D1B984272.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0c84d93d1b984272(regime);
                    bencher.iter(|| native_0c84d93d1b984272(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0C84D93D1B984272.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0c84d93d1b984272(regime);
                    bencher.iter(|| rust_0c84d93d1b984272(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0C84D93D1B984272.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0c84d93d1b984272(regime);
                    bencher.iter(|| reference_0c84d93d1b984272(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C7A38FC45C4F9715.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c7a38fc45c4f9715(regime);
                    bencher.iter(|| native_c7a38fc45c4f9715(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C7A38FC45C4F9715.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c7a38fc45c4f9715(regime);
                    bencher.iter(|| rust_c7a38fc45c4f9715(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C7A38FC45C4F9715.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c7a38fc45c4f9715(regime);
                    bencher.iter(|| reference_c7a38fc45c4f9715(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_702879C9E7D7D66E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_702879c9e7d7d66e(regime);
                    bencher.iter(|| native_702879c9e7d7d66e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_702879C9E7D7D66E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_702879c9e7d7d66e(regime);
                    bencher.iter(|| rust_702879c9e7d7d66e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_702879C9E7D7D66E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_702879c9e7d7d66e(regime);
                    bencher.iter(|| reference_702879c9e7d7d66e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_66D6E7839194CD23.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_66d6e7839194cd23(regime);
                    bencher.iter(|| native_66d6e7839194cd23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_66D6E7839194CD23.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_66d6e7839194cd23(regime);
                    bencher.iter(|| rust_66d6e7839194cd23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_66D6E7839194CD23.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_66d6e7839194cd23(regime);
                    bencher.iter(|| reference_66d6e7839194cd23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A982F7E4C14795BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a982f7e4c14795bf(regime);
                    bencher.iter(|| native_a982f7e4c14795bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A982F7E4C14795BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a982f7e4c14795bf(regime);
                    bencher.iter(|| rust_a982f7e4c14795bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A982F7E4C14795BF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a982f7e4c14795bf(regime);
                    bencher.iter(|| reference_a982f7e4c14795bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_171D660489A4A831.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_171d660489a4a831(regime);
                    bencher.iter(|| native_171d660489a4a831(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_171D660489A4A831.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_171d660489a4a831(regime);
                    bencher.iter(|| rust_171d660489a4a831(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_171D660489A4A831.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_171d660489a4a831(regime);
                    bencher.iter(|| reference_171d660489a4a831(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_534AD7480AF07D8B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_534ad7480af07d8b(regime);
                    bencher.iter(|| native_534ad7480af07d8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_534AD7480AF07D8B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_534ad7480af07d8b(regime);
                    bencher.iter(|| rust_534ad7480af07d8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_534AD7480AF07D8B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_534ad7480af07d8b(regime);
                    bencher.iter(|| reference_534ad7480af07d8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_10AD8DBAF629F703.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_10ad8dbaf629f703(regime);
                    bencher.iter(|| native_10ad8dbaf629f703(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_10AD8DBAF629F703.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_10ad8dbaf629f703(regime);
                    bencher.iter(|| rust_10ad8dbaf629f703(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_10AD8DBAF629F703.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_10ad8dbaf629f703(regime);
                    bencher.iter(|| reference_10ad8dbaf629f703(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_381D6F721FA15C4D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_381d6f721fa15c4d(regime);
                    bencher.iter(|| native_381d6f721fa15c4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_381D6F721FA15C4D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_381d6f721fa15c4d(regime);
                    bencher.iter(|| rust_381d6f721fa15c4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_381D6F721FA15C4D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_381d6f721fa15c4d(regime);
                    bencher.iter(|| reference_381d6f721fa15c4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0D35440D9B645720.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0d35440d9b645720(regime);
                    bencher.iter(|| native_0d35440d9b645720(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0D35440D9B645720.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0d35440d9b645720(regime);
                    bencher.iter(|| rust_0d35440d9b645720(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0D35440D9B645720.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0d35440d9b645720(regime);
                    bencher.iter(|| reference_0d35440d9b645720(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0B66EAE5815FD38B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0b66eae5815fd38b(regime);
                    bencher.iter(|| rust_0b66eae5815fd38b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0B66EAE5815FD38B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0b66eae5815fd38b(regime);
                    bencher.iter(|| reference_0b66eae5815fd38b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E706AD0F9D33A831.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e706ad0f9d33a831(regime);
                    bencher.iter(|| native_e706ad0f9d33a831(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E706AD0F9D33A831.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e706ad0f9d33a831(regime);
                    bencher.iter(|| rust_e706ad0f9d33a831(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E706AD0F9D33A831.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e706ad0f9d33a831(regime);
                    bencher.iter(|| reference_e706ad0f9d33a831(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CA9A8C750FF0BD4E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ca9a8c750ff0bd4e(regime);
                    bencher.iter(|| native_ca9a8c750ff0bd4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CA9A8C750FF0BD4E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ca9a8c750ff0bd4e(regime);
                    bencher.iter(|| rust_ca9a8c750ff0bd4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA9A8C750FF0BD4E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca9a8c750ff0bd4e(regime);
                    bencher.iter(|| reference_ca9a8c750ff0bd4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F0EE76020F9C52D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f0ee76020f9c52d3(regime);
                    bencher.iter(|| native_f0ee76020f9c52d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F0EE76020F9C52D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f0ee76020f9c52d3(regime);
                    bencher.iter(|| rust_f0ee76020f9c52d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F0EE76020F9C52D3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f0ee76020f9c52d3(regime);
                    bencher.iter(|| reference_f0ee76020f9c52d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5A9637095C61C2AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5a9637095c61c2ab(regime);
                    bencher.iter(|| native_5a9637095c61c2ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5A9637095C61C2AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5a9637095c61c2ab(regime);
                    bencher.iter(|| rust_5a9637095c61c2ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5A9637095C61C2AB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5a9637095c61c2ab(regime);
                    bencher.iter(|| reference_5a9637095c61c2ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E2FEEED6D85AEB7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e2feeed6d85aeb7c(regime);
                    bencher.iter(|| rust_e2feeed6d85aeb7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E2FEEED6D85AEB7C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e2feeed6d85aeb7c(regime);
                    bencher.iter(|| reference_e2feeed6d85aeb7c(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_2FF048D7FC400B1D , RUST_2FF048D7FC400B1D , REFERENCE_2FF048D7FC400B1D , NATIVE_5F60BCF431AE9FB7 , RUST_5F60BCF431AE9FB7 , REFERENCE_5F60BCF431AE9FB7 , NATIVE_1C0933AE5130E5D0 , RUST_1C0933AE5130E5D0 , REFERENCE_1C0933AE5130E5D0 , NATIVE_08900C3C36D5FBD3 , RUST_08900C3C36D5FBD3 , REFERENCE_08900C3C36D5FBD3 , NATIVE_E9113FFBD14D1359 , RUST_E9113FFBD14D1359 , REFERENCE_E9113FFBD14D1359 , NATIVE_EE3D3011B3A01A2A , RUST_EE3D3011B3A01A2A , REFERENCE_EE3D3011B3A01A2A , NATIVE_668A7C60337DB3C3 , RUST_668A7C60337DB3C3 , REFERENCE_668A7C60337DB3C3 , NATIVE_18BBE3D04E55ACD6 , RUST_18BBE3D04E55ACD6 , REFERENCE_18BBE3D04E55ACD6 , NATIVE_0D0004E2CD90130D , RUST_0D0004E2CD90130D , REFERENCE_0D0004E2CD90130D , NATIVE_E5E4C7CFFFCA58AE , RUST_E5E4C7CFFFCA58AE , REFERENCE_E5E4C7CFFFCA58AE , NATIVE_A7630D56CCFD83E1 , RUST_A7630D56CCFD83E1 , REFERENCE_A7630D56CCFD83E1 , NATIVE_330DE1B975F2045B , RUST_330DE1B975F2045B , REFERENCE_330DE1B975F2045B , NATIVE_BC803157323AFDF6 , RUST_BC803157323AFDF6 , REFERENCE_BC803157323AFDF6 , NATIVE_1AE13A8B7A466222 , RUST_1AE13A8B7A466222 , REFERENCE_1AE13A8B7A466222 , NATIVE_CFACE9D632182D46 , RUST_CFACE9D632182D46 , REFERENCE_CFACE9D632182D46 , RUST_1A864C584729CC5F , REFERENCE_1A864C584729CC5F , NATIVE_0C84D93D1B984272 , RUST_0C84D93D1B984272 , REFERENCE_0C84D93D1B984272 , NATIVE_C7A38FC45C4F9715 , RUST_C7A38FC45C4F9715 , REFERENCE_C7A38FC45C4F9715 , NATIVE_702879C9E7D7D66E , RUST_702879C9E7D7D66E , REFERENCE_702879C9E7D7D66E , NATIVE_66D6E7839194CD23 , RUST_66D6E7839194CD23 , REFERENCE_66D6E7839194CD23 , NATIVE_A982F7E4C14795BF , RUST_A982F7E4C14795BF , REFERENCE_A982F7E4C14795BF , NATIVE_171D660489A4A831 , RUST_171D660489A4A831 , REFERENCE_171D660489A4A831 , NATIVE_534AD7480AF07D8B , RUST_534AD7480AF07D8B , REFERENCE_534AD7480AF07D8B , NATIVE_10AD8DBAF629F703 , RUST_10AD8DBAF629F703 , REFERENCE_10AD8DBAF629F703 , NATIVE_381D6F721FA15C4D , RUST_381D6F721FA15C4D , REFERENCE_381D6F721FA15C4D , NATIVE_0D35440D9B645720 , RUST_0D35440D9B645720 , REFERENCE_0D35440D9B645720 , RUST_0B66EAE5815FD38B , REFERENCE_0B66EAE5815FD38B , NATIVE_E706AD0F9D33A831 , RUST_E706AD0F9D33A831 , REFERENCE_E706AD0F9D33A831 , NATIVE_CA9A8C750FF0BD4E , RUST_CA9A8C750FF0BD4E , REFERENCE_CA9A8C750FF0BD4E , NATIVE_F0EE76020F9C52D3 , RUST_F0EE76020F9C52D3 , REFERENCE_F0EE76020F9C52D3 , NATIVE_5A9637095C61C2AB , RUST_5A9637095C61C2AB , REFERENCE_5A9637095C61C2AB , RUST_E2FEEED6D85AEB7C , REFERENCE_E2FEEED6D85AEB7C] , } , } ,);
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
