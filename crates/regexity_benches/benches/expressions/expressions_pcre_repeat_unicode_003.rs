//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_003";
regexity::regex!(Native0, "(.+)\\\\[a-zA-Z0-9]+", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(.+)\\\\[a-zA-Z0-9]+", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(?<module_name>.+)-\\d+", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(?<module_name>.+)-\\d+", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "(\\w+) \\s* ; \\s* /\\* \\s* __DEFAULT__",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "(\\w+) \\s* ; \\s* /\\* \\s* __DEFAULT__",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(\\d+)-0*(\\d+?)-0*(\\d+?)", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(\\d+)-0*(\\d+?)-0*(\\d+?)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(\\d+), ?(\\d+), ?(\\d+)", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(\\d+), ?(\\d+), ?(\\d+)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "([0-7]{6})\\s", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "([0-7]{6})\\s", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "(\\d{1,3})\\D?", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(\\d{1,3})\\D?", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(\\d{1,2})-(\\d{1,2})-(\\d{4,})", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(\\d{1,2})-(\\d{1,2})-(\\d{4,})", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(\\d{1,2})/(\\d{1,2})/(\\d{4,})", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(\\d{1,2})/(\\d{1,2})/(\\d{4,})", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "(\\d{1,3})°(\\d{1,2})'(\\d{1,2}[\\.\\d]{0,6})\"[NESW]",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "(\\d{1,3})°(\\d{1,2})'(\\d{1,2}[\\.\\d]{0,6})\"[NESW]",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "(.*?)\\s+<(.*)>", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "(.*?)\\s+<(.*)>", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "(.*?)[\\r]{0,1}\\n", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "(.*?)[\\r]{0,1}\\n", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "(.*?)::([^(]+)", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "(.*?)::([^(]+)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "(.*?)\\[(\\S+):(\\S+)\\]", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "(.*?)\\[(\\S+):(\\S+)\\]", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "(.*?)\\[(.*)\\]", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "(.*?)\\[(.*)\\]", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "(.*?)\\.(csv)", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "(.*?)\\.(csv)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "([^\"]*)(\".+?\")([^\"]*)", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "([^\"]*)(\".+?\")([^\"]*)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "(.*)[\\.\\-\\_](.*)", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "(.*)[\\.\\-\\_](.*)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "(\\d*)\\s*\\[\\s", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "(\\d*)\\s*\\[\\s", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "(.*)@([a-z0-9\\.\\-\\[\\]\\:]+)", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "(.*)@([a-z0-9\\.\\-\\[\\]\\:]+)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "(\\s*)use (.+)", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "(\\s*)use (.+)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "(.*)- Trace:(.*)", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "(.*)- Trace:(.*)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "(.*)'(.*)'(.*)", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "(.*)'(.*)'(.*)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "(.*)<text-right>.+</text-right>(.*)",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "(.*)<text-right>.+</text-right>(.*)",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "([\\$\\@%&*]?)(\\w+)'(\\w+)", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "([\\$\\@%&*]?)(\\w+)'(\\w+)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "([^:])(\\/{2,})", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "([^:])(\\/{2,})", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "(Watch)(\\d+,\\d+)", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "(Watch)(\\d+,\\d+)", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "(run)(\\s+)([a-z_]+)", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "(run)(\\s+)([a-z_]+)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "(run)(\\s+)(say)", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "(run)(\\s+)(say)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "(Kinoma)(\\d+)", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "(Kinoma)(\\d+)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "(Pingdom\\.com_bot_version_)(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "(Pingdom\\.com_bot_version_)(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "(Watch)(\\d+),(\\d+)", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "(Watch)(\\d+),(\\d+)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 713usize,
        id: "46df3a274fbdc6ea",
        pattern: "(.+)\\\\[a-zA-Z0-9]+",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/lib/Drupal/Component/ProxyBuilder/ProxyBuilder.php",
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
        index: 1343usize,
        id: "034072e9f72ec922",
        pattern: "(?<module_name>.+)-\\d+",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/livecheck/strategy/xorg.rb",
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
        index: 2851usize,
        id: "09747244997f55d4",
        pattern: "(\\w+) \\s* ; \\s* /\\* \\s* __DEFAULT__",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/regen_perly.pl",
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
        index: 2736usize,
        id: "f47d8c9a102e3ecb",
        pattern: "(\\d+)-0*(\\d+?)-0*(\\d+?)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/Util.pm",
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
        index: 2732usize,
        id: "70fd3454f326768f",
        pattern: "(\\d+), ?(\\d+), ?(\\d+)",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/lib/Drupal/Component/Utility/Color.php",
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
        index: 2315usize,
        id: "9a56eadf22df96d1",
        pattern: "([0-7]{6})\\s",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-cvsserver.perl",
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
        index: 2783usize,
        id: "f513ecb2fcdcc3d5",
        pattern: "(\\d{1,3})\\D?",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/testdist/MI-EUMM/inc/Module/Install.pm",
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
        index: 2777usize,
        id: "2e7df96ac64e70aa",
        pattern: "(\\d{1,2})-(\\d{1,2})-(\\d{4,})",
        engine: "Rust fancy-regex",
        url: "https://github.com/nushell/nushell/blob/cf5390edc58b54397b2461b083f3fbe4cecb9c56/crates/nu-command/src/strings/detect_type.rs#L156",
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
        index: 2778usize,
        id: "ab28dd71a5b6a332",
        pattern: "(\\d{1,2})/(\\d{1,2})/(\\d{4,})",
        engine: "Rust fancy-regex",
        url: "https://github.com/nushell/nushell/blob/cf5390edc58b54397b2461b083f3fbe4cecb9c56/crates/nu-command/src/strings/detect_type.rs#L153",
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
        index: 2784usize,
        id: "ecafdd4d5bd577ba",
        pattern: "(\\d{1,3})°(\\d{1,2})'(\\d{1,2}[\\.\\d]{0,6})\"[NESW]",
        engine: "PHP PCRE2",
        url: "https://github.com/laminas/laminas-validator/blob/2642e9c0d4d6bee64e87370992ddabe89ea131d7/src/GpsPoint.php",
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
        index: 688usize,
        id: "12f2aa49cc82b3c4",
        pattern: "(.*?)\\s+<(.*)>",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/perl/Git/SVN.pm",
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
        index: 682usize,
        id: "c3deadebd033b0c2",
        pattern: "(.*?)[\\r]{0,1}\\n",
        engine: "Perl Regexp",
        url: "https://github.com/sullo/nikto/blob/312645d873478a77986627ab1fc8cffe595e85d4/program/plugins/LW2.pm",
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
        index: 680usize,
        id: "b2436325d9199efb",
        pattern: "(.*?)::([^(]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/web/ErrorHandler.php",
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
        index: 686usize,
        id: "9b88ea94787fd1bf",
        pattern: "(.*?)\\[(\\S+):(\\S+)\\]",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/SeqIO/kegg.pm",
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
        index: 685usize,
        id: "7578a23bc4936476",
        pattern: "(.*?)\\[(.*)\\]",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/libraries/Form_validation.php",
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
        index: 684usize,
        id: "c050b7091fa5f8b0",
        pattern: "(.*?)\\.(csv)",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/src/Adapter/Converter/ExcelToCsvFileConverter.php",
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
        index: 2462usize,
        id: "ad886d257c9ab6b2",
        pattern: "([^\"]*)(\".+?\")([^\"]*)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/TreeIO/newick.pm",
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
        index: 656usize,
        id: "15b13c4c48ae5ff1",
        pattern: "(.*)[\\.\\-\\_](.*)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_addressbook.php",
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
        index: 2714usize,
        id: "b2c0a563ba087cfb",
        pattern: "(\\d*)\\s*\\[\\s",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Tools/Profile.pm",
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
        index: 653usize,
        id: "ebd7ee9a7f848533",
        pattern: "(.*)@([a-z0-9\\.\\-\\[\\]\\:]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_utils.php",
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
        index: 2829usize,
        id: "4252f2bb107a90f0",
        pattern: "(\\s*)use (.+)",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Development.php",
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
        index: 643usize,
        id: "2a9074072f675309",
        pattern: "(.*)- Trace:(.*)",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Helpers/LogViewer.php",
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
        index: 638usize,
        id: "4dc5d2d01ec0da12",
        pattern: "(.*)'(.*)'(.*)",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Http/HeaderUtility.php",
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
        index: 652usize,
        id: "590de021ec9a2fb3",
        pattern: "(.*)<text-right>.+</text-right>(.*)",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Console/Helper/TableHelper.php",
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
        index: 2395usize,
        id: "7fae50524ae15621",
        pattern: "([\\$\\@%&*]?)(\\w+)'(\\w+)",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/utils/pl2pm.PL",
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
        index: 2491usize,
        id: "f98e946fb5c1ae2c",
        pattern: "([^:])(\\/{2,})",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Uri.php",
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
        index: 2237usize,
        id: "516da533f4125cb8",
        pattern: "(Watch)(\\d+,\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 3180usize,
        id: "ac2fe3f0b0980b23",
        pattern: "(run)(\\s+)([a-z_]+)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/MinecraftCommands/syntax-mcfunction/blob/cb179b5cad5d5add8557f32bc77f2a714f409879/mcfunction.tmLanguage.json",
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
        index: 3181usize,
        id: "0391137df43134ea",
        pattern: "(run)(\\s+)(say)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/MinecraftCommands/syntax-mcfunction/blob/cb179b5cad5d5add8557f32bc77f2a714f409879/mcfunction.tmLanguage.json",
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
        index: 2001usize,
        id: "41685a5d99de3c57",
        pattern: "(Kinoma)(\\d+)",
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
        index: 2091usize,
        id: "6f84d206980cd977",
        pattern: "(Pingdom\\.com_bot_version_)(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 2236usize,
        id: "d90d160b2b0405fb",
        pattern: "(Watch)(\\d+),(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
    fn setup_native_46df3a274fbdc6ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_46DF3A274FBDC6EA,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_46df3a274fbdc6ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_46df3a274fbdc6ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_46df3a274fbdc6ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_46df3a274fbdc6ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_46df3a274fbdc6ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_46df3a274fbdc6ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_46df3a274fbdc6ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_46df3a274fbdc6ea)]
    #[bench::zero_run(args = (7usize), setup = setup_native_46df3a274fbdc6ea)]
    #[bench::space_run(args = (8usize), setup = setup_native_46df3a274fbdc6ea)]
    #[bench::newline_run(args = (9usize), setup = setup_native_46df3a274fbdc6ea)]
    #[bench::alternating(args = (10usize), setup = setup_native_46df3a274fbdc6ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_46df3a274fbdc6ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_46df3a274fbdc6ea)]
    fn native_46df3a274fbdc6ea(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_46df3a274fbdc6ea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_46df3a274fbdc6ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_46DF3A274FBDC6EA,
        GROUP_NAME,
        "count_rust_a_za_z0_9_46df3a274fbdc6ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_46df3a274fbdc6ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_46df3a274fbdc6ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_46df3a274fbdc6ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_46df3a274fbdc6ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_46df3a274fbdc6ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_46df3a274fbdc6ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_46df3a274fbdc6ea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_46df3a274fbdc6ea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_46df3a274fbdc6ea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_46df3a274fbdc6ea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_46df3a274fbdc6ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_46df3a274fbdc6ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_46df3a274fbdc6ea)]
    fn rust_46df3a274fbdc6ea(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_46df3a274fbdc6ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_46df3a274fbdc6ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_46DF3A274FBDC6EA,
        GROUP_NAME,
        "count_rust_a_za_z0_9_46df3a274fbdc6ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_46df3a274fbdc6ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_46df3a274fbdc6ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_46df3a274fbdc6ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_46df3a274fbdc6ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_46df3a274fbdc6ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_46df3a274fbdc6ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_46df3a274fbdc6ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_46df3a274fbdc6ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_46df3a274fbdc6ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_46df3a274fbdc6ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_46df3a274fbdc6ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_46df3a274fbdc6ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_46df3a274fbdc6ea)]
    fn reference_46df3a274fbdc6ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_46df3a274fbdc6ea"
        );
        std::hint::black_box(result)
    }
    fn setup_native_034072e9f72ec922(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_034072E9F72EC922,
        GROUP_NAME,
        "count_pcre_module_name_d_034072e9f72ec922"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_034072e9f72ec922)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_034072e9f72ec922)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_034072e9f72ec922)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_034072e9f72ec922)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_034072e9f72ec922)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_034072e9f72ec922)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_034072e9f72ec922)]
    #[bench::zero_run(args = (7usize), setup = setup_native_034072e9f72ec922)]
    #[bench::space_run(args = (8usize), setup = setup_native_034072e9f72ec922)]
    #[bench::newline_run(args = (9usize), setup = setup_native_034072e9f72ec922)]
    #[bench::alternating(args = (10usize), setup = setup_native_034072e9f72ec922)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_034072e9f72ec922)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_034072e9f72ec922)]
    fn native_034072e9f72ec922(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_034072e9f72ec922"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_034072e9f72ec922(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_034072E9F72EC922,
        GROUP_NAME,
        "count_rust_module_name_d_034072e9f72ec922"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_034072e9f72ec922)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_034072e9f72ec922)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_034072e9f72ec922)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_034072e9f72ec922)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_034072e9f72ec922)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_034072e9f72ec922)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_034072e9f72ec922)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_034072e9f72ec922)]
    #[bench::space_run(args = (8usize), setup = setup_rust_034072e9f72ec922)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_034072e9f72ec922)]
    #[bench::alternating(args = (10usize), setup = setup_rust_034072e9f72ec922)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_034072e9f72ec922)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_034072e9f72ec922)]
    fn rust_034072e9f72ec922(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_034072e9f72ec922"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_034072e9f72ec922(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_034072E9F72EC922,
        GROUP_NAME,
        "count_rust_module_name_d_034072e9f72ec922"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_034072e9f72ec922)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_034072e9f72ec922)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_034072e9f72ec922)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_034072e9f72ec922)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_034072e9f72ec922)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_034072e9f72ec922)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_034072e9f72ec922)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_034072e9f72ec922)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_034072e9f72ec922)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_034072e9f72ec922)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_034072e9f72ec922)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_034072e9f72ec922)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_034072e9f72ec922)]
    fn reference_034072e9f72ec922(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_034072e9f72ec922"
        );
        std::hint::black_box(result)
    }
    fn setup_native_09747244997f55d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_09747244997F55D4,
        GROUP_NAME,
        "count_pcre_w_s_s_s_09747244997f55d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_09747244997f55d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_09747244997f55d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_09747244997f55d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_09747244997f55d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_09747244997f55d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_09747244997f55d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_09747244997f55d4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_09747244997f55d4)]
    #[bench::space_run(args = (8usize), setup = setup_native_09747244997f55d4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_09747244997f55d4)]
    #[bench::alternating(args = (10usize), setup = setup_native_09747244997f55d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_09747244997f55d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_09747244997f55d4)]
    fn native_09747244997f55d4(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_09747244997f55d4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09747244997f55d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_09747244997F55D4,
        GROUP_NAME,
        "count_rust_w_s_s_s_09747244997f55d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_09747244997f55d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09747244997f55d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09747244997f55d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09747244997f55d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09747244997f55d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09747244997f55d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09747244997f55d4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09747244997f55d4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09747244997f55d4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09747244997f55d4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09747244997f55d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09747244997f55d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09747244997f55d4)]
    fn rust_09747244997f55d4(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09747244997f55d4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09747244997f55d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09747244997F55D4,
        GROUP_NAME,
        "count_rust_w_s_s_s_09747244997f55d4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09747244997f55d4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09747244997f55d4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09747244997f55d4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09747244997f55d4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09747244997f55d4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09747244997f55d4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09747244997f55d4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09747244997f55d4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09747244997f55d4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09747244997f55d4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09747244997f55d4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09747244997f55d4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09747244997f55d4)]
    fn reference_09747244997f55d4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09747244997f55d4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f47d8c9a102e3ecb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F47D8C9A102E3ECB,
        GROUP_NAME,
        "count_pcre_d_0_d_0_f47d8c9a102e3ecb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f47d8c9a102e3ecb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f47d8c9a102e3ecb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f47d8c9a102e3ecb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f47d8c9a102e3ecb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f47d8c9a102e3ecb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f47d8c9a102e3ecb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f47d8c9a102e3ecb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f47d8c9a102e3ecb)]
    #[bench::space_run(args = (8usize), setup = setup_native_f47d8c9a102e3ecb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f47d8c9a102e3ecb)]
    #[bench::alternating(args = (10usize), setup = setup_native_f47d8c9a102e3ecb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f47d8c9a102e3ecb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f47d8c9a102e3ecb)]
    fn native_f47d8c9a102e3ecb(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f47d8c9a102e3ecb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f47d8c9a102e3ecb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F47D8C9A102E3ECB,
        GROUP_NAME,
        "count_rust_d_0_d_0_f47d8c9a102e3ecb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f47d8c9a102e3ecb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f47d8c9a102e3ecb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f47d8c9a102e3ecb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f47d8c9a102e3ecb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f47d8c9a102e3ecb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f47d8c9a102e3ecb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f47d8c9a102e3ecb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f47d8c9a102e3ecb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f47d8c9a102e3ecb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f47d8c9a102e3ecb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f47d8c9a102e3ecb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f47d8c9a102e3ecb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f47d8c9a102e3ecb)]
    fn rust_f47d8c9a102e3ecb(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f47d8c9a102e3ecb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f47d8c9a102e3ecb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F47D8C9A102E3ECB,
        GROUP_NAME,
        "count_rust_d_0_d_0_f47d8c9a102e3ecb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f47d8c9a102e3ecb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f47d8c9a102e3ecb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f47d8c9a102e3ecb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f47d8c9a102e3ecb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f47d8c9a102e3ecb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f47d8c9a102e3ecb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f47d8c9a102e3ecb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f47d8c9a102e3ecb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f47d8c9a102e3ecb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f47d8c9a102e3ecb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f47d8c9a102e3ecb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f47d8c9a102e3ecb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f47d8c9a102e3ecb)]
    fn reference_f47d8c9a102e3ecb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f47d8c9a102e3ecb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_70fd3454f326768f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_70FD3454F326768F,
        GROUP_NAME,
        "count_pcre_d_d_d_70fd3454f326768f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_70fd3454f326768f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_70fd3454f326768f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_70fd3454f326768f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_70fd3454f326768f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_70fd3454f326768f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_70fd3454f326768f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_70fd3454f326768f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_70fd3454f326768f)]
    #[bench::space_run(args = (8usize), setup = setup_native_70fd3454f326768f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_70fd3454f326768f)]
    #[bench::alternating(args = (10usize), setup = setup_native_70fd3454f326768f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_70fd3454f326768f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_70fd3454f326768f)]
    fn native_70fd3454f326768f(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_70fd3454f326768f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_70fd3454f326768f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_70FD3454F326768F, GROUP_NAME, "count_rust_d_d_d_70fd3454f326768f")]
    #[bench::empty(args = (0usize), setup = setup_rust_70fd3454f326768f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_70fd3454f326768f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_70fd3454f326768f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_70fd3454f326768f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_70fd3454f326768f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_70fd3454f326768f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_70fd3454f326768f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_70fd3454f326768f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_70fd3454f326768f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_70fd3454f326768f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_70fd3454f326768f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_70fd3454f326768f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_70fd3454f326768f)]
    fn rust_70fd3454f326768f(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_70fd3454f326768f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_70fd3454f326768f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_70FD3454F326768F,
        GROUP_NAME,
        "count_rust_d_d_d_70fd3454f326768f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_70fd3454f326768f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_70fd3454f326768f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_70fd3454f326768f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_70fd3454f326768f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_70fd3454f326768f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_70fd3454f326768f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_70fd3454f326768f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_70fd3454f326768f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_70fd3454f326768f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_70fd3454f326768f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_70fd3454f326768f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_70fd3454f326768f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_70fd3454f326768f)]
    fn reference_70fd3454f326768f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_70fd3454f326768f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9a56eadf22df96d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9A56EADF22DF96D1,
        GROUP_NAME,
        "count_pcre_0_7_6_s_9a56eadf22df96d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9a56eadf22df96d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9a56eadf22df96d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9a56eadf22df96d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9a56eadf22df96d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9a56eadf22df96d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9a56eadf22df96d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9a56eadf22df96d1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9a56eadf22df96d1)]
    #[bench::space_run(args = (8usize), setup = setup_native_9a56eadf22df96d1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9a56eadf22df96d1)]
    #[bench::alternating(args = (10usize), setup = setup_native_9a56eadf22df96d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9a56eadf22df96d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9a56eadf22df96d1)]
    fn native_9a56eadf22df96d1(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9a56eadf22df96d1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9a56eadf22df96d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9A56EADF22DF96D1,
        GROUP_NAME,
        "count_rust_0_7_6_s_9a56eadf22df96d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9a56eadf22df96d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9a56eadf22df96d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9a56eadf22df96d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9a56eadf22df96d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9a56eadf22df96d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9a56eadf22df96d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9a56eadf22df96d1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9a56eadf22df96d1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9a56eadf22df96d1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9a56eadf22df96d1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9a56eadf22df96d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9a56eadf22df96d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9a56eadf22df96d1)]
    fn rust_9a56eadf22df96d1(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9a56eadf22df96d1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9a56eadf22df96d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9A56EADF22DF96D1,
        GROUP_NAME,
        "count_rust_0_7_6_s_9a56eadf22df96d1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9a56eadf22df96d1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9a56eadf22df96d1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9a56eadf22df96d1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9a56eadf22df96d1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9a56eadf22df96d1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9a56eadf22df96d1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9a56eadf22df96d1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9a56eadf22df96d1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9a56eadf22df96d1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9a56eadf22df96d1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9a56eadf22df96d1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9a56eadf22df96d1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9a56eadf22df96d1)]
    fn reference_9a56eadf22df96d1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9a56eadf22df96d1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f513ecb2fcdcc3d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F513ECB2FCDCC3D5,
        GROUP_NAME,
        "count_pcre_d_1_3_d_f513ecb2fcdcc3d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f513ecb2fcdcc3d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f513ecb2fcdcc3d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f513ecb2fcdcc3d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f513ecb2fcdcc3d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f513ecb2fcdcc3d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f513ecb2fcdcc3d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f513ecb2fcdcc3d5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f513ecb2fcdcc3d5)]
    #[bench::space_run(args = (8usize), setup = setup_native_f513ecb2fcdcc3d5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f513ecb2fcdcc3d5)]
    #[bench::alternating(args = (10usize), setup = setup_native_f513ecb2fcdcc3d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f513ecb2fcdcc3d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f513ecb2fcdcc3d5)]
    fn native_f513ecb2fcdcc3d5(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f513ecb2fcdcc3d5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f513ecb2fcdcc3d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F513ECB2FCDCC3D5,
        GROUP_NAME,
        "count_rust_d_1_3_d_f513ecb2fcdcc3d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f513ecb2fcdcc3d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f513ecb2fcdcc3d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f513ecb2fcdcc3d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f513ecb2fcdcc3d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f513ecb2fcdcc3d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f513ecb2fcdcc3d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f513ecb2fcdcc3d5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f513ecb2fcdcc3d5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f513ecb2fcdcc3d5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f513ecb2fcdcc3d5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f513ecb2fcdcc3d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f513ecb2fcdcc3d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f513ecb2fcdcc3d5)]
    fn rust_f513ecb2fcdcc3d5(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f513ecb2fcdcc3d5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f513ecb2fcdcc3d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F513ECB2FCDCC3D5,
        GROUP_NAME,
        "count_rust_d_1_3_d_f513ecb2fcdcc3d5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f513ecb2fcdcc3d5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f513ecb2fcdcc3d5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f513ecb2fcdcc3d5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f513ecb2fcdcc3d5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f513ecb2fcdcc3d5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f513ecb2fcdcc3d5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f513ecb2fcdcc3d5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f513ecb2fcdcc3d5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f513ecb2fcdcc3d5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f513ecb2fcdcc3d5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f513ecb2fcdcc3d5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f513ecb2fcdcc3d5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f513ecb2fcdcc3d5)]
    fn reference_f513ecb2fcdcc3d5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f513ecb2fcdcc3d5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2e7df96ac64e70aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2E7DF96AC64E70AA,
        GROUP_NAME,
        "count_pcre_d_1_2_d_2e7df96ac64e70aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2e7df96ac64e70aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2e7df96ac64e70aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2e7df96ac64e70aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2e7df96ac64e70aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2e7df96ac64e70aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2e7df96ac64e70aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2e7df96ac64e70aa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2e7df96ac64e70aa)]
    #[bench::space_run(args = (8usize), setup = setup_native_2e7df96ac64e70aa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2e7df96ac64e70aa)]
    #[bench::alternating(args = (10usize), setup = setup_native_2e7df96ac64e70aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2e7df96ac64e70aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2e7df96ac64e70aa)]
    fn native_2e7df96ac64e70aa(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2e7df96ac64e70aa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2e7df96ac64e70aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2E7DF96AC64E70AA,
        GROUP_NAME,
        "count_rust_d_1_2_d_2e7df96ac64e70aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2e7df96ac64e70aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2e7df96ac64e70aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2e7df96ac64e70aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2e7df96ac64e70aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2e7df96ac64e70aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2e7df96ac64e70aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2e7df96ac64e70aa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2e7df96ac64e70aa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2e7df96ac64e70aa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2e7df96ac64e70aa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2e7df96ac64e70aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2e7df96ac64e70aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2e7df96ac64e70aa)]
    fn rust_2e7df96ac64e70aa(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2e7df96ac64e70aa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2e7df96ac64e70aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2E7DF96AC64E70AA,
        GROUP_NAME,
        "count_rust_d_1_2_d_2e7df96ac64e70aa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2e7df96ac64e70aa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2e7df96ac64e70aa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2e7df96ac64e70aa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2e7df96ac64e70aa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2e7df96ac64e70aa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2e7df96ac64e70aa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2e7df96ac64e70aa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2e7df96ac64e70aa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2e7df96ac64e70aa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2e7df96ac64e70aa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2e7df96ac64e70aa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2e7df96ac64e70aa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2e7df96ac64e70aa)]
    fn reference_2e7df96ac64e70aa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2e7df96ac64e70aa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ab28dd71a5b6a332(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AB28DD71A5B6A332,
        GROUP_NAME,
        "count_pcre_d_1_2_d_ab28dd71a5b6a332"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ab28dd71a5b6a332)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ab28dd71a5b6a332)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ab28dd71a5b6a332)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ab28dd71a5b6a332)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ab28dd71a5b6a332)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ab28dd71a5b6a332)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ab28dd71a5b6a332)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ab28dd71a5b6a332)]
    #[bench::space_run(args = (8usize), setup = setup_native_ab28dd71a5b6a332)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ab28dd71a5b6a332)]
    #[bench::alternating(args = (10usize), setup = setup_native_ab28dd71a5b6a332)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ab28dd71a5b6a332)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ab28dd71a5b6a332)]
    fn native_ab28dd71a5b6a332(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ab28dd71a5b6a332"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ab28dd71a5b6a332(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AB28DD71A5B6A332,
        GROUP_NAME,
        "count_rust_d_1_2_d_ab28dd71a5b6a332"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ab28dd71a5b6a332)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ab28dd71a5b6a332)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ab28dd71a5b6a332)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ab28dd71a5b6a332)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ab28dd71a5b6a332)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ab28dd71a5b6a332)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ab28dd71a5b6a332)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ab28dd71a5b6a332)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ab28dd71a5b6a332)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ab28dd71a5b6a332)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ab28dd71a5b6a332)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ab28dd71a5b6a332)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ab28dd71a5b6a332)]
    fn rust_ab28dd71a5b6a332(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ab28dd71a5b6a332"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ab28dd71a5b6a332(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AB28DD71A5B6A332,
        GROUP_NAME,
        "count_rust_d_1_2_d_ab28dd71a5b6a332"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ab28dd71a5b6a332)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ab28dd71a5b6a332)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ab28dd71a5b6a332)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ab28dd71a5b6a332)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ab28dd71a5b6a332)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ab28dd71a5b6a332)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ab28dd71a5b6a332)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ab28dd71a5b6a332)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ab28dd71a5b6a332)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ab28dd71a5b6a332)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ab28dd71a5b6a332)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ab28dd71a5b6a332)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ab28dd71a5b6a332)]
    fn reference_ab28dd71a5b6a332(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ab28dd71a5b6a332"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ecafdd4d5bd577ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ECAFDD4D5BD577BA,
        GROUP_NAME,
        "count_pcre_d_1_3_d_ecafdd4d5bd577ba"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ecafdd4d5bd577ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ecafdd4d5bd577ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ecafdd4d5bd577ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ecafdd4d5bd577ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ecafdd4d5bd577ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ecafdd4d5bd577ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ecafdd4d5bd577ba)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ecafdd4d5bd577ba)]
    #[bench::space_run(args = (8usize), setup = setup_native_ecafdd4d5bd577ba)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ecafdd4d5bd577ba)]
    #[bench::alternating(args = (10usize), setup = setup_native_ecafdd4d5bd577ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ecafdd4d5bd577ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ecafdd4d5bd577ba)]
    fn native_ecafdd4d5bd577ba(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ecafdd4d5bd577ba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ecafdd4d5bd577ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ECAFDD4D5BD577BA,
        GROUP_NAME,
        "count_rust_d_1_3_d_ecafdd4d5bd577ba"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ecafdd4d5bd577ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ecafdd4d5bd577ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ecafdd4d5bd577ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ecafdd4d5bd577ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ecafdd4d5bd577ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ecafdd4d5bd577ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ecafdd4d5bd577ba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ecafdd4d5bd577ba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ecafdd4d5bd577ba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ecafdd4d5bd577ba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ecafdd4d5bd577ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ecafdd4d5bd577ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ecafdd4d5bd577ba)]
    fn rust_ecafdd4d5bd577ba(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ecafdd4d5bd577ba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ecafdd4d5bd577ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ECAFDD4D5BD577BA,
        GROUP_NAME,
        "count_rust_d_1_3_d_ecafdd4d5bd577ba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ecafdd4d5bd577ba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ecafdd4d5bd577ba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ecafdd4d5bd577ba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ecafdd4d5bd577ba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ecafdd4d5bd577ba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ecafdd4d5bd577ba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ecafdd4d5bd577ba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ecafdd4d5bd577ba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ecafdd4d5bd577ba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ecafdd4d5bd577ba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ecafdd4d5bd577ba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ecafdd4d5bd577ba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ecafdd4d5bd577ba)]
    fn reference_ecafdd4d5bd577ba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ecafdd4d5bd577ba"
        );
        std::hint::black_box(result)
    }
    fn setup_native_12f2aa49cc82b3c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_12F2AA49CC82B3C4, GROUP_NAME, "count_pcre_s_12f2aa49cc82b3c4")]
    #[bench::empty(args = (0usize), setup = setup_native_12f2aa49cc82b3c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_12f2aa49cc82b3c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_12f2aa49cc82b3c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_12f2aa49cc82b3c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_12f2aa49cc82b3c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_12f2aa49cc82b3c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_12f2aa49cc82b3c4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_12f2aa49cc82b3c4)]
    #[bench::space_run(args = (8usize), setup = setup_native_12f2aa49cc82b3c4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_12f2aa49cc82b3c4)]
    #[bench::alternating(args = (10usize), setup = setup_native_12f2aa49cc82b3c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_12f2aa49cc82b3c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_12f2aa49cc82b3c4)]
    fn native_12f2aa49cc82b3c4(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_12f2aa49cc82b3c4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_12f2aa49cc82b3c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_12F2AA49CC82B3C4, GROUP_NAME, "count_rust_s_12f2aa49cc82b3c4")]
    #[bench::empty(args = (0usize), setup = setup_rust_12f2aa49cc82b3c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_12f2aa49cc82b3c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_12f2aa49cc82b3c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_12f2aa49cc82b3c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_12f2aa49cc82b3c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_12f2aa49cc82b3c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_12f2aa49cc82b3c4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_12f2aa49cc82b3c4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_12f2aa49cc82b3c4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_12f2aa49cc82b3c4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_12f2aa49cc82b3c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_12f2aa49cc82b3c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_12f2aa49cc82b3c4)]
    fn rust_12f2aa49cc82b3c4(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_12f2aa49cc82b3c4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_12f2aa49cc82b3c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_12F2AA49CC82B3C4,
        GROUP_NAME,
        "count_rust_s_12f2aa49cc82b3c4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_12f2aa49cc82b3c4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_12f2aa49cc82b3c4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_12f2aa49cc82b3c4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_12f2aa49cc82b3c4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_12f2aa49cc82b3c4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_12f2aa49cc82b3c4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_12f2aa49cc82b3c4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_12f2aa49cc82b3c4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_12f2aa49cc82b3c4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_12f2aa49cc82b3c4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_12f2aa49cc82b3c4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_12f2aa49cc82b3c4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_12f2aa49cc82b3c4)]
    fn reference_12f2aa49cc82b3c4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_12f2aa49cc82b3c4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c3deadebd033b0c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C3DEADEBD033B0C2,
        GROUP_NAME,
        "count_pcre_r_0_1_n_c3deadebd033b0c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c3deadebd033b0c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c3deadebd033b0c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c3deadebd033b0c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c3deadebd033b0c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c3deadebd033b0c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c3deadebd033b0c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c3deadebd033b0c2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c3deadebd033b0c2)]
    #[bench::space_run(args = (8usize), setup = setup_native_c3deadebd033b0c2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c3deadebd033b0c2)]
    #[bench::alternating(args = (10usize), setup = setup_native_c3deadebd033b0c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c3deadebd033b0c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c3deadebd033b0c2)]
    fn native_c3deadebd033b0c2(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c3deadebd033b0c2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c3deadebd033b0c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C3DEADEBD033B0C2,
        GROUP_NAME,
        "count_rust_r_0_1_n_c3deadebd033b0c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c3deadebd033b0c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c3deadebd033b0c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c3deadebd033b0c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c3deadebd033b0c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c3deadebd033b0c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c3deadebd033b0c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c3deadebd033b0c2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c3deadebd033b0c2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c3deadebd033b0c2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c3deadebd033b0c2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c3deadebd033b0c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c3deadebd033b0c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c3deadebd033b0c2)]
    fn rust_c3deadebd033b0c2(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c3deadebd033b0c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c3deadebd033b0c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C3DEADEBD033B0C2,
        GROUP_NAME,
        "count_rust_r_0_1_n_c3deadebd033b0c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c3deadebd033b0c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c3deadebd033b0c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c3deadebd033b0c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c3deadebd033b0c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c3deadebd033b0c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c3deadebd033b0c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c3deadebd033b0c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c3deadebd033b0c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c3deadebd033b0c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c3deadebd033b0c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c3deadebd033b0c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c3deadebd033b0c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c3deadebd033b0c2)]
    fn reference_c3deadebd033b0c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c3deadebd033b0c2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b2436325d9199efb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B2436325D9199EFB,
        GROUP_NAME,
        "count_pcre_pattern_b2436325d9199efb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b2436325d9199efb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b2436325d9199efb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b2436325d9199efb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b2436325d9199efb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b2436325d9199efb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b2436325d9199efb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b2436325d9199efb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b2436325d9199efb)]
    #[bench::space_run(args = (8usize), setup = setup_native_b2436325d9199efb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b2436325d9199efb)]
    #[bench::alternating(args = (10usize), setup = setup_native_b2436325d9199efb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b2436325d9199efb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b2436325d9199efb)]
    fn native_b2436325d9199efb(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b2436325d9199efb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b2436325d9199efb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B2436325D9199EFB,
        GROUP_NAME,
        "count_rust_pattern_b2436325d9199efb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b2436325d9199efb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b2436325d9199efb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b2436325d9199efb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b2436325d9199efb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b2436325d9199efb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b2436325d9199efb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b2436325d9199efb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b2436325d9199efb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b2436325d9199efb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b2436325d9199efb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b2436325d9199efb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b2436325d9199efb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b2436325d9199efb)]
    fn rust_b2436325d9199efb(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b2436325d9199efb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b2436325d9199efb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B2436325D9199EFB,
        GROUP_NAME,
        "count_rust_pattern_b2436325d9199efb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b2436325d9199efb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b2436325d9199efb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b2436325d9199efb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b2436325d9199efb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b2436325d9199efb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b2436325d9199efb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b2436325d9199efb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b2436325d9199efb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b2436325d9199efb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b2436325d9199efb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b2436325d9199efb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b2436325d9199efb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b2436325d9199efb)]
    fn reference_b2436325d9199efb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b2436325d9199efb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9b88ea94787fd1bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_9B88EA94787FD1BF, GROUP_NAME, "count_pcre_s_s_9b88ea94787fd1bf")]
    #[bench::empty(args = (0usize), setup = setup_native_9b88ea94787fd1bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9b88ea94787fd1bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9b88ea94787fd1bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9b88ea94787fd1bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9b88ea94787fd1bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9b88ea94787fd1bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9b88ea94787fd1bf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9b88ea94787fd1bf)]
    #[bench::space_run(args = (8usize), setup = setup_native_9b88ea94787fd1bf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9b88ea94787fd1bf)]
    #[bench::alternating(args = (10usize), setup = setup_native_9b88ea94787fd1bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9b88ea94787fd1bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9b88ea94787fd1bf)]
    fn native_9b88ea94787fd1bf(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9b88ea94787fd1bf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9b88ea94787fd1bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9B88EA94787FD1BF, GROUP_NAME, "count_rust_s_s_9b88ea94787fd1bf")]
    #[bench::empty(args = (0usize), setup = setup_rust_9b88ea94787fd1bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9b88ea94787fd1bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9b88ea94787fd1bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9b88ea94787fd1bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9b88ea94787fd1bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9b88ea94787fd1bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9b88ea94787fd1bf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9b88ea94787fd1bf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9b88ea94787fd1bf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9b88ea94787fd1bf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9b88ea94787fd1bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9b88ea94787fd1bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9b88ea94787fd1bf)]
    fn rust_9b88ea94787fd1bf(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9b88ea94787fd1bf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9b88ea94787fd1bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9B88EA94787FD1BF,
        GROUP_NAME,
        "count_rust_s_s_9b88ea94787fd1bf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9b88ea94787fd1bf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9b88ea94787fd1bf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9b88ea94787fd1bf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9b88ea94787fd1bf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9b88ea94787fd1bf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9b88ea94787fd1bf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9b88ea94787fd1bf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9b88ea94787fd1bf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9b88ea94787fd1bf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9b88ea94787fd1bf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9b88ea94787fd1bf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9b88ea94787fd1bf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9b88ea94787fd1bf)]
    fn reference_9b88ea94787fd1bf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9b88ea94787fd1bf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7578a23bc4936476(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7578A23BC4936476,
        GROUP_NAME,
        "count_pcre_pattern_7578a23bc4936476"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7578a23bc4936476)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7578a23bc4936476)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7578a23bc4936476)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7578a23bc4936476)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7578a23bc4936476)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7578a23bc4936476)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7578a23bc4936476)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7578a23bc4936476)]
    #[bench::space_run(args = (8usize), setup = setup_native_7578a23bc4936476)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7578a23bc4936476)]
    #[bench::alternating(args = (10usize), setup = setup_native_7578a23bc4936476)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7578a23bc4936476)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7578a23bc4936476)]
    fn native_7578a23bc4936476(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7578a23bc4936476"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7578a23bc4936476(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7578A23BC4936476,
        GROUP_NAME,
        "count_rust_pattern_7578a23bc4936476"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7578a23bc4936476)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7578a23bc4936476)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7578a23bc4936476)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7578a23bc4936476)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7578a23bc4936476)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7578a23bc4936476)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7578a23bc4936476)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7578a23bc4936476)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7578a23bc4936476)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7578a23bc4936476)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7578a23bc4936476)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7578a23bc4936476)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7578a23bc4936476)]
    fn rust_7578a23bc4936476(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7578a23bc4936476"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7578a23bc4936476(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7578A23BC4936476,
        GROUP_NAME,
        "count_rust_pattern_7578a23bc4936476"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7578a23bc4936476)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7578a23bc4936476)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7578a23bc4936476)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7578a23bc4936476)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7578a23bc4936476)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7578a23bc4936476)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7578a23bc4936476)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7578a23bc4936476)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7578a23bc4936476)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7578a23bc4936476)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7578a23bc4936476)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7578a23bc4936476)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7578a23bc4936476)]
    fn reference_7578a23bc4936476(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7578a23bc4936476"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c050b7091fa5f8b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_C050B7091FA5F8B0, GROUP_NAME, "count_pcre_csv_c050b7091fa5f8b0")]
    #[bench::empty(args = (0usize), setup = setup_native_c050b7091fa5f8b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c050b7091fa5f8b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c050b7091fa5f8b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c050b7091fa5f8b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c050b7091fa5f8b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c050b7091fa5f8b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c050b7091fa5f8b0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c050b7091fa5f8b0)]
    #[bench::space_run(args = (8usize), setup = setup_native_c050b7091fa5f8b0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c050b7091fa5f8b0)]
    #[bench::alternating(args = (10usize), setup = setup_native_c050b7091fa5f8b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c050b7091fa5f8b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c050b7091fa5f8b0)]
    fn native_c050b7091fa5f8b0(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c050b7091fa5f8b0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c050b7091fa5f8b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C050B7091FA5F8B0, GROUP_NAME, "count_rust_csv_c050b7091fa5f8b0")]
    #[bench::empty(args = (0usize), setup = setup_rust_c050b7091fa5f8b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c050b7091fa5f8b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c050b7091fa5f8b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c050b7091fa5f8b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c050b7091fa5f8b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c050b7091fa5f8b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c050b7091fa5f8b0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c050b7091fa5f8b0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c050b7091fa5f8b0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c050b7091fa5f8b0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c050b7091fa5f8b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c050b7091fa5f8b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c050b7091fa5f8b0)]
    fn rust_c050b7091fa5f8b0(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c050b7091fa5f8b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c050b7091fa5f8b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C050B7091FA5F8B0,
        GROUP_NAME,
        "count_rust_csv_c050b7091fa5f8b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c050b7091fa5f8b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c050b7091fa5f8b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c050b7091fa5f8b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c050b7091fa5f8b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c050b7091fa5f8b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c050b7091fa5f8b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c050b7091fa5f8b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c050b7091fa5f8b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c050b7091fa5f8b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c050b7091fa5f8b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c050b7091fa5f8b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c050b7091fa5f8b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c050b7091fa5f8b0)]
    fn reference_c050b7091fa5f8b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c050b7091fa5f8b0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ad886d257c9ab6b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AD886D257C9AB6B2,
        GROUP_NAME,
        "count_pcre_pattern_ad886d257c9ab6b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ad886d257c9ab6b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ad886d257c9ab6b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ad886d257c9ab6b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ad886d257c9ab6b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ad886d257c9ab6b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ad886d257c9ab6b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ad886d257c9ab6b2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ad886d257c9ab6b2)]
    #[bench::space_run(args = (8usize), setup = setup_native_ad886d257c9ab6b2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ad886d257c9ab6b2)]
    #[bench::alternating(args = (10usize), setup = setup_native_ad886d257c9ab6b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ad886d257c9ab6b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ad886d257c9ab6b2)]
    fn native_ad886d257c9ab6b2(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ad886d257c9ab6b2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ad886d257c9ab6b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AD886D257C9AB6B2,
        GROUP_NAME,
        "count_rust_pattern_ad886d257c9ab6b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ad886d257c9ab6b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ad886d257c9ab6b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ad886d257c9ab6b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ad886d257c9ab6b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ad886d257c9ab6b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ad886d257c9ab6b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ad886d257c9ab6b2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ad886d257c9ab6b2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ad886d257c9ab6b2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ad886d257c9ab6b2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ad886d257c9ab6b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ad886d257c9ab6b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ad886d257c9ab6b2)]
    fn rust_ad886d257c9ab6b2(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ad886d257c9ab6b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad886d257c9ab6b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD886D257C9AB6B2,
        GROUP_NAME,
        "count_rust_pattern_ad886d257c9ab6b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad886d257c9ab6b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad886d257c9ab6b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad886d257c9ab6b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad886d257c9ab6b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad886d257c9ab6b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad886d257c9ab6b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad886d257c9ab6b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad886d257c9ab6b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad886d257c9ab6b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad886d257c9ab6b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad886d257c9ab6b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad886d257c9ab6b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad886d257c9ab6b2)]
    fn reference_ad886d257c9ab6b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad886d257c9ab6b2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_15b13c4c48ae5ff1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_15B13C4C48AE5FF1,
        GROUP_NAME,
        "count_pcre_pattern_15b13c4c48ae5ff1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_15b13c4c48ae5ff1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_15b13c4c48ae5ff1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_15b13c4c48ae5ff1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_15b13c4c48ae5ff1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_15b13c4c48ae5ff1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_15b13c4c48ae5ff1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_15b13c4c48ae5ff1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_15b13c4c48ae5ff1)]
    #[bench::space_run(args = (8usize), setup = setup_native_15b13c4c48ae5ff1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_15b13c4c48ae5ff1)]
    #[bench::alternating(args = (10usize), setup = setup_native_15b13c4c48ae5ff1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_15b13c4c48ae5ff1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_15b13c4c48ae5ff1)]
    fn native_15b13c4c48ae5ff1(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_15b13c4c48ae5ff1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_15b13c4c48ae5ff1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_15B13C4C48AE5FF1,
        GROUP_NAME,
        "count_rust_pattern_15b13c4c48ae5ff1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_15b13c4c48ae5ff1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_15b13c4c48ae5ff1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_15b13c4c48ae5ff1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_15b13c4c48ae5ff1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_15b13c4c48ae5ff1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_15b13c4c48ae5ff1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_15b13c4c48ae5ff1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_15b13c4c48ae5ff1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_15b13c4c48ae5ff1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_15b13c4c48ae5ff1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_15b13c4c48ae5ff1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_15b13c4c48ae5ff1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_15b13c4c48ae5ff1)]
    fn rust_15b13c4c48ae5ff1(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_15b13c4c48ae5ff1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_15b13c4c48ae5ff1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_15B13C4C48AE5FF1,
        GROUP_NAME,
        "count_rust_pattern_15b13c4c48ae5ff1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_15b13c4c48ae5ff1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_15b13c4c48ae5ff1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_15b13c4c48ae5ff1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_15b13c4c48ae5ff1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_15b13c4c48ae5ff1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_15b13c4c48ae5ff1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_15b13c4c48ae5ff1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_15b13c4c48ae5ff1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_15b13c4c48ae5ff1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_15b13c4c48ae5ff1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_15b13c4c48ae5ff1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_15b13c4c48ae5ff1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_15b13c4c48ae5ff1)]
    fn reference_15b13c4c48ae5ff1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_15b13c4c48ae5ff1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b2c0a563ba087cfb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B2C0A563BA087CFB,
        GROUP_NAME,
        "count_pcre_d_s_s_b2c0a563ba087cfb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b2c0a563ba087cfb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b2c0a563ba087cfb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b2c0a563ba087cfb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b2c0a563ba087cfb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b2c0a563ba087cfb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b2c0a563ba087cfb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b2c0a563ba087cfb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b2c0a563ba087cfb)]
    #[bench::space_run(args = (8usize), setup = setup_native_b2c0a563ba087cfb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b2c0a563ba087cfb)]
    #[bench::alternating(args = (10usize), setup = setup_native_b2c0a563ba087cfb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b2c0a563ba087cfb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b2c0a563ba087cfb)]
    fn native_b2c0a563ba087cfb(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b2c0a563ba087cfb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b2c0a563ba087cfb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B2C0A563BA087CFB, GROUP_NAME, "count_rust_d_s_s_b2c0a563ba087cfb")]
    #[bench::empty(args = (0usize), setup = setup_rust_b2c0a563ba087cfb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b2c0a563ba087cfb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b2c0a563ba087cfb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b2c0a563ba087cfb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b2c0a563ba087cfb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b2c0a563ba087cfb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b2c0a563ba087cfb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b2c0a563ba087cfb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b2c0a563ba087cfb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b2c0a563ba087cfb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b2c0a563ba087cfb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b2c0a563ba087cfb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b2c0a563ba087cfb)]
    fn rust_b2c0a563ba087cfb(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b2c0a563ba087cfb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b2c0a563ba087cfb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B2C0A563BA087CFB,
        GROUP_NAME,
        "count_rust_d_s_s_b2c0a563ba087cfb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b2c0a563ba087cfb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b2c0a563ba087cfb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b2c0a563ba087cfb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b2c0a563ba087cfb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b2c0a563ba087cfb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b2c0a563ba087cfb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b2c0a563ba087cfb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b2c0a563ba087cfb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b2c0a563ba087cfb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b2c0a563ba087cfb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b2c0a563ba087cfb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b2c0a563ba087cfb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b2c0a563ba087cfb)]
    fn reference_b2c0a563ba087cfb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b2c0a563ba087cfb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ebd7ee9a7f848533(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EBD7EE9A7F848533,
        GROUP_NAME,
        "count_pcre_a_z0_9_ebd7ee9a7f848533"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ebd7ee9a7f848533)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ebd7ee9a7f848533)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ebd7ee9a7f848533)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ebd7ee9a7f848533)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ebd7ee9a7f848533)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ebd7ee9a7f848533)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ebd7ee9a7f848533)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ebd7ee9a7f848533)]
    #[bench::space_run(args = (8usize), setup = setup_native_ebd7ee9a7f848533)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ebd7ee9a7f848533)]
    #[bench::alternating(args = (10usize), setup = setup_native_ebd7ee9a7f848533)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ebd7ee9a7f848533)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ebd7ee9a7f848533)]
    fn native_ebd7ee9a7f848533(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ebd7ee9a7f848533"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ebd7ee9a7f848533(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EBD7EE9A7F848533,
        GROUP_NAME,
        "count_rust_a_z0_9_ebd7ee9a7f848533"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ebd7ee9a7f848533)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ebd7ee9a7f848533)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ebd7ee9a7f848533)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ebd7ee9a7f848533)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ebd7ee9a7f848533)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ebd7ee9a7f848533)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ebd7ee9a7f848533)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ebd7ee9a7f848533)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ebd7ee9a7f848533)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ebd7ee9a7f848533)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ebd7ee9a7f848533)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ebd7ee9a7f848533)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ebd7ee9a7f848533)]
    fn rust_ebd7ee9a7f848533(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ebd7ee9a7f848533"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ebd7ee9a7f848533(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EBD7EE9A7F848533,
        GROUP_NAME,
        "count_rust_a_z0_9_ebd7ee9a7f848533"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ebd7ee9a7f848533)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ebd7ee9a7f848533)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ebd7ee9a7f848533)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ebd7ee9a7f848533)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ebd7ee9a7f848533)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ebd7ee9a7f848533)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ebd7ee9a7f848533)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ebd7ee9a7f848533)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ebd7ee9a7f848533)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ebd7ee9a7f848533)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ebd7ee9a7f848533)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ebd7ee9a7f848533)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ebd7ee9a7f848533)]
    fn reference_ebd7ee9a7f848533(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ebd7ee9a7f848533"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4252f2bb107a90f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4252F2BB107A90F0,
        GROUP_NAME,
        "count_pcre_s_use_4252f2bb107a90f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4252f2bb107a90f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4252f2bb107a90f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4252f2bb107a90f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4252f2bb107a90f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4252f2bb107a90f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4252f2bb107a90f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4252f2bb107a90f0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4252f2bb107a90f0)]
    #[bench::space_run(args = (8usize), setup = setup_native_4252f2bb107a90f0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4252f2bb107a90f0)]
    #[bench::alternating(args = (10usize), setup = setup_native_4252f2bb107a90f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4252f2bb107a90f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4252f2bb107a90f0)]
    fn native_4252f2bb107a90f0(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4252f2bb107a90f0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4252f2bb107a90f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4252F2BB107A90F0, GROUP_NAME, "count_rust_s_use_4252f2bb107a90f0")]
    #[bench::empty(args = (0usize), setup = setup_rust_4252f2bb107a90f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4252f2bb107a90f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4252f2bb107a90f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4252f2bb107a90f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4252f2bb107a90f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4252f2bb107a90f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4252f2bb107a90f0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4252f2bb107a90f0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4252f2bb107a90f0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4252f2bb107a90f0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4252f2bb107a90f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4252f2bb107a90f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4252f2bb107a90f0)]
    fn rust_4252f2bb107a90f0(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4252f2bb107a90f0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4252f2bb107a90f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4252F2BB107A90F0,
        GROUP_NAME,
        "count_rust_s_use_4252f2bb107a90f0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4252f2bb107a90f0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4252f2bb107a90f0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4252f2bb107a90f0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4252f2bb107a90f0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4252f2bb107a90f0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4252f2bb107a90f0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4252f2bb107a90f0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4252f2bb107a90f0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4252f2bb107a90f0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4252f2bb107a90f0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4252f2bb107a90f0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4252f2bb107a90f0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4252f2bb107a90f0)]
    fn reference_4252f2bb107a90f0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4252f2bb107a90f0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2a9074072f675309(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2A9074072F675309,
        GROUP_NAME,
        "count_pcre_trace_2a9074072f675309"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2a9074072f675309)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2a9074072f675309)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2a9074072f675309)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2a9074072f675309)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2a9074072f675309)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2a9074072f675309)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2a9074072f675309)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2a9074072f675309)]
    #[bench::space_run(args = (8usize), setup = setup_native_2a9074072f675309)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2a9074072f675309)]
    #[bench::alternating(args = (10usize), setup = setup_native_2a9074072f675309)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2a9074072f675309)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2a9074072f675309)]
    fn native_2a9074072f675309(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2a9074072f675309"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2a9074072f675309(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2A9074072F675309, GROUP_NAME, "count_rust_trace_2a9074072f675309")]
    #[bench::empty(args = (0usize), setup = setup_rust_2a9074072f675309)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2a9074072f675309)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2a9074072f675309)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2a9074072f675309)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2a9074072f675309)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2a9074072f675309)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2a9074072f675309)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2a9074072f675309)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2a9074072f675309)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2a9074072f675309)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2a9074072f675309)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2a9074072f675309)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2a9074072f675309)]
    fn rust_2a9074072f675309(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2a9074072f675309"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2a9074072f675309(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2A9074072F675309,
        GROUP_NAME,
        "count_rust_trace_2a9074072f675309"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2a9074072f675309)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2a9074072f675309)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2a9074072f675309)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2a9074072f675309)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2a9074072f675309)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2a9074072f675309)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2a9074072f675309)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2a9074072f675309)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2a9074072f675309)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2a9074072f675309)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2a9074072f675309)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2a9074072f675309)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2a9074072f675309)]
    fn reference_2a9074072f675309(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2a9074072f675309"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4dc5d2d01ec0da12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4DC5D2D01EC0DA12,
        GROUP_NAME,
        "count_pcre_pattern_4dc5d2d01ec0da12"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4dc5d2d01ec0da12)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4dc5d2d01ec0da12)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4dc5d2d01ec0da12)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4dc5d2d01ec0da12)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4dc5d2d01ec0da12)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4dc5d2d01ec0da12)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4dc5d2d01ec0da12)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4dc5d2d01ec0da12)]
    #[bench::space_run(args = (8usize), setup = setup_native_4dc5d2d01ec0da12)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4dc5d2d01ec0da12)]
    #[bench::alternating(args = (10usize), setup = setup_native_4dc5d2d01ec0da12)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4dc5d2d01ec0da12)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4dc5d2d01ec0da12)]
    fn native_4dc5d2d01ec0da12(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4dc5d2d01ec0da12"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4dc5d2d01ec0da12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4DC5D2D01EC0DA12,
        GROUP_NAME,
        "count_rust_pattern_4dc5d2d01ec0da12"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4dc5d2d01ec0da12)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4dc5d2d01ec0da12)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4dc5d2d01ec0da12)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4dc5d2d01ec0da12)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4dc5d2d01ec0da12)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4dc5d2d01ec0da12)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4dc5d2d01ec0da12)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4dc5d2d01ec0da12)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4dc5d2d01ec0da12)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4dc5d2d01ec0da12)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4dc5d2d01ec0da12)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4dc5d2d01ec0da12)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4dc5d2d01ec0da12)]
    fn rust_4dc5d2d01ec0da12(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4dc5d2d01ec0da12"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4dc5d2d01ec0da12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4DC5D2D01EC0DA12,
        GROUP_NAME,
        "count_rust_pattern_4dc5d2d01ec0da12"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4dc5d2d01ec0da12)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4dc5d2d01ec0da12)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4dc5d2d01ec0da12)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4dc5d2d01ec0da12)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4dc5d2d01ec0da12)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4dc5d2d01ec0da12)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4dc5d2d01ec0da12)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4dc5d2d01ec0da12)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4dc5d2d01ec0da12)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4dc5d2d01ec0da12)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4dc5d2d01ec0da12)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4dc5d2d01ec0da12)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4dc5d2d01ec0da12)]
    fn reference_4dc5d2d01ec0da12(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4dc5d2d01ec0da12"
        );
        std::hint::black_box(result)
    }
    fn setup_native_590de021ec9a2fb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_590DE021EC9A2FB3,
        GROUP_NAME,
        "count_pcre_text_right_text_right_590de021ec9a2fb3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_590de021ec9a2fb3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_590de021ec9a2fb3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_590de021ec9a2fb3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_590de021ec9a2fb3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_590de021ec9a2fb3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_590de021ec9a2fb3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_590de021ec9a2fb3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_590de021ec9a2fb3)]
    #[bench::space_run(args = (8usize), setup = setup_native_590de021ec9a2fb3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_590de021ec9a2fb3)]
    #[bench::alternating(args = (10usize), setup = setup_native_590de021ec9a2fb3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_590de021ec9a2fb3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_590de021ec9a2fb3)]
    fn native_590de021ec9a2fb3(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_590de021ec9a2fb3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_590de021ec9a2fb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_590DE021EC9A2FB3,
        GROUP_NAME,
        "count_rust_text_right_text_right_590de021ec9a2fb3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_590de021ec9a2fb3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_590de021ec9a2fb3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_590de021ec9a2fb3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_590de021ec9a2fb3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_590de021ec9a2fb3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_590de021ec9a2fb3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_590de021ec9a2fb3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_590de021ec9a2fb3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_590de021ec9a2fb3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_590de021ec9a2fb3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_590de021ec9a2fb3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_590de021ec9a2fb3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_590de021ec9a2fb3)]
    fn rust_590de021ec9a2fb3(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_590de021ec9a2fb3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_590de021ec9a2fb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_590DE021EC9A2FB3,
        GROUP_NAME,
        "count_rust_text_right_text_right_590de021ec9a2fb3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_590de021ec9a2fb3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_590de021ec9a2fb3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_590de021ec9a2fb3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_590de021ec9a2fb3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_590de021ec9a2fb3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_590de021ec9a2fb3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_590de021ec9a2fb3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_590de021ec9a2fb3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_590de021ec9a2fb3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_590de021ec9a2fb3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_590de021ec9a2fb3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_590de021ec9a2fb3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_590de021ec9a2fb3)]
    fn reference_590de021ec9a2fb3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_590de021ec9a2fb3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7fae50524ae15621(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_7FAE50524AE15621, GROUP_NAME, "count_pcre_w_w_7fae50524ae15621")]
    #[bench::empty(args = (0usize), setup = setup_native_7fae50524ae15621)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7fae50524ae15621)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7fae50524ae15621)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7fae50524ae15621)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7fae50524ae15621)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7fae50524ae15621)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7fae50524ae15621)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7fae50524ae15621)]
    #[bench::space_run(args = (8usize), setup = setup_native_7fae50524ae15621)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7fae50524ae15621)]
    #[bench::alternating(args = (10usize), setup = setup_native_7fae50524ae15621)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7fae50524ae15621)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7fae50524ae15621)]
    fn native_7fae50524ae15621(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7fae50524ae15621"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7fae50524ae15621(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7FAE50524AE15621, GROUP_NAME, "count_rust_w_w_7fae50524ae15621")]
    #[bench::empty(args = (0usize), setup = setup_rust_7fae50524ae15621)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7fae50524ae15621)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7fae50524ae15621)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7fae50524ae15621)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7fae50524ae15621)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7fae50524ae15621)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7fae50524ae15621)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7fae50524ae15621)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7fae50524ae15621)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7fae50524ae15621)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7fae50524ae15621)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7fae50524ae15621)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7fae50524ae15621)]
    fn rust_7fae50524ae15621(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7fae50524ae15621"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7fae50524ae15621(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7FAE50524AE15621,
        GROUP_NAME,
        "count_rust_w_w_7fae50524ae15621"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7fae50524ae15621)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7fae50524ae15621)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7fae50524ae15621)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7fae50524ae15621)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7fae50524ae15621)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7fae50524ae15621)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7fae50524ae15621)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7fae50524ae15621)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7fae50524ae15621)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7fae50524ae15621)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7fae50524ae15621)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7fae50524ae15621)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7fae50524ae15621)]
    fn reference_7fae50524ae15621(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7fae50524ae15621"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f98e946fb5c1ae2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_F98E946FB5C1AE2C, GROUP_NAME, "count_pcre_2_f98e946fb5c1ae2c")]
    #[bench::empty(args = (0usize), setup = setup_native_f98e946fb5c1ae2c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f98e946fb5c1ae2c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f98e946fb5c1ae2c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f98e946fb5c1ae2c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f98e946fb5c1ae2c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f98e946fb5c1ae2c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f98e946fb5c1ae2c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f98e946fb5c1ae2c)]
    #[bench::space_run(args = (8usize), setup = setup_native_f98e946fb5c1ae2c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f98e946fb5c1ae2c)]
    #[bench::alternating(args = (10usize), setup = setup_native_f98e946fb5c1ae2c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f98e946fb5c1ae2c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f98e946fb5c1ae2c)]
    fn native_f98e946fb5c1ae2c(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f98e946fb5c1ae2c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f98e946fb5c1ae2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F98E946FB5C1AE2C, GROUP_NAME, "count_rust_2_f98e946fb5c1ae2c")]
    #[bench::empty(args = (0usize), setup = setup_rust_f98e946fb5c1ae2c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f98e946fb5c1ae2c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f98e946fb5c1ae2c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f98e946fb5c1ae2c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f98e946fb5c1ae2c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f98e946fb5c1ae2c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f98e946fb5c1ae2c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f98e946fb5c1ae2c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f98e946fb5c1ae2c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f98e946fb5c1ae2c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f98e946fb5c1ae2c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f98e946fb5c1ae2c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f98e946fb5c1ae2c)]
    fn rust_f98e946fb5c1ae2c(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f98e946fb5c1ae2c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f98e946fb5c1ae2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F98E946FB5C1AE2C,
        GROUP_NAME,
        "count_rust_2_f98e946fb5c1ae2c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f98e946fb5c1ae2c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f98e946fb5c1ae2c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f98e946fb5c1ae2c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f98e946fb5c1ae2c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f98e946fb5c1ae2c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f98e946fb5c1ae2c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f98e946fb5c1ae2c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f98e946fb5c1ae2c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f98e946fb5c1ae2c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f98e946fb5c1ae2c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f98e946fb5c1ae2c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f98e946fb5c1ae2c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f98e946fb5c1ae2c)]
    fn reference_f98e946fb5c1ae2c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f98e946fb5c1ae2c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_516da533f4125cb8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_516DA533F4125CB8,
        GROUP_NAME,
        "count_pcre_watch_d_d_516da533f4125cb8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_516da533f4125cb8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_516da533f4125cb8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_516da533f4125cb8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_516da533f4125cb8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_516da533f4125cb8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_516da533f4125cb8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_516da533f4125cb8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_516da533f4125cb8)]
    #[bench::space_run(args = (8usize), setup = setup_native_516da533f4125cb8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_516da533f4125cb8)]
    #[bench::alternating(args = (10usize), setup = setup_native_516da533f4125cb8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_516da533f4125cb8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_516da533f4125cb8)]
    fn native_516da533f4125cb8(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_516da533f4125cb8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_516da533f4125cb8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_516DA533F4125CB8,
        GROUP_NAME,
        "count_rust_watch_d_d_516da533f4125cb8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_516da533f4125cb8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_516da533f4125cb8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_516da533f4125cb8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_516da533f4125cb8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_516da533f4125cb8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_516da533f4125cb8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_516da533f4125cb8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_516da533f4125cb8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_516da533f4125cb8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_516da533f4125cb8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_516da533f4125cb8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_516da533f4125cb8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_516da533f4125cb8)]
    fn rust_516da533f4125cb8(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_516da533f4125cb8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_516da533f4125cb8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_516DA533F4125CB8,
        GROUP_NAME,
        "count_rust_watch_d_d_516da533f4125cb8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_516da533f4125cb8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_516da533f4125cb8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_516da533f4125cb8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_516da533f4125cb8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_516da533f4125cb8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_516da533f4125cb8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_516da533f4125cb8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_516da533f4125cb8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_516da533f4125cb8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_516da533f4125cb8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_516da533f4125cb8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_516da533f4125cb8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_516da533f4125cb8)]
    fn reference_516da533f4125cb8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_516da533f4125cb8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ac2fe3f0b0980b23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AC2FE3F0B0980B23,
        GROUP_NAME,
        "count_rust_run_s_a_z_ac2fe3f0b0980b23"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ac2fe3f0b0980b23)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ac2fe3f0b0980b23)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ac2fe3f0b0980b23)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ac2fe3f0b0980b23)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ac2fe3f0b0980b23)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ac2fe3f0b0980b23)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ac2fe3f0b0980b23)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ac2fe3f0b0980b23)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ac2fe3f0b0980b23)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ac2fe3f0b0980b23)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ac2fe3f0b0980b23)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ac2fe3f0b0980b23)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ac2fe3f0b0980b23)]
    fn rust_ac2fe3f0b0980b23(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ac2fe3f0b0980b23"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ac2fe3f0b0980b23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AC2FE3F0B0980B23,
        GROUP_NAME,
        "count_rust_run_s_a_z_ac2fe3f0b0980b23"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ac2fe3f0b0980b23)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ac2fe3f0b0980b23)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ac2fe3f0b0980b23)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ac2fe3f0b0980b23)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ac2fe3f0b0980b23)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ac2fe3f0b0980b23)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ac2fe3f0b0980b23)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ac2fe3f0b0980b23)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ac2fe3f0b0980b23)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ac2fe3f0b0980b23)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ac2fe3f0b0980b23)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ac2fe3f0b0980b23)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ac2fe3f0b0980b23)]
    fn reference_ac2fe3f0b0980b23(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ac2fe3f0b0980b23"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0391137df43134ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0391137DF43134EA,
        GROUP_NAME,
        "count_rust_run_s_say_0391137df43134ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0391137df43134ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0391137df43134ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0391137df43134ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0391137df43134ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0391137df43134ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0391137df43134ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0391137df43134ea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0391137df43134ea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0391137df43134ea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0391137df43134ea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0391137df43134ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0391137df43134ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0391137df43134ea)]
    fn rust_0391137df43134ea(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0391137df43134ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0391137df43134ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0391137DF43134EA,
        GROUP_NAME,
        "count_rust_run_s_say_0391137df43134ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0391137df43134ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0391137df43134ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0391137df43134ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0391137df43134ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0391137df43134ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0391137df43134ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0391137df43134ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0391137df43134ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0391137df43134ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0391137df43134ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0391137df43134ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0391137df43134ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0391137df43134ea)]
    fn reference_0391137df43134ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0391137df43134ea"
        );
        std::hint::black_box(result)
    }
    fn setup_native_41685a5d99de3c57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_41685A5D99DE3C57,
        GROUP_NAME,
        "count_pcre_kinoma_d_41685a5d99de3c57"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_41685a5d99de3c57)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_41685a5d99de3c57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_41685a5d99de3c57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_41685a5d99de3c57)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_41685a5d99de3c57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_41685a5d99de3c57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_41685a5d99de3c57)]
    #[bench::zero_run(args = (7usize), setup = setup_native_41685a5d99de3c57)]
    #[bench::space_run(args = (8usize), setup = setup_native_41685a5d99de3c57)]
    #[bench::newline_run(args = (9usize), setup = setup_native_41685a5d99de3c57)]
    #[bench::alternating(args = (10usize), setup = setup_native_41685a5d99de3c57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_41685a5d99de3c57)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_41685a5d99de3c57)]
    fn native_41685a5d99de3c57(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_41685a5d99de3c57"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_41685a5d99de3c57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_41685A5D99DE3C57,
        GROUP_NAME,
        "count_rust_kinoma_d_41685a5d99de3c57"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_41685a5d99de3c57)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_41685a5d99de3c57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_41685a5d99de3c57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_41685a5d99de3c57)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_41685a5d99de3c57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_41685a5d99de3c57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_41685a5d99de3c57)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_41685a5d99de3c57)]
    #[bench::space_run(args = (8usize), setup = setup_rust_41685a5d99de3c57)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_41685a5d99de3c57)]
    #[bench::alternating(args = (10usize), setup = setup_rust_41685a5d99de3c57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_41685a5d99de3c57)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_41685a5d99de3c57)]
    fn rust_41685a5d99de3c57(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_41685a5d99de3c57"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_41685a5d99de3c57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_41685A5D99DE3C57,
        GROUP_NAME,
        "count_rust_kinoma_d_41685a5d99de3c57"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_41685a5d99de3c57)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_41685a5d99de3c57)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_41685a5d99de3c57)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_41685a5d99de3c57)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_41685a5d99de3c57)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_41685a5d99de3c57)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_41685a5d99de3c57)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_41685a5d99de3c57)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_41685a5d99de3c57)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_41685a5d99de3c57)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_41685a5d99de3c57)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_41685a5d99de3c57)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_41685a5d99de3c57)]
    fn reference_41685a5d99de3c57(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_41685a5d99de3c57"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6f84d206980cd977(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6F84D206980CD977,
        GROUP_NAME,
        "count_pcre_pingdom_com_bot_version_6f84d206980cd977"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6f84d206980cd977)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6f84d206980cd977)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6f84d206980cd977)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6f84d206980cd977)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6f84d206980cd977)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6f84d206980cd977)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6f84d206980cd977)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6f84d206980cd977)]
    #[bench::space_run(args = (8usize), setup = setup_native_6f84d206980cd977)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6f84d206980cd977)]
    #[bench::alternating(args = (10usize), setup = setup_native_6f84d206980cd977)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6f84d206980cd977)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6f84d206980cd977)]
    fn native_6f84d206980cd977(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6f84d206980cd977"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6f84d206980cd977(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6F84D206980CD977,
        GROUP_NAME,
        "count_rust_pingdom_com_bot_version_6f84d206980cd977"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6f84d206980cd977)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6f84d206980cd977)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6f84d206980cd977)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6f84d206980cd977)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6f84d206980cd977)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6f84d206980cd977)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6f84d206980cd977)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6f84d206980cd977)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6f84d206980cd977)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6f84d206980cd977)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6f84d206980cd977)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6f84d206980cd977)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6f84d206980cd977)]
    fn rust_6f84d206980cd977(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6f84d206980cd977"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6f84d206980cd977(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6F84D206980CD977,
        GROUP_NAME,
        "count_rust_pingdom_com_bot_version_6f84d206980cd977"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6f84d206980cd977)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6f84d206980cd977)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6f84d206980cd977)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6f84d206980cd977)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6f84d206980cd977)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6f84d206980cd977)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6f84d206980cd977)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6f84d206980cd977)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6f84d206980cd977)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6f84d206980cd977)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6f84d206980cd977)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6f84d206980cd977)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6f84d206980cd977)]
    fn reference_6f84d206980cd977(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6f84d206980cd977"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d90d160b2b0405fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D90D160B2B0405FB,
        GROUP_NAME,
        "count_pcre_watch_d_d_d90d160b2b0405fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d90d160b2b0405fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d90d160b2b0405fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d90d160b2b0405fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d90d160b2b0405fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d90d160b2b0405fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d90d160b2b0405fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d90d160b2b0405fb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d90d160b2b0405fb)]
    #[bench::space_run(args = (8usize), setup = setup_native_d90d160b2b0405fb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d90d160b2b0405fb)]
    #[bench::alternating(args = (10usize), setup = setup_native_d90d160b2b0405fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d90d160b2b0405fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d90d160b2b0405fb)]
    fn native_d90d160b2b0405fb(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d90d160b2b0405fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d90d160b2b0405fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D90D160B2B0405FB,
        GROUP_NAME,
        "count_rust_watch_d_d_d90d160b2b0405fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d90d160b2b0405fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d90d160b2b0405fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d90d160b2b0405fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d90d160b2b0405fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d90d160b2b0405fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d90d160b2b0405fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d90d160b2b0405fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d90d160b2b0405fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d90d160b2b0405fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d90d160b2b0405fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d90d160b2b0405fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d90d160b2b0405fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d90d160b2b0405fb)]
    fn rust_d90d160b2b0405fb(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d90d160b2b0405fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d90d160b2b0405fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D90D160B2B0405FB,
        GROUP_NAME,
        "count_rust_watch_d_d_d90d160b2b0405fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d90d160b2b0405fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d90d160b2b0405fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d90d160b2b0405fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d90d160b2b0405fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d90d160b2b0405fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d90d160b2b0405fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d90d160b2b0405fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d90d160b2b0405fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d90d160b2b0405fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d90d160b2b0405fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d90d160b2b0405fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d90d160b2b0405fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d90d160b2b0405fb)]
    fn reference_d90d160b2b0405fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d90d160b2b0405fb"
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
                criterion::BenchmarkId::new(NATIVE_46DF3A274FBDC6EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_46df3a274fbdc6ea(regime);
                    bencher.iter(|| native_46df3a274fbdc6ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_46DF3A274FBDC6EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_46df3a274fbdc6ea(regime);
                    bencher.iter(|| rust_46df3a274fbdc6ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_46DF3A274FBDC6EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_46df3a274fbdc6ea(regime);
                    bencher.iter(|| reference_46df3a274fbdc6ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_034072E9F72EC922.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_034072e9f72ec922(regime);
                    bencher.iter(|| native_034072e9f72ec922(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_034072E9F72EC922.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_034072e9f72ec922(regime);
                    bencher.iter(|| rust_034072e9f72ec922(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_034072E9F72EC922.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_034072e9f72ec922(regime);
                    bencher.iter(|| reference_034072e9f72ec922(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_09747244997F55D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_09747244997f55d4(regime);
                    bencher.iter(|| native_09747244997f55d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09747244997F55D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09747244997f55d4(regime);
                    bencher.iter(|| rust_09747244997f55d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09747244997F55D4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09747244997f55d4(regime);
                    bencher.iter(|| reference_09747244997f55d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F47D8C9A102E3ECB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f47d8c9a102e3ecb(regime);
                    bencher.iter(|| native_f47d8c9a102e3ecb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F47D8C9A102E3ECB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f47d8c9a102e3ecb(regime);
                    bencher.iter(|| rust_f47d8c9a102e3ecb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F47D8C9A102E3ECB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f47d8c9a102e3ecb(regime);
                    bencher.iter(|| reference_f47d8c9a102e3ecb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_70FD3454F326768F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_70fd3454f326768f(regime);
                    bencher.iter(|| native_70fd3454f326768f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_70FD3454F326768F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_70fd3454f326768f(regime);
                    bencher.iter(|| rust_70fd3454f326768f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_70FD3454F326768F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_70fd3454f326768f(regime);
                    bencher.iter(|| reference_70fd3454f326768f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9A56EADF22DF96D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9a56eadf22df96d1(regime);
                    bencher.iter(|| native_9a56eadf22df96d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9A56EADF22DF96D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9a56eadf22df96d1(regime);
                    bencher.iter(|| rust_9a56eadf22df96d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9A56EADF22DF96D1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9a56eadf22df96d1(regime);
                    bencher.iter(|| reference_9a56eadf22df96d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F513ECB2FCDCC3D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f513ecb2fcdcc3d5(regime);
                    bencher.iter(|| native_f513ecb2fcdcc3d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F513ECB2FCDCC3D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f513ecb2fcdcc3d5(regime);
                    bencher.iter(|| rust_f513ecb2fcdcc3d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F513ECB2FCDCC3D5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f513ecb2fcdcc3d5(regime);
                    bencher.iter(|| reference_f513ecb2fcdcc3d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2E7DF96AC64E70AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2e7df96ac64e70aa(regime);
                    bencher.iter(|| native_2e7df96ac64e70aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2E7DF96AC64E70AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2e7df96ac64e70aa(regime);
                    bencher.iter(|| rust_2e7df96ac64e70aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2E7DF96AC64E70AA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2e7df96ac64e70aa(regime);
                    bencher.iter(|| reference_2e7df96ac64e70aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AB28DD71A5B6A332.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ab28dd71a5b6a332(regime);
                    bencher.iter(|| native_ab28dd71a5b6a332(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AB28DD71A5B6A332.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ab28dd71a5b6a332(regime);
                    bencher.iter(|| rust_ab28dd71a5b6a332(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AB28DD71A5B6A332.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ab28dd71a5b6a332(regime);
                    bencher.iter(|| reference_ab28dd71a5b6a332(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ECAFDD4D5BD577BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ecafdd4d5bd577ba(regime);
                    bencher.iter(|| native_ecafdd4d5bd577ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ECAFDD4D5BD577BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ecafdd4d5bd577ba(regime);
                    bencher.iter(|| rust_ecafdd4d5bd577ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ECAFDD4D5BD577BA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ecafdd4d5bd577ba(regime);
                    bencher.iter(|| reference_ecafdd4d5bd577ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_12F2AA49CC82B3C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_12f2aa49cc82b3c4(regime);
                    bencher.iter(|| native_12f2aa49cc82b3c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_12F2AA49CC82B3C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_12f2aa49cc82b3c4(regime);
                    bencher.iter(|| rust_12f2aa49cc82b3c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_12F2AA49CC82B3C4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_12f2aa49cc82b3c4(regime);
                    bencher.iter(|| reference_12f2aa49cc82b3c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C3DEADEBD033B0C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c3deadebd033b0c2(regime);
                    bencher.iter(|| native_c3deadebd033b0c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C3DEADEBD033B0C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c3deadebd033b0c2(regime);
                    bencher.iter(|| rust_c3deadebd033b0c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C3DEADEBD033B0C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c3deadebd033b0c2(regime);
                    bencher.iter(|| reference_c3deadebd033b0c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B2436325D9199EFB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b2436325d9199efb(regime);
                    bencher.iter(|| native_b2436325d9199efb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B2436325D9199EFB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b2436325d9199efb(regime);
                    bencher.iter(|| rust_b2436325d9199efb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B2436325D9199EFB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b2436325d9199efb(regime);
                    bencher.iter(|| reference_b2436325d9199efb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9B88EA94787FD1BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9b88ea94787fd1bf(regime);
                    bencher.iter(|| native_9b88ea94787fd1bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9B88EA94787FD1BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9b88ea94787fd1bf(regime);
                    bencher.iter(|| rust_9b88ea94787fd1bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9B88EA94787FD1BF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9b88ea94787fd1bf(regime);
                    bencher.iter(|| reference_9b88ea94787fd1bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7578A23BC4936476.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7578a23bc4936476(regime);
                    bencher.iter(|| native_7578a23bc4936476(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7578A23BC4936476.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7578a23bc4936476(regime);
                    bencher.iter(|| rust_7578a23bc4936476(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7578A23BC4936476.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7578a23bc4936476(regime);
                    bencher.iter(|| reference_7578a23bc4936476(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C050B7091FA5F8B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c050b7091fa5f8b0(regime);
                    bencher.iter(|| native_c050b7091fa5f8b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C050B7091FA5F8B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c050b7091fa5f8b0(regime);
                    bencher.iter(|| rust_c050b7091fa5f8b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C050B7091FA5F8B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c050b7091fa5f8b0(regime);
                    bencher.iter(|| reference_c050b7091fa5f8b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AD886D257C9AB6B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ad886d257c9ab6b2(regime);
                    bencher.iter(|| native_ad886d257c9ab6b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AD886D257C9AB6B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ad886d257c9ab6b2(regime);
                    bencher.iter(|| rust_ad886d257c9ab6b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD886D257C9AB6B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad886d257c9ab6b2(regime);
                    bencher.iter(|| reference_ad886d257c9ab6b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_15B13C4C48AE5FF1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_15b13c4c48ae5ff1(regime);
                    bencher.iter(|| native_15b13c4c48ae5ff1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_15B13C4C48AE5FF1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_15b13c4c48ae5ff1(regime);
                    bencher.iter(|| rust_15b13c4c48ae5ff1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_15B13C4C48AE5FF1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_15b13c4c48ae5ff1(regime);
                    bencher.iter(|| reference_15b13c4c48ae5ff1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B2C0A563BA087CFB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b2c0a563ba087cfb(regime);
                    bencher.iter(|| native_b2c0a563ba087cfb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B2C0A563BA087CFB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b2c0a563ba087cfb(regime);
                    bencher.iter(|| rust_b2c0a563ba087cfb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B2C0A563BA087CFB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b2c0a563ba087cfb(regime);
                    bencher.iter(|| reference_b2c0a563ba087cfb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EBD7EE9A7F848533.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ebd7ee9a7f848533(regime);
                    bencher.iter(|| native_ebd7ee9a7f848533(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EBD7EE9A7F848533.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ebd7ee9a7f848533(regime);
                    bencher.iter(|| rust_ebd7ee9a7f848533(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EBD7EE9A7F848533.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ebd7ee9a7f848533(regime);
                    bencher.iter(|| reference_ebd7ee9a7f848533(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4252F2BB107A90F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4252f2bb107a90f0(regime);
                    bencher.iter(|| native_4252f2bb107a90f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4252F2BB107A90F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4252f2bb107a90f0(regime);
                    bencher.iter(|| rust_4252f2bb107a90f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4252F2BB107A90F0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4252f2bb107a90f0(regime);
                    bencher.iter(|| reference_4252f2bb107a90f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2A9074072F675309.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2a9074072f675309(regime);
                    bencher.iter(|| native_2a9074072f675309(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2A9074072F675309.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2a9074072f675309(regime);
                    bencher.iter(|| rust_2a9074072f675309(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2A9074072F675309.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2a9074072f675309(regime);
                    bencher.iter(|| reference_2a9074072f675309(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4DC5D2D01EC0DA12.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4dc5d2d01ec0da12(regime);
                    bencher.iter(|| native_4dc5d2d01ec0da12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4DC5D2D01EC0DA12.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4dc5d2d01ec0da12(regime);
                    bencher.iter(|| rust_4dc5d2d01ec0da12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4DC5D2D01EC0DA12.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4dc5d2d01ec0da12(regime);
                    bencher.iter(|| reference_4dc5d2d01ec0da12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_590DE021EC9A2FB3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_590de021ec9a2fb3(regime);
                    bencher.iter(|| native_590de021ec9a2fb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_590DE021EC9A2FB3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_590de021ec9a2fb3(regime);
                    bencher.iter(|| rust_590de021ec9a2fb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_590DE021EC9A2FB3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_590de021ec9a2fb3(regime);
                    bencher.iter(|| reference_590de021ec9a2fb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7FAE50524AE15621.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7fae50524ae15621(regime);
                    bencher.iter(|| native_7fae50524ae15621(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7FAE50524AE15621.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7fae50524ae15621(regime);
                    bencher.iter(|| rust_7fae50524ae15621(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7FAE50524AE15621.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7fae50524ae15621(regime);
                    bencher.iter(|| reference_7fae50524ae15621(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F98E946FB5C1AE2C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f98e946fb5c1ae2c(regime);
                    bencher.iter(|| native_f98e946fb5c1ae2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F98E946FB5C1AE2C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f98e946fb5c1ae2c(regime);
                    bencher.iter(|| rust_f98e946fb5c1ae2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F98E946FB5C1AE2C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f98e946fb5c1ae2c(regime);
                    bencher.iter(|| reference_f98e946fb5c1ae2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_516DA533F4125CB8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_516da533f4125cb8(regime);
                    bencher.iter(|| native_516da533f4125cb8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_516DA533F4125CB8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_516da533f4125cb8(regime);
                    bencher.iter(|| rust_516da533f4125cb8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_516DA533F4125CB8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_516da533f4125cb8(regime);
                    bencher.iter(|| reference_516da533f4125cb8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AC2FE3F0B0980B23.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ac2fe3f0b0980b23(regime);
                    bencher.iter(|| rust_ac2fe3f0b0980b23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AC2FE3F0B0980B23.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ac2fe3f0b0980b23(regime);
                    bencher.iter(|| reference_ac2fe3f0b0980b23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0391137DF43134EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0391137df43134ea(regime);
                    bencher.iter(|| rust_0391137df43134ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0391137DF43134EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0391137df43134ea(regime);
                    bencher.iter(|| reference_0391137df43134ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_41685A5D99DE3C57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_41685a5d99de3c57(regime);
                    bencher.iter(|| native_41685a5d99de3c57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_41685A5D99DE3C57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_41685a5d99de3c57(regime);
                    bencher.iter(|| rust_41685a5d99de3c57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_41685A5D99DE3C57.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_41685a5d99de3c57(regime);
                    bencher.iter(|| reference_41685a5d99de3c57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6F84D206980CD977.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6f84d206980cd977(regime);
                    bencher.iter(|| native_6f84d206980cd977(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6F84D206980CD977.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6f84d206980cd977(regime);
                    bencher.iter(|| rust_6f84d206980cd977(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6F84D206980CD977.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6f84d206980cd977(regime);
                    bencher.iter(|| reference_6f84d206980cd977(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D90D160B2B0405FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d90d160b2b0405fb(regime);
                    bencher.iter(|| native_d90d160b2b0405fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D90D160B2B0405FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d90d160b2b0405fb(regime);
                    bencher.iter(|| rust_d90d160b2b0405fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D90D160B2B0405FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d90d160b2b0405fb(regime);
                    bencher.iter(|| reference_d90d160b2b0405fb(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_46DF3A274FBDC6EA , RUST_46DF3A274FBDC6EA , REFERENCE_46DF3A274FBDC6EA , NATIVE_034072E9F72EC922 , RUST_034072E9F72EC922 , REFERENCE_034072E9F72EC922 , NATIVE_09747244997F55D4 , RUST_09747244997F55D4 , REFERENCE_09747244997F55D4 , NATIVE_F47D8C9A102E3ECB , RUST_F47D8C9A102E3ECB , REFERENCE_F47D8C9A102E3ECB , NATIVE_70FD3454F326768F , RUST_70FD3454F326768F , REFERENCE_70FD3454F326768F , NATIVE_9A56EADF22DF96D1 , RUST_9A56EADF22DF96D1 , REFERENCE_9A56EADF22DF96D1 , NATIVE_F513ECB2FCDCC3D5 , RUST_F513ECB2FCDCC3D5 , REFERENCE_F513ECB2FCDCC3D5 , NATIVE_2E7DF96AC64E70AA , RUST_2E7DF96AC64E70AA , REFERENCE_2E7DF96AC64E70AA , NATIVE_AB28DD71A5B6A332 , RUST_AB28DD71A5B6A332 , REFERENCE_AB28DD71A5B6A332 , NATIVE_ECAFDD4D5BD577BA , RUST_ECAFDD4D5BD577BA , REFERENCE_ECAFDD4D5BD577BA , NATIVE_12F2AA49CC82B3C4 , RUST_12F2AA49CC82B3C4 , REFERENCE_12F2AA49CC82B3C4 , NATIVE_C3DEADEBD033B0C2 , RUST_C3DEADEBD033B0C2 , REFERENCE_C3DEADEBD033B0C2 , NATIVE_B2436325D9199EFB , RUST_B2436325D9199EFB , REFERENCE_B2436325D9199EFB , NATIVE_9B88EA94787FD1BF , RUST_9B88EA94787FD1BF , REFERENCE_9B88EA94787FD1BF , NATIVE_7578A23BC4936476 , RUST_7578A23BC4936476 , REFERENCE_7578A23BC4936476 , NATIVE_C050B7091FA5F8B0 , RUST_C050B7091FA5F8B0 , REFERENCE_C050B7091FA5F8B0 , NATIVE_AD886D257C9AB6B2 , RUST_AD886D257C9AB6B2 , REFERENCE_AD886D257C9AB6B2 , NATIVE_15B13C4C48AE5FF1 , RUST_15B13C4C48AE5FF1 , REFERENCE_15B13C4C48AE5FF1 , NATIVE_B2C0A563BA087CFB , RUST_B2C0A563BA087CFB , REFERENCE_B2C0A563BA087CFB , NATIVE_EBD7EE9A7F848533 , RUST_EBD7EE9A7F848533 , REFERENCE_EBD7EE9A7F848533 , NATIVE_4252F2BB107A90F0 , RUST_4252F2BB107A90F0 , REFERENCE_4252F2BB107A90F0 , NATIVE_2A9074072F675309 , RUST_2A9074072F675309 , REFERENCE_2A9074072F675309 , NATIVE_4DC5D2D01EC0DA12 , RUST_4DC5D2D01EC0DA12 , REFERENCE_4DC5D2D01EC0DA12 , NATIVE_590DE021EC9A2FB3 , RUST_590DE021EC9A2FB3 , REFERENCE_590DE021EC9A2FB3 , NATIVE_7FAE50524AE15621 , RUST_7FAE50524AE15621 , REFERENCE_7FAE50524AE15621 , NATIVE_F98E946FB5C1AE2C , RUST_F98E946FB5C1AE2C , REFERENCE_F98E946FB5C1AE2C , NATIVE_516DA533F4125CB8 , RUST_516DA533F4125CB8 , REFERENCE_516DA533F4125CB8 , RUST_AC2FE3F0B0980B23 , REFERENCE_AC2FE3F0B0980B23 , RUST_0391137DF43134EA , REFERENCE_0391137DF43134EA , NATIVE_41685A5D99DE3C57 , RUST_41685A5D99DE3C57 , REFERENCE_41685A5D99DE3C57 , NATIVE_6F84D206980CD977 , RUST_6F84D206980CD977 , REFERENCE_6F84D206980CD977 , NATIVE_D90D160B2B0405FB , RUST_D90D160B2B0405FB , REFERENCE_D90D160B2B0405FB] , } , } ,);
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
