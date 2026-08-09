//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_anchored_003";
regexity::regex!(Native0, "^([0-9a-z_-]+)\\?(.*)=(.*)$", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^([0-9a-z_-]+)\\?(.*)=(.*)$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^([\\w]+)(\\(?\\d*\\)?)$", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^([\\w]+)(\\(?\\d*\\)?)$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^(\\D+)(\\d+)$", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^(\\D+)(\\d+)$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^([^ \\t=;]+)", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^([^ \\t=;]+)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^([^\\x00-\\x20\\x29\\x7F]+)", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^([^\\x00-\\x20\\x29\\x7F]+)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\A([^\\s\\\\'\"]+)", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\A([^\\s\\\\'\"]+)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^([\\w\\-\\+\\.]+)", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^([\\w\\-\\+\\.]+)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^([-+\\.\\w\\/]+)$", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^([-+\\.\\w\\/]+)$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^(\\S+)\\s+([^\\n]+)", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^(\\S+)\\s+([^\\n]+)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^(?<login>[^\\s]+)\\s+(?<user>[^\\s]+)\\s+(?<range>[^\\s]+)",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^(?<login>[^\\s]+)\\s+(?<user>[^\\s]+)\\s+(?<range>[^\\s]+)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^(?<user>[^\\s]+)\\s+(?<prefix>[^\\s]+)\\s+(?<level>[^\\s]+)\\s+(?<range>[^\\s]+)\\s+(?<roles>.*)$",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^(?<user>[^\\s]+)\\s+(?<prefix>[^\\s]+)\\s+(?<level>[^\\s]+)\\s+(?<range>[^\\s]+)\\s+(?<roles>.*)$",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^(\\d+)\\s+(\\d+)\\s+(\\d+)\\s+(\\d+)\\s*(.*)",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^(\\d+)\\s+(\\d+)\\s+(\\d+)\\s+(\\d+)\\s*(.*)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^([^\\s]+)\\s+(.*)", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^([^\\s]+)\\s+(.*)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^(.+)\\s+AS\\s+(.+)$", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^(.+)\\s+AS\\s+(.+)$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^([\\d.]+)\\s*(.*)", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^([\\d.]+)\\s*(.*)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^([^0-9\\s]+).*", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^([^0-9\\s]+).*", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^(\\w+)\\s*\\[(.*)\\]$", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^(\\w+)\\s*\\[(.*)\\]$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^(\\d+)(y|d|h|m|s)?$", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^(\\d+)(y|d|h|m|s)?$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^([^:]+)(:)?(\\/\\/)?$", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^([^:]+)(:)?(\\/\\/)?$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^([\\w-]+)\\.?([\\w-]*)$", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^([\\w-]+)\\.?([\\w-]*)$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^(\\S+)\\s(\\w+\\s+\\w+\\s+\\d+\\s+\\d+:\\d+:\\d+\\s+\\d+)",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "^(\\S+)\\s(\\w+\\s+\\w+\\s+\\d+\\s+\\d+:\\d+:\\d+\\s+\\d+)",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "^([\\d\\.]+)\\s(\\w+)\\s(\\-?[\\dA-F]+)\\s+(\\S+)\\s([\\dA-F]+)",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "^([\\d\\.]+)\\s(\\w+)\\s(\\-?[\\dA-F]+)\\s+(\\S+)\\s([\\dA-F]+)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^(\\d+)\\s(\\w+)\\s\\d\\d(\\d\\d)",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^(\\d+)\\s(\\w+)\\s\\d\\d(\\d\\d)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^(\\S+) (\\S+\\s+\\S+)", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^(\\S+) (\\S+\\s+\\S+)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^(\\d+)\\.(\\d\\d\\d)(\\d*)", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^(\\d+)\\.(\\d\\d\\d)(\\d*)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^(\\w+)\\((.+?)\\)(.*)$", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^(\\w+)\\((.+?)\\)(.*)$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^([^/]+)/([a-zA-Z0-9_-]+)$", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^([^/]+)/([a-zA-Z0-9_-]+)$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^([^:]+):([0-9]+)$", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^([^:]+):([0-9]+)$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^(.+):([0-9]+)$", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^(.+):([0-9]+)$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^(\\w+)://([^/]+)(.+)/(.+)", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^(\\w+)://([^/]+)(.+)/(.+)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^([^:\\/]+):(\\d+)", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^([^:\\/]+):(\\d+)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^([^;]+);([^:]+)", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^([^;]+);([^:]+)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 9691usize,
        id: "caa72ec91c52cbd7",
        pattern: "^([0-9a-z_-]+)\\?(.*)=(.*)$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Dispatcher.php",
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
        index: 9754usize,
        id: "0c0847d34e7b513e",
        pattern: "^([\\w]+)(\\(?\\d*\\)?)$",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Updater/Migration/Db/AddIndex.php",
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
        index: 9910usize,
        id: "421417ccb34f9cdb",
        pattern: "^(\\D+)(\\d+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/VersionInformation.php",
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
        index: 9756usize,
        id: "6c97a9f30f6b862d",
        pattern: "^([^ \\t=;]+)",
        engine: "Perl Regexp",
        url: "https://github.com/sullo/nikto/blob/312645d873478a77986627ab1fc8cffe595e85d4/program/plugins/LW2.pm",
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
        index: 9816usize,
        id: "7e8df0440229a5ae",
        pattern: "^([^\\x00-\\x20\\x29\\x7F]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_imap_generic.php",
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
        index: 7037usize,
        id: "f73b673ca115a536",
        pattern: "\\A([^\\s\\\\'\"]+)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/Text/ParseWords.pm",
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
        index: 9747usize,
        id: "fe360ede9f64f8e0",
        pattern: "^([\\w\\-\\+\\.]+)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/Parse/PMFile.pm",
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
        index: 9633usize,
        id: "1c95024ed8a9ff57",
        pattern: "^([-+\\.\\w\\/]+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/DevOps/StaticAnalyze/Danger/Rules/InvalidFileNameCharacters.php",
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
        index: 9927usize,
        id: "9cfb31122b8f5fde",
        pattern: "^(\\S+)\\s+([^\\n]+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/SeqIO/embldriver.pm",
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
        index: 9354usize,
        id: "35f5f6d52cb93c86",
        pattern: "^(?<login>[^\\s]+)\\s+(?<user>[^\\s]+)\\s+(?<range>[^\\s]+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/chef/chef/blob/7660208e142a6c48eaee90b27a19e4f88624bee0/lib/chef/resource/selinux_login.rb",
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
        index: 9456usize,
        id: "57ddee8f65478530",
        pattern: "^(?<user>[^\\s]+)\\s+(?<prefix>[^\\s]+)\\s+(?<level>[^\\s]+)\\s+(?<range>[^\\s]+)\\s+(?<roles>.*)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/chef/chef/blob/7660208e142a6c48eaee90b27a19e4f88624bee0/lib/chef/resource/selinux_user.rb",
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
        index: 9977usize,
        id: "6562a4a62992f669",
        pattern: "^(\\d+)\\s+(\\d+)\\s+(\\d+)\\s+(\\d+)\\s*(.*)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Tools/ESTScan.pm",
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
        index: 9812usize,
        id: "8befa68094586bd7",
        pattern: "^([^\\s]+)\\s+(.*)",
        engine: "PHP PCRE2",
        url: "https://github.com/squizlabs/PHP_CodeSniffer/blob/c6c65ca0dc8608ba87631523b97b2f8d5351a854/src/Standards/PEAR/Sniffs/Commenting/FileCommentSniff.php",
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
        index: 8922usize,
        id: "c6f84bf3136d2887",
        pattern: "^(.+)\\s+AS\\s+(.+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/libs/Zend/Db/Select.php",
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
        index: 9723usize,
        id: "0b09090d87b202dd",
        pattern: "^([\\d.]+)\\s*(.*)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Tools/ESTScan.pm",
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
        index: 9778usize,
        id: "488fca7fde2c62f0",
        pattern: "^([^0-9\\s]+).*",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/lm/build.pl",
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
        index: 10082usize,
        id: "06dde27f6ebcfd6a",
        pattern: "^(\\w+)\\s*\\[(.*)\\]$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/src/Core/ExtraProperty/Form/ConstraintRowPresenter.php",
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
        index: 9963usize,
        id: "e085ecba6bac2db6",
        pattern: "^(\\d+)(y|d|h|m|s)?$",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/settings/ttl_setting.rb",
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
        index: 9784usize,
        id: "5f2c822d34c262bd",
        pattern: "^([^:]+)(:)?(\\/\\/)?$",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/actionpack/lib/action_dispatch/http/url.rb",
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
        index: 9740usize,
        id: "dbadd742d5a4fe6b",
        pattern: "^([\\w-]+)\\.?([\\w-]*)$",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/System/SystemConfig/Service/ConfigurationService.php",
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
        index: 9925usize,
        id: "d9966f7fa02dc865",
        pattern: "^(\\S+)\\s(\\w+\\s+\\w+\\s+\\d+\\s+\\d+:\\d+:\\d+\\s+\\d+)",
        engine: "PCRE",
        url: "https://github.com/cornet/ccze/blob/da40b194db910de610faccbabe559ed79c0b4411/src/mod_super.c",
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
        index: 9726usize,
        id: "0fc90a61693fad52",
        pattern: "^([\\d\\.]+)\\s(\\w+)\\s(\\-?[\\dA-F]+)\\s+(\\S+)\\s([\\dA-F]+)",
        engine: "PCRE",
        url: "https://github.com/cornet/ccze/blob/da40b194db910de610faccbabe559ed79c0b4411/src/mod_squid.c",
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
        index: 9975usize,
        id: "e532f8ea9180f245",
        pattern: "^(\\d+)\\s(\\w+)\\s\\d\\d(\\d\\d)",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-cvsserver.perl",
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
        index: 9917usize,
        id: "b344587c6d1bf1c7",
        pattern: "^(\\S+) (\\S+\\s+\\S+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/SearchIO/blast_pull.pm",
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
        index: 9973usize,
        id: "55183da5e0371f33",
        pattern: "^(\\d+)\\.(\\d\\d\\d)(\\d*)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/testdist/MI-EUMM/inc/Module/Install/Metadata.pm",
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
        index: 10078usize,
        id: "7015a348054a2627",
        pattern: "^(\\w+)\\((.+?)\\)(.*)$",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/db/QueryBuilder.php",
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
        index: 9775usize,
        id: "58a88d2c713fe299",
        pattern: "^([^/]+)/([a-zA-Z0-9_-]+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_plugin_api.php",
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
        index: 9787usize,
        id: "dce649c5130c66d1",
        pattern: "^([^:]+):([0-9]+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Nonce.php",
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
        index: 8914usize,
        id: "f33ec6f63423c719",
        pattern: "^(.+):([0-9]+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/Seldaek/monolog/blob/2a50ae6f387a6da963bf2e2662803a01517a58ca/src/Monolog/Formatter/GelfMessageFormatter.php",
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
        index: 10077usize,
        id: "b1190c295d02dc0c",
        pattern: "^(\\w+)://([^/]+)(.+)/(.+)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/testdist/MI-EUMM/inc/Module/Install/Fetch.pm",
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
        index: 9781usize,
        id: "1d3838715b7570ea",
        pattern: "^([^:\\/]+):(\\d+)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/Mailer.pm",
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
        index: 9792usize,
        id: "63cb7df0e99bd491",
        pattern: "^([^;]+);([^:]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_vcard.php",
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
    fn setup_native_caa72ec91c52cbd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CAA72EC91C52CBD7,
        GROUP_NAME,
        "count_pcre_0_9a_z_caa72ec91c52cbd7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_caa72ec91c52cbd7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_caa72ec91c52cbd7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_caa72ec91c52cbd7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_caa72ec91c52cbd7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_caa72ec91c52cbd7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_caa72ec91c52cbd7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_caa72ec91c52cbd7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_caa72ec91c52cbd7)]
    #[bench::space_run(args = (8usize), setup = setup_native_caa72ec91c52cbd7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_caa72ec91c52cbd7)]
    #[bench::alternating(args = (10usize), setup = setup_native_caa72ec91c52cbd7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_caa72ec91c52cbd7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_caa72ec91c52cbd7)]
    fn native_caa72ec91c52cbd7(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_caa72ec91c52cbd7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_caa72ec91c52cbd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CAA72EC91C52CBD7,
        GROUP_NAME,
        "count_rust_0_9a_z_caa72ec91c52cbd7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_caa72ec91c52cbd7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_caa72ec91c52cbd7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_caa72ec91c52cbd7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_caa72ec91c52cbd7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_caa72ec91c52cbd7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_caa72ec91c52cbd7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_caa72ec91c52cbd7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_caa72ec91c52cbd7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_caa72ec91c52cbd7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_caa72ec91c52cbd7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_caa72ec91c52cbd7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_caa72ec91c52cbd7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_caa72ec91c52cbd7)]
    fn rust_caa72ec91c52cbd7(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_caa72ec91c52cbd7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_caa72ec91c52cbd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CAA72EC91C52CBD7,
        GROUP_NAME,
        "count_rust_0_9a_z_caa72ec91c52cbd7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_caa72ec91c52cbd7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_caa72ec91c52cbd7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_caa72ec91c52cbd7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_caa72ec91c52cbd7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_caa72ec91c52cbd7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_caa72ec91c52cbd7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_caa72ec91c52cbd7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_caa72ec91c52cbd7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_caa72ec91c52cbd7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_caa72ec91c52cbd7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_caa72ec91c52cbd7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_caa72ec91c52cbd7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_caa72ec91c52cbd7)]
    fn reference_caa72ec91c52cbd7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_caa72ec91c52cbd7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0c0847d34e7b513e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_0C0847D34E7B513E, GROUP_NAME, "count_pcre_w_d_0c0847d34e7b513e")]
    #[bench::empty(args = (0usize), setup = setup_native_0c0847d34e7b513e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0c0847d34e7b513e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0c0847d34e7b513e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0c0847d34e7b513e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0c0847d34e7b513e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0c0847d34e7b513e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0c0847d34e7b513e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0c0847d34e7b513e)]
    #[bench::space_run(args = (8usize), setup = setup_native_0c0847d34e7b513e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0c0847d34e7b513e)]
    #[bench::alternating(args = (10usize), setup = setup_native_0c0847d34e7b513e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0c0847d34e7b513e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0c0847d34e7b513e)]
    fn native_0c0847d34e7b513e(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0c0847d34e7b513e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0c0847d34e7b513e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0C0847D34E7B513E, GROUP_NAME, "count_rust_w_d_0c0847d34e7b513e")]
    #[bench::empty(args = (0usize), setup = setup_rust_0c0847d34e7b513e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0c0847d34e7b513e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0c0847d34e7b513e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0c0847d34e7b513e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0c0847d34e7b513e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0c0847d34e7b513e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0c0847d34e7b513e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0c0847d34e7b513e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0c0847d34e7b513e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0c0847d34e7b513e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0c0847d34e7b513e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0c0847d34e7b513e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0c0847d34e7b513e)]
    fn rust_0c0847d34e7b513e(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0c0847d34e7b513e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0c0847d34e7b513e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0C0847D34E7B513E,
        GROUP_NAME,
        "count_rust_w_d_0c0847d34e7b513e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0c0847d34e7b513e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0c0847d34e7b513e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0c0847d34e7b513e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0c0847d34e7b513e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0c0847d34e7b513e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0c0847d34e7b513e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0c0847d34e7b513e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0c0847d34e7b513e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0c0847d34e7b513e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0c0847d34e7b513e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0c0847d34e7b513e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0c0847d34e7b513e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0c0847d34e7b513e)]
    fn reference_0c0847d34e7b513e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0c0847d34e7b513e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_421417ccb34f9cdb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_421417CCB34F9CDB, GROUP_NAME, "count_pcre_d_d_421417ccb34f9cdb")]
    #[bench::empty(args = (0usize), setup = setup_native_421417ccb34f9cdb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_421417ccb34f9cdb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_421417ccb34f9cdb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_421417ccb34f9cdb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_421417ccb34f9cdb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_421417ccb34f9cdb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_421417ccb34f9cdb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_421417ccb34f9cdb)]
    #[bench::space_run(args = (8usize), setup = setup_native_421417ccb34f9cdb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_421417ccb34f9cdb)]
    #[bench::alternating(args = (10usize), setup = setup_native_421417ccb34f9cdb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_421417ccb34f9cdb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_421417ccb34f9cdb)]
    fn native_421417ccb34f9cdb(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_421417ccb34f9cdb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_421417ccb34f9cdb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_421417CCB34F9CDB, GROUP_NAME, "count_rust_d_d_421417ccb34f9cdb")]
    #[bench::empty(args = (0usize), setup = setup_rust_421417ccb34f9cdb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_421417ccb34f9cdb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_421417ccb34f9cdb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_421417ccb34f9cdb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_421417ccb34f9cdb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_421417ccb34f9cdb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_421417ccb34f9cdb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_421417ccb34f9cdb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_421417ccb34f9cdb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_421417ccb34f9cdb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_421417ccb34f9cdb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_421417ccb34f9cdb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_421417ccb34f9cdb)]
    fn rust_421417ccb34f9cdb(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_421417ccb34f9cdb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_421417ccb34f9cdb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_421417CCB34F9CDB,
        GROUP_NAME,
        "count_rust_d_d_421417ccb34f9cdb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_421417ccb34f9cdb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_421417ccb34f9cdb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_421417ccb34f9cdb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_421417ccb34f9cdb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_421417ccb34f9cdb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_421417ccb34f9cdb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_421417ccb34f9cdb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_421417ccb34f9cdb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_421417ccb34f9cdb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_421417ccb34f9cdb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_421417ccb34f9cdb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_421417ccb34f9cdb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_421417ccb34f9cdb)]
    fn reference_421417ccb34f9cdb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_421417ccb34f9cdb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6c97a9f30f6b862d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_6C97A9F30F6B862D, GROUP_NAME, "count_pcre_t_6c97a9f30f6b862d")]
    #[bench::empty(args = (0usize), setup = setup_native_6c97a9f30f6b862d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6c97a9f30f6b862d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6c97a9f30f6b862d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6c97a9f30f6b862d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6c97a9f30f6b862d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6c97a9f30f6b862d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6c97a9f30f6b862d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6c97a9f30f6b862d)]
    #[bench::space_run(args = (8usize), setup = setup_native_6c97a9f30f6b862d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6c97a9f30f6b862d)]
    #[bench::alternating(args = (10usize), setup = setup_native_6c97a9f30f6b862d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6c97a9f30f6b862d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6c97a9f30f6b862d)]
    fn native_6c97a9f30f6b862d(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6c97a9f30f6b862d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6c97a9f30f6b862d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6C97A9F30F6B862D, GROUP_NAME, "count_rust_t_6c97a9f30f6b862d")]
    #[bench::empty(args = (0usize), setup = setup_rust_6c97a9f30f6b862d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6c97a9f30f6b862d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6c97a9f30f6b862d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6c97a9f30f6b862d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6c97a9f30f6b862d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6c97a9f30f6b862d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6c97a9f30f6b862d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6c97a9f30f6b862d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6c97a9f30f6b862d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6c97a9f30f6b862d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6c97a9f30f6b862d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6c97a9f30f6b862d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6c97a9f30f6b862d)]
    fn rust_6c97a9f30f6b862d(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6c97a9f30f6b862d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c97a9f30f6b862d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C97A9F30F6B862D,
        GROUP_NAME,
        "count_rust_t_6c97a9f30f6b862d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c97a9f30f6b862d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c97a9f30f6b862d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c97a9f30f6b862d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c97a9f30f6b862d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c97a9f30f6b862d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c97a9f30f6b862d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c97a9f30f6b862d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c97a9f30f6b862d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c97a9f30f6b862d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c97a9f30f6b862d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c97a9f30f6b862d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c97a9f30f6b862d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c97a9f30f6b862d)]
    fn reference_6c97a9f30f6b862d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c97a9f30f6b862d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7e8df0440229a5ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7E8DF0440229A5AE,
        GROUP_NAME,
        "count_pcre_x00_x20_x29_x7f_7e8df0440229a5ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7e8df0440229a5ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7e8df0440229a5ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7e8df0440229a5ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7e8df0440229a5ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7e8df0440229a5ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7e8df0440229a5ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7e8df0440229a5ae)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7e8df0440229a5ae)]
    #[bench::space_run(args = (8usize), setup = setup_native_7e8df0440229a5ae)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7e8df0440229a5ae)]
    #[bench::alternating(args = (10usize), setup = setup_native_7e8df0440229a5ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7e8df0440229a5ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7e8df0440229a5ae)]
    fn native_7e8df0440229a5ae(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7e8df0440229a5ae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7e8df0440229a5ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7E8DF0440229A5AE,
        GROUP_NAME,
        "count_rust_x00_x20_x29_x7f_7e8df0440229a5ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7e8df0440229a5ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7e8df0440229a5ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7e8df0440229a5ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7e8df0440229a5ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7e8df0440229a5ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7e8df0440229a5ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7e8df0440229a5ae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7e8df0440229a5ae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7e8df0440229a5ae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7e8df0440229a5ae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7e8df0440229a5ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7e8df0440229a5ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7e8df0440229a5ae)]
    fn rust_7e8df0440229a5ae(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7e8df0440229a5ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7e8df0440229a5ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7E8DF0440229A5AE,
        GROUP_NAME,
        "count_rust_x00_x20_x29_x7f_7e8df0440229a5ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7e8df0440229a5ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7e8df0440229a5ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7e8df0440229a5ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7e8df0440229a5ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7e8df0440229a5ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7e8df0440229a5ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7e8df0440229a5ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7e8df0440229a5ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7e8df0440229a5ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7e8df0440229a5ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7e8df0440229a5ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7e8df0440229a5ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7e8df0440229a5ae)]
    fn reference_7e8df0440229a5ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7e8df0440229a5ae"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f73b673ca115a536(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_F73B673CA115A536, GROUP_NAME, "count_pcre_a_s_f73b673ca115a536")]
    #[bench::empty(args = (0usize), setup = setup_native_f73b673ca115a536)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f73b673ca115a536)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f73b673ca115a536)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f73b673ca115a536)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f73b673ca115a536)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f73b673ca115a536)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f73b673ca115a536)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f73b673ca115a536)]
    #[bench::space_run(args = (8usize), setup = setup_native_f73b673ca115a536)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f73b673ca115a536)]
    #[bench::alternating(args = (10usize), setup = setup_native_f73b673ca115a536)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f73b673ca115a536)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f73b673ca115a536)]
    fn native_f73b673ca115a536(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f73b673ca115a536"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f73b673ca115a536(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F73B673CA115A536, GROUP_NAME, "count_rust_a_s_f73b673ca115a536")]
    #[bench::empty(args = (0usize), setup = setup_rust_f73b673ca115a536)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f73b673ca115a536)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f73b673ca115a536)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f73b673ca115a536)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f73b673ca115a536)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f73b673ca115a536)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f73b673ca115a536)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f73b673ca115a536)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f73b673ca115a536)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f73b673ca115a536)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f73b673ca115a536)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f73b673ca115a536)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f73b673ca115a536)]
    fn rust_f73b673ca115a536(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f73b673ca115a536"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f73b673ca115a536(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F73B673CA115A536,
        GROUP_NAME,
        "count_rust_a_s_f73b673ca115a536"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f73b673ca115a536)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f73b673ca115a536)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f73b673ca115a536)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f73b673ca115a536)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f73b673ca115a536)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f73b673ca115a536)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f73b673ca115a536)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f73b673ca115a536)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f73b673ca115a536)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f73b673ca115a536)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f73b673ca115a536)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f73b673ca115a536)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f73b673ca115a536)]
    fn reference_f73b673ca115a536(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f73b673ca115a536"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fe360ede9f64f8e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_FE360EDE9F64F8E0, GROUP_NAME, "count_pcre_w_fe360ede9f64f8e0")]
    #[bench::empty(args = (0usize), setup = setup_native_fe360ede9f64f8e0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fe360ede9f64f8e0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fe360ede9f64f8e0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fe360ede9f64f8e0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fe360ede9f64f8e0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fe360ede9f64f8e0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fe360ede9f64f8e0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fe360ede9f64f8e0)]
    #[bench::space_run(args = (8usize), setup = setup_native_fe360ede9f64f8e0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fe360ede9f64f8e0)]
    #[bench::alternating(args = (10usize), setup = setup_native_fe360ede9f64f8e0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fe360ede9f64f8e0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fe360ede9f64f8e0)]
    fn native_fe360ede9f64f8e0(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fe360ede9f64f8e0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fe360ede9f64f8e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FE360EDE9F64F8E0, GROUP_NAME, "count_rust_w_fe360ede9f64f8e0")]
    #[bench::empty(args = (0usize), setup = setup_rust_fe360ede9f64f8e0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fe360ede9f64f8e0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fe360ede9f64f8e0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fe360ede9f64f8e0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fe360ede9f64f8e0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fe360ede9f64f8e0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fe360ede9f64f8e0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fe360ede9f64f8e0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fe360ede9f64f8e0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fe360ede9f64f8e0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fe360ede9f64f8e0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fe360ede9f64f8e0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fe360ede9f64f8e0)]
    fn rust_fe360ede9f64f8e0(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fe360ede9f64f8e0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fe360ede9f64f8e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FE360EDE9F64F8E0,
        GROUP_NAME,
        "count_rust_w_fe360ede9f64f8e0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fe360ede9f64f8e0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fe360ede9f64f8e0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fe360ede9f64f8e0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fe360ede9f64f8e0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fe360ede9f64f8e0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fe360ede9f64f8e0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fe360ede9f64f8e0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fe360ede9f64f8e0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fe360ede9f64f8e0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fe360ede9f64f8e0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fe360ede9f64f8e0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fe360ede9f64f8e0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fe360ede9f64f8e0)]
    fn reference_fe360ede9f64f8e0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fe360ede9f64f8e0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1c95024ed8a9ff57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_1C95024ED8A9FF57, GROUP_NAME, "count_pcre_w_1c95024ed8a9ff57")]
    #[bench::empty(args = (0usize), setup = setup_native_1c95024ed8a9ff57)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1c95024ed8a9ff57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1c95024ed8a9ff57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1c95024ed8a9ff57)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1c95024ed8a9ff57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1c95024ed8a9ff57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1c95024ed8a9ff57)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1c95024ed8a9ff57)]
    #[bench::space_run(args = (8usize), setup = setup_native_1c95024ed8a9ff57)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1c95024ed8a9ff57)]
    #[bench::alternating(args = (10usize), setup = setup_native_1c95024ed8a9ff57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1c95024ed8a9ff57)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1c95024ed8a9ff57)]
    fn native_1c95024ed8a9ff57(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1c95024ed8a9ff57"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1c95024ed8a9ff57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1C95024ED8A9FF57, GROUP_NAME, "count_rust_w_1c95024ed8a9ff57")]
    #[bench::empty(args = (0usize), setup = setup_rust_1c95024ed8a9ff57)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1c95024ed8a9ff57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1c95024ed8a9ff57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1c95024ed8a9ff57)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1c95024ed8a9ff57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1c95024ed8a9ff57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1c95024ed8a9ff57)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1c95024ed8a9ff57)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1c95024ed8a9ff57)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1c95024ed8a9ff57)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1c95024ed8a9ff57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1c95024ed8a9ff57)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1c95024ed8a9ff57)]
    fn rust_1c95024ed8a9ff57(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1c95024ed8a9ff57"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1c95024ed8a9ff57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1C95024ED8A9FF57,
        GROUP_NAME,
        "count_rust_w_1c95024ed8a9ff57"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1c95024ed8a9ff57)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1c95024ed8a9ff57)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1c95024ed8a9ff57)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1c95024ed8a9ff57)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1c95024ed8a9ff57)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1c95024ed8a9ff57)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1c95024ed8a9ff57)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1c95024ed8a9ff57)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1c95024ed8a9ff57)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1c95024ed8a9ff57)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1c95024ed8a9ff57)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1c95024ed8a9ff57)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1c95024ed8a9ff57)]
    fn reference_1c95024ed8a9ff57(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1c95024ed8a9ff57"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9cfb31122b8f5fde(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9CFB31122B8F5FDE,
        GROUP_NAME,
        "count_pcre_s_s_n_9cfb31122b8f5fde"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9cfb31122b8f5fde)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9cfb31122b8f5fde)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9cfb31122b8f5fde)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9cfb31122b8f5fde)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9cfb31122b8f5fde)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9cfb31122b8f5fde)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9cfb31122b8f5fde)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9cfb31122b8f5fde)]
    #[bench::space_run(args = (8usize), setup = setup_native_9cfb31122b8f5fde)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9cfb31122b8f5fde)]
    #[bench::alternating(args = (10usize), setup = setup_native_9cfb31122b8f5fde)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9cfb31122b8f5fde)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9cfb31122b8f5fde)]
    fn native_9cfb31122b8f5fde(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9cfb31122b8f5fde"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9cfb31122b8f5fde(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9CFB31122B8F5FDE, GROUP_NAME, "count_rust_s_s_n_9cfb31122b8f5fde")]
    #[bench::empty(args = (0usize), setup = setup_rust_9cfb31122b8f5fde)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9cfb31122b8f5fde)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9cfb31122b8f5fde)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9cfb31122b8f5fde)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9cfb31122b8f5fde)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9cfb31122b8f5fde)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9cfb31122b8f5fde)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9cfb31122b8f5fde)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9cfb31122b8f5fde)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9cfb31122b8f5fde)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9cfb31122b8f5fde)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9cfb31122b8f5fde)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9cfb31122b8f5fde)]
    fn rust_9cfb31122b8f5fde(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9cfb31122b8f5fde"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9cfb31122b8f5fde(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9CFB31122B8F5FDE,
        GROUP_NAME,
        "count_rust_s_s_n_9cfb31122b8f5fde"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9cfb31122b8f5fde)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9cfb31122b8f5fde)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9cfb31122b8f5fde)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9cfb31122b8f5fde)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9cfb31122b8f5fde)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9cfb31122b8f5fde)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9cfb31122b8f5fde)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9cfb31122b8f5fde)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9cfb31122b8f5fde)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9cfb31122b8f5fde)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9cfb31122b8f5fde)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9cfb31122b8f5fde)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9cfb31122b8f5fde)]
    fn reference_9cfb31122b8f5fde(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9cfb31122b8f5fde"
        );
        std::hint::black_box(result)
    }
    fn setup_native_35f5f6d52cb93c86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_35F5F6D52CB93C86,
        GROUP_NAME,
        "count_pcre_login_s_s_user_35f5f6d52cb93c86"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_35f5f6d52cb93c86)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_35f5f6d52cb93c86)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_35f5f6d52cb93c86)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_35f5f6d52cb93c86)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_35f5f6d52cb93c86)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_35f5f6d52cb93c86)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_35f5f6d52cb93c86)]
    #[bench::zero_run(args = (7usize), setup = setup_native_35f5f6d52cb93c86)]
    #[bench::space_run(args = (8usize), setup = setup_native_35f5f6d52cb93c86)]
    #[bench::newline_run(args = (9usize), setup = setup_native_35f5f6d52cb93c86)]
    #[bench::alternating(args = (10usize), setup = setup_native_35f5f6d52cb93c86)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_35f5f6d52cb93c86)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_35f5f6d52cb93c86)]
    fn native_35f5f6d52cb93c86(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_35f5f6d52cb93c86"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_35f5f6d52cb93c86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_35F5F6D52CB93C86,
        GROUP_NAME,
        "count_rust_login_s_s_user_35f5f6d52cb93c86"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_35f5f6d52cb93c86)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_35f5f6d52cb93c86)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_35f5f6d52cb93c86)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_35f5f6d52cb93c86)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_35f5f6d52cb93c86)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_35f5f6d52cb93c86)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_35f5f6d52cb93c86)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_35f5f6d52cb93c86)]
    #[bench::space_run(args = (8usize), setup = setup_rust_35f5f6d52cb93c86)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_35f5f6d52cb93c86)]
    #[bench::alternating(args = (10usize), setup = setup_rust_35f5f6d52cb93c86)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_35f5f6d52cb93c86)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_35f5f6d52cb93c86)]
    fn rust_35f5f6d52cb93c86(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_35f5f6d52cb93c86"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_35f5f6d52cb93c86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_35F5F6D52CB93C86,
        GROUP_NAME,
        "count_rust_login_s_s_user_35f5f6d52cb93c86"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_35f5f6d52cb93c86)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_35f5f6d52cb93c86)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_35f5f6d52cb93c86)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_35f5f6d52cb93c86)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_35f5f6d52cb93c86)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_35f5f6d52cb93c86)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_35f5f6d52cb93c86)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_35f5f6d52cb93c86)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_35f5f6d52cb93c86)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_35f5f6d52cb93c86)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_35f5f6d52cb93c86)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_35f5f6d52cb93c86)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_35f5f6d52cb93c86)]
    fn reference_35f5f6d52cb93c86(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_35f5f6d52cb93c86"
        );
        std::hint::black_box(result)
    }
    fn setup_native_57ddee8f65478530(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_57DDEE8F65478530,
        GROUP_NAME,
        "count_pcre_user_s_s_prefix_57ddee8f65478530"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_57ddee8f65478530)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_57ddee8f65478530)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_57ddee8f65478530)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_57ddee8f65478530)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_57ddee8f65478530)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_57ddee8f65478530)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_57ddee8f65478530)]
    #[bench::zero_run(args = (7usize), setup = setup_native_57ddee8f65478530)]
    #[bench::space_run(args = (8usize), setup = setup_native_57ddee8f65478530)]
    #[bench::newline_run(args = (9usize), setup = setup_native_57ddee8f65478530)]
    #[bench::alternating(args = (10usize), setup = setup_native_57ddee8f65478530)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_57ddee8f65478530)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_57ddee8f65478530)]
    fn native_57ddee8f65478530(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_57ddee8f65478530"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_57ddee8f65478530(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_57DDEE8F65478530,
        GROUP_NAME,
        "count_rust_user_s_s_prefix_57ddee8f65478530"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_57ddee8f65478530)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_57ddee8f65478530)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_57ddee8f65478530)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_57ddee8f65478530)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_57ddee8f65478530)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_57ddee8f65478530)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_57ddee8f65478530)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_57ddee8f65478530)]
    #[bench::space_run(args = (8usize), setup = setup_rust_57ddee8f65478530)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_57ddee8f65478530)]
    #[bench::alternating(args = (10usize), setup = setup_rust_57ddee8f65478530)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_57ddee8f65478530)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_57ddee8f65478530)]
    fn rust_57ddee8f65478530(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_57ddee8f65478530"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_57ddee8f65478530(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_57DDEE8F65478530,
        GROUP_NAME,
        "count_rust_user_s_s_prefix_57ddee8f65478530"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_57ddee8f65478530)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_57ddee8f65478530)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_57ddee8f65478530)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_57ddee8f65478530)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_57ddee8f65478530)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_57ddee8f65478530)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_57ddee8f65478530)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_57ddee8f65478530)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_57ddee8f65478530)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_57ddee8f65478530)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_57ddee8f65478530)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_57ddee8f65478530)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_57ddee8f65478530)]
    fn reference_57ddee8f65478530(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_57ddee8f65478530"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6562a4a62992f669(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6562A4A62992F669,
        GROUP_NAME,
        "count_pcre_d_s_d_s_6562a4a62992f669"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6562a4a62992f669)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6562a4a62992f669)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6562a4a62992f669)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6562a4a62992f669)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6562a4a62992f669)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6562a4a62992f669)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6562a4a62992f669)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6562a4a62992f669)]
    #[bench::space_run(args = (8usize), setup = setup_native_6562a4a62992f669)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6562a4a62992f669)]
    #[bench::alternating(args = (10usize), setup = setup_native_6562a4a62992f669)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6562a4a62992f669)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6562a4a62992f669)]
    fn native_6562a4a62992f669(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6562a4a62992f669"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6562a4a62992f669(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6562A4A62992F669,
        GROUP_NAME,
        "count_rust_d_s_d_s_6562a4a62992f669"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6562a4a62992f669)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6562a4a62992f669)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6562a4a62992f669)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6562a4a62992f669)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6562a4a62992f669)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6562a4a62992f669)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6562a4a62992f669)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6562a4a62992f669)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6562a4a62992f669)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6562a4a62992f669)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6562a4a62992f669)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6562a4a62992f669)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6562a4a62992f669)]
    fn rust_6562a4a62992f669(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6562a4a62992f669"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6562a4a62992f669(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6562A4A62992F669,
        GROUP_NAME,
        "count_rust_d_s_d_s_6562a4a62992f669"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6562a4a62992f669)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6562a4a62992f669)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6562a4a62992f669)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6562a4a62992f669)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6562a4a62992f669)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6562a4a62992f669)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6562a4a62992f669)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6562a4a62992f669)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6562a4a62992f669)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6562a4a62992f669)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6562a4a62992f669)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6562a4a62992f669)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6562a4a62992f669)]
    fn reference_6562a4a62992f669(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6562a4a62992f669"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8befa68094586bd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8BEFA68094586BD7, GROUP_NAME, "count_rust_s_s_8befa68094586bd7")]
    #[bench::empty(args = (0usize), setup = setup_rust_8befa68094586bd7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8befa68094586bd7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8befa68094586bd7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8befa68094586bd7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8befa68094586bd7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8befa68094586bd7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8befa68094586bd7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8befa68094586bd7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8befa68094586bd7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8befa68094586bd7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8befa68094586bd7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8befa68094586bd7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8befa68094586bd7)]
    fn rust_8befa68094586bd7(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8befa68094586bd7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8befa68094586bd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8BEFA68094586BD7,
        GROUP_NAME,
        "count_rust_s_s_8befa68094586bd7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8befa68094586bd7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8befa68094586bd7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8befa68094586bd7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8befa68094586bd7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8befa68094586bd7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8befa68094586bd7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8befa68094586bd7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8befa68094586bd7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8befa68094586bd7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8befa68094586bd7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8befa68094586bd7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8befa68094586bd7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8befa68094586bd7)]
    fn reference_8befa68094586bd7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8befa68094586bd7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c6f84bf3136d2887(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C6F84BF3136D2887,
        GROUP_NAME,
        "count_pcre_s_as_s_c6f84bf3136d2887"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c6f84bf3136d2887)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c6f84bf3136d2887)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c6f84bf3136d2887)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c6f84bf3136d2887)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c6f84bf3136d2887)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c6f84bf3136d2887)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c6f84bf3136d2887)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c6f84bf3136d2887)]
    #[bench::space_run(args = (8usize), setup = setup_native_c6f84bf3136d2887)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c6f84bf3136d2887)]
    #[bench::alternating(args = (10usize), setup = setup_native_c6f84bf3136d2887)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c6f84bf3136d2887)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c6f84bf3136d2887)]
    fn native_c6f84bf3136d2887(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c6f84bf3136d2887"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c6f84bf3136d2887(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C6F84BF3136D2887,
        GROUP_NAME,
        "count_rust_s_as_s_c6f84bf3136d2887"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c6f84bf3136d2887)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c6f84bf3136d2887)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c6f84bf3136d2887)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c6f84bf3136d2887)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c6f84bf3136d2887)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c6f84bf3136d2887)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c6f84bf3136d2887)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c6f84bf3136d2887)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c6f84bf3136d2887)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c6f84bf3136d2887)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c6f84bf3136d2887)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c6f84bf3136d2887)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c6f84bf3136d2887)]
    fn rust_c6f84bf3136d2887(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c6f84bf3136d2887"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c6f84bf3136d2887(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C6F84BF3136D2887,
        GROUP_NAME,
        "count_rust_s_as_s_c6f84bf3136d2887"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c6f84bf3136d2887)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c6f84bf3136d2887)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c6f84bf3136d2887)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c6f84bf3136d2887)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c6f84bf3136d2887)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c6f84bf3136d2887)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c6f84bf3136d2887)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c6f84bf3136d2887)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c6f84bf3136d2887)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c6f84bf3136d2887)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c6f84bf3136d2887)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c6f84bf3136d2887)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c6f84bf3136d2887)]
    fn reference_c6f84bf3136d2887(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c6f84bf3136d2887"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0b09090d87b202dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_0B09090D87B202DD, GROUP_NAME, "count_pcre_d_s_0b09090d87b202dd")]
    #[bench::empty(args = (0usize), setup = setup_native_0b09090d87b202dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0b09090d87b202dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0b09090d87b202dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0b09090d87b202dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0b09090d87b202dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0b09090d87b202dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0b09090d87b202dd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0b09090d87b202dd)]
    #[bench::space_run(args = (8usize), setup = setup_native_0b09090d87b202dd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0b09090d87b202dd)]
    #[bench::alternating(args = (10usize), setup = setup_native_0b09090d87b202dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0b09090d87b202dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0b09090d87b202dd)]
    fn native_0b09090d87b202dd(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0b09090d87b202dd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0b09090d87b202dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0B09090D87B202DD, GROUP_NAME, "count_rust_d_s_0b09090d87b202dd")]
    #[bench::empty(args = (0usize), setup = setup_rust_0b09090d87b202dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0b09090d87b202dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0b09090d87b202dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0b09090d87b202dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0b09090d87b202dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0b09090d87b202dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0b09090d87b202dd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0b09090d87b202dd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0b09090d87b202dd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0b09090d87b202dd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0b09090d87b202dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0b09090d87b202dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0b09090d87b202dd)]
    fn rust_0b09090d87b202dd(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0b09090d87b202dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0b09090d87b202dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0B09090D87B202DD,
        GROUP_NAME,
        "count_rust_d_s_0b09090d87b202dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0b09090d87b202dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0b09090d87b202dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0b09090d87b202dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0b09090d87b202dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0b09090d87b202dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0b09090d87b202dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0b09090d87b202dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0b09090d87b202dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0b09090d87b202dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0b09090d87b202dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0b09090d87b202dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0b09090d87b202dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0b09090d87b202dd)]
    fn reference_0b09090d87b202dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0b09090d87b202dd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_488fca7fde2c62f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_488FCA7FDE2C62F0,
        GROUP_NAME,
        "count_pcre_0_9_s_488fca7fde2c62f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_488fca7fde2c62f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_488fca7fde2c62f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_488fca7fde2c62f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_488fca7fde2c62f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_488fca7fde2c62f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_488fca7fde2c62f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_488fca7fde2c62f0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_488fca7fde2c62f0)]
    #[bench::space_run(args = (8usize), setup = setup_native_488fca7fde2c62f0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_488fca7fde2c62f0)]
    #[bench::alternating(args = (10usize), setup = setup_native_488fca7fde2c62f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_488fca7fde2c62f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_488fca7fde2c62f0)]
    fn native_488fca7fde2c62f0(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_488fca7fde2c62f0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_488fca7fde2c62f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_488FCA7FDE2C62F0, GROUP_NAME, "count_rust_0_9_s_488fca7fde2c62f0")]
    #[bench::empty(args = (0usize), setup = setup_rust_488fca7fde2c62f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_488fca7fde2c62f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_488fca7fde2c62f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_488fca7fde2c62f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_488fca7fde2c62f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_488fca7fde2c62f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_488fca7fde2c62f0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_488fca7fde2c62f0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_488fca7fde2c62f0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_488fca7fde2c62f0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_488fca7fde2c62f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_488fca7fde2c62f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_488fca7fde2c62f0)]
    fn rust_488fca7fde2c62f0(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_488fca7fde2c62f0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_488fca7fde2c62f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_488FCA7FDE2C62F0,
        GROUP_NAME,
        "count_rust_0_9_s_488fca7fde2c62f0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_488fca7fde2c62f0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_488fca7fde2c62f0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_488fca7fde2c62f0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_488fca7fde2c62f0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_488fca7fde2c62f0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_488fca7fde2c62f0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_488fca7fde2c62f0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_488fca7fde2c62f0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_488fca7fde2c62f0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_488fca7fde2c62f0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_488fca7fde2c62f0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_488fca7fde2c62f0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_488fca7fde2c62f0)]
    fn reference_488fca7fde2c62f0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_488fca7fde2c62f0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_06dde27f6ebcfd6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_06DDE27F6EBCFD6A, GROUP_NAME, "count_pcre_w_s_06dde27f6ebcfd6a")]
    #[bench::empty(args = (0usize), setup = setup_native_06dde27f6ebcfd6a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_06dde27f6ebcfd6a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_06dde27f6ebcfd6a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_06dde27f6ebcfd6a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_06dde27f6ebcfd6a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_06dde27f6ebcfd6a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_06dde27f6ebcfd6a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_06dde27f6ebcfd6a)]
    #[bench::space_run(args = (8usize), setup = setup_native_06dde27f6ebcfd6a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_06dde27f6ebcfd6a)]
    #[bench::alternating(args = (10usize), setup = setup_native_06dde27f6ebcfd6a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_06dde27f6ebcfd6a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_06dde27f6ebcfd6a)]
    fn native_06dde27f6ebcfd6a(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_06dde27f6ebcfd6a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_06dde27f6ebcfd6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_06DDE27F6EBCFD6A, GROUP_NAME, "count_rust_w_s_06dde27f6ebcfd6a")]
    #[bench::empty(args = (0usize), setup = setup_rust_06dde27f6ebcfd6a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_06dde27f6ebcfd6a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_06dde27f6ebcfd6a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_06dde27f6ebcfd6a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_06dde27f6ebcfd6a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_06dde27f6ebcfd6a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_06dde27f6ebcfd6a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_06dde27f6ebcfd6a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_06dde27f6ebcfd6a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_06dde27f6ebcfd6a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_06dde27f6ebcfd6a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_06dde27f6ebcfd6a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_06dde27f6ebcfd6a)]
    fn rust_06dde27f6ebcfd6a(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_06dde27f6ebcfd6a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_06dde27f6ebcfd6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_06DDE27F6EBCFD6A,
        GROUP_NAME,
        "count_rust_w_s_06dde27f6ebcfd6a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_06dde27f6ebcfd6a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_06dde27f6ebcfd6a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_06dde27f6ebcfd6a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_06dde27f6ebcfd6a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_06dde27f6ebcfd6a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_06dde27f6ebcfd6a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_06dde27f6ebcfd6a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_06dde27f6ebcfd6a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_06dde27f6ebcfd6a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_06dde27f6ebcfd6a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_06dde27f6ebcfd6a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_06dde27f6ebcfd6a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_06dde27f6ebcfd6a)]
    fn reference_06dde27f6ebcfd6a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_06dde27f6ebcfd6a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e085ecba6bac2db6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E085ECBA6BAC2DB6,
        GROUP_NAME,
        "count_pcre_d_y_d_h_e085ecba6bac2db6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e085ecba6bac2db6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e085ecba6bac2db6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e085ecba6bac2db6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e085ecba6bac2db6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e085ecba6bac2db6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e085ecba6bac2db6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e085ecba6bac2db6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e085ecba6bac2db6)]
    #[bench::space_run(args = (8usize), setup = setup_native_e085ecba6bac2db6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e085ecba6bac2db6)]
    #[bench::alternating(args = (10usize), setup = setup_native_e085ecba6bac2db6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e085ecba6bac2db6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e085ecba6bac2db6)]
    fn native_e085ecba6bac2db6(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e085ecba6bac2db6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e085ecba6bac2db6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E085ECBA6BAC2DB6,
        GROUP_NAME,
        "count_rust_d_y_d_h_e085ecba6bac2db6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e085ecba6bac2db6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e085ecba6bac2db6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e085ecba6bac2db6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e085ecba6bac2db6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e085ecba6bac2db6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e085ecba6bac2db6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e085ecba6bac2db6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e085ecba6bac2db6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e085ecba6bac2db6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e085ecba6bac2db6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e085ecba6bac2db6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e085ecba6bac2db6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e085ecba6bac2db6)]
    fn rust_e085ecba6bac2db6(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e085ecba6bac2db6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e085ecba6bac2db6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E085ECBA6BAC2DB6,
        GROUP_NAME,
        "count_rust_d_y_d_h_e085ecba6bac2db6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e085ecba6bac2db6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e085ecba6bac2db6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e085ecba6bac2db6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e085ecba6bac2db6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e085ecba6bac2db6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e085ecba6bac2db6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e085ecba6bac2db6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e085ecba6bac2db6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e085ecba6bac2db6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e085ecba6bac2db6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e085ecba6bac2db6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e085ecba6bac2db6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e085ecba6bac2db6)]
    fn reference_e085ecba6bac2db6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e085ecba6bac2db6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5f2c822d34c262bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5F2C822D34C262BD,
        GROUP_NAME,
        "count_pcre_pattern_5f2c822d34c262bd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5f2c822d34c262bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5f2c822d34c262bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5f2c822d34c262bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5f2c822d34c262bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5f2c822d34c262bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5f2c822d34c262bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5f2c822d34c262bd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5f2c822d34c262bd)]
    #[bench::space_run(args = (8usize), setup = setup_native_5f2c822d34c262bd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5f2c822d34c262bd)]
    #[bench::alternating(args = (10usize), setup = setup_native_5f2c822d34c262bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5f2c822d34c262bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5f2c822d34c262bd)]
    fn native_5f2c822d34c262bd(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5f2c822d34c262bd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5f2c822d34c262bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5F2C822D34C262BD,
        GROUP_NAME,
        "count_rust_pattern_5f2c822d34c262bd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5f2c822d34c262bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5f2c822d34c262bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5f2c822d34c262bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5f2c822d34c262bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5f2c822d34c262bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5f2c822d34c262bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5f2c822d34c262bd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5f2c822d34c262bd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5f2c822d34c262bd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5f2c822d34c262bd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5f2c822d34c262bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5f2c822d34c262bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5f2c822d34c262bd)]
    fn rust_5f2c822d34c262bd(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5f2c822d34c262bd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5f2c822d34c262bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5F2C822D34C262BD,
        GROUP_NAME,
        "count_rust_pattern_5f2c822d34c262bd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5f2c822d34c262bd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5f2c822d34c262bd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5f2c822d34c262bd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5f2c822d34c262bd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5f2c822d34c262bd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5f2c822d34c262bd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5f2c822d34c262bd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5f2c822d34c262bd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5f2c822d34c262bd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5f2c822d34c262bd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5f2c822d34c262bd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5f2c822d34c262bd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5f2c822d34c262bd)]
    fn reference_5f2c822d34c262bd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5f2c822d34c262bd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dbadd742d5a4fe6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_DBADD742D5A4FE6B, GROUP_NAME, "count_pcre_w_w_dbadd742d5a4fe6b")]
    #[bench::empty(args = (0usize), setup = setup_native_dbadd742d5a4fe6b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dbadd742d5a4fe6b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dbadd742d5a4fe6b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dbadd742d5a4fe6b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dbadd742d5a4fe6b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dbadd742d5a4fe6b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dbadd742d5a4fe6b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dbadd742d5a4fe6b)]
    #[bench::space_run(args = (8usize), setup = setup_native_dbadd742d5a4fe6b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dbadd742d5a4fe6b)]
    #[bench::alternating(args = (10usize), setup = setup_native_dbadd742d5a4fe6b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dbadd742d5a4fe6b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dbadd742d5a4fe6b)]
    fn native_dbadd742d5a4fe6b(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dbadd742d5a4fe6b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dbadd742d5a4fe6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DBADD742D5A4FE6B, GROUP_NAME, "count_rust_w_w_dbadd742d5a4fe6b")]
    #[bench::empty(args = (0usize), setup = setup_rust_dbadd742d5a4fe6b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dbadd742d5a4fe6b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dbadd742d5a4fe6b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dbadd742d5a4fe6b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dbadd742d5a4fe6b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dbadd742d5a4fe6b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dbadd742d5a4fe6b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dbadd742d5a4fe6b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dbadd742d5a4fe6b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dbadd742d5a4fe6b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dbadd742d5a4fe6b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dbadd742d5a4fe6b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dbadd742d5a4fe6b)]
    fn rust_dbadd742d5a4fe6b(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dbadd742d5a4fe6b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dbadd742d5a4fe6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DBADD742D5A4FE6B,
        GROUP_NAME,
        "count_rust_w_w_dbadd742d5a4fe6b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dbadd742d5a4fe6b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dbadd742d5a4fe6b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dbadd742d5a4fe6b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dbadd742d5a4fe6b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dbadd742d5a4fe6b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dbadd742d5a4fe6b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dbadd742d5a4fe6b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dbadd742d5a4fe6b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dbadd742d5a4fe6b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dbadd742d5a4fe6b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dbadd742d5a4fe6b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dbadd742d5a4fe6b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dbadd742d5a4fe6b)]
    fn reference_dbadd742d5a4fe6b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dbadd742d5a4fe6b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d9966f7fa02dc865(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D9966F7FA02DC865,
        GROUP_NAME,
        "count_pcre_s_s_w_s_d9966f7fa02dc865"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d9966f7fa02dc865)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d9966f7fa02dc865)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d9966f7fa02dc865)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d9966f7fa02dc865)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d9966f7fa02dc865)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d9966f7fa02dc865)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d9966f7fa02dc865)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d9966f7fa02dc865)]
    #[bench::space_run(args = (8usize), setup = setup_native_d9966f7fa02dc865)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d9966f7fa02dc865)]
    #[bench::alternating(args = (10usize), setup = setup_native_d9966f7fa02dc865)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d9966f7fa02dc865)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d9966f7fa02dc865)]
    fn native_d9966f7fa02dc865(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d9966f7fa02dc865"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d9966f7fa02dc865(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D9966F7FA02DC865,
        GROUP_NAME,
        "count_rust_s_s_w_s_d9966f7fa02dc865"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d9966f7fa02dc865)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d9966f7fa02dc865)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d9966f7fa02dc865)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d9966f7fa02dc865)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d9966f7fa02dc865)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d9966f7fa02dc865)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d9966f7fa02dc865)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d9966f7fa02dc865)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d9966f7fa02dc865)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d9966f7fa02dc865)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d9966f7fa02dc865)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d9966f7fa02dc865)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d9966f7fa02dc865)]
    fn rust_d9966f7fa02dc865(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d9966f7fa02dc865"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d9966f7fa02dc865(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D9966F7FA02DC865,
        GROUP_NAME,
        "count_rust_s_s_w_s_d9966f7fa02dc865"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d9966f7fa02dc865)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d9966f7fa02dc865)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d9966f7fa02dc865)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d9966f7fa02dc865)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d9966f7fa02dc865)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d9966f7fa02dc865)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d9966f7fa02dc865)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d9966f7fa02dc865)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d9966f7fa02dc865)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d9966f7fa02dc865)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d9966f7fa02dc865)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d9966f7fa02dc865)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d9966f7fa02dc865)]
    fn reference_d9966f7fa02dc865(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d9966f7fa02dc865"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0fc90a61693fad52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0FC90A61693FAD52,
        GROUP_NAME,
        "count_pcre_d_s_w_s_0fc90a61693fad52"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0fc90a61693fad52)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0fc90a61693fad52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0fc90a61693fad52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0fc90a61693fad52)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0fc90a61693fad52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0fc90a61693fad52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0fc90a61693fad52)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0fc90a61693fad52)]
    #[bench::space_run(args = (8usize), setup = setup_native_0fc90a61693fad52)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0fc90a61693fad52)]
    #[bench::alternating(args = (10usize), setup = setup_native_0fc90a61693fad52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0fc90a61693fad52)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0fc90a61693fad52)]
    fn native_0fc90a61693fad52(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0fc90a61693fad52"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0fc90a61693fad52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0FC90A61693FAD52,
        GROUP_NAME,
        "count_rust_d_s_w_s_0fc90a61693fad52"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0fc90a61693fad52)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0fc90a61693fad52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0fc90a61693fad52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0fc90a61693fad52)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0fc90a61693fad52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0fc90a61693fad52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0fc90a61693fad52)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0fc90a61693fad52)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0fc90a61693fad52)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0fc90a61693fad52)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0fc90a61693fad52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0fc90a61693fad52)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0fc90a61693fad52)]
    fn rust_0fc90a61693fad52(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0fc90a61693fad52"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0fc90a61693fad52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0FC90A61693FAD52,
        GROUP_NAME,
        "count_rust_d_s_w_s_0fc90a61693fad52"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0fc90a61693fad52)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0fc90a61693fad52)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0fc90a61693fad52)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0fc90a61693fad52)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0fc90a61693fad52)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0fc90a61693fad52)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0fc90a61693fad52)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0fc90a61693fad52)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0fc90a61693fad52)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0fc90a61693fad52)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0fc90a61693fad52)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0fc90a61693fad52)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0fc90a61693fad52)]
    fn reference_0fc90a61693fad52(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0fc90a61693fad52"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e532f8ea9180f245(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E532F8EA9180F245,
        GROUP_NAME,
        "count_pcre_d_s_w_s_e532f8ea9180f245"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e532f8ea9180f245)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e532f8ea9180f245)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e532f8ea9180f245)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e532f8ea9180f245)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e532f8ea9180f245)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e532f8ea9180f245)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e532f8ea9180f245)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e532f8ea9180f245)]
    #[bench::space_run(args = (8usize), setup = setup_native_e532f8ea9180f245)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e532f8ea9180f245)]
    #[bench::alternating(args = (10usize), setup = setup_native_e532f8ea9180f245)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e532f8ea9180f245)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e532f8ea9180f245)]
    fn native_e532f8ea9180f245(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e532f8ea9180f245"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e532f8ea9180f245(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E532F8EA9180F245,
        GROUP_NAME,
        "count_rust_d_s_w_s_e532f8ea9180f245"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e532f8ea9180f245)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e532f8ea9180f245)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e532f8ea9180f245)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e532f8ea9180f245)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e532f8ea9180f245)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e532f8ea9180f245)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e532f8ea9180f245)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e532f8ea9180f245)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e532f8ea9180f245)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e532f8ea9180f245)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e532f8ea9180f245)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e532f8ea9180f245)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e532f8ea9180f245)]
    fn rust_e532f8ea9180f245(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e532f8ea9180f245"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e532f8ea9180f245(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E532F8EA9180F245,
        GROUP_NAME,
        "count_rust_d_s_w_s_e532f8ea9180f245"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e532f8ea9180f245)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e532f8ea9180f245)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e532f8ea9180f245)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e532f8ea9180f245)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e532f8ea9180f245)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e532f8ea9180f245)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e532f8ea9180f245)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e532f8ea9180f245)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e532f8ea9180f245)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e532f8ea9180f245)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e532f8ea9180f245)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e532f8ea9180f245)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e532f8ea9180f245)]
    fn reference_e532f8ea9180f245(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e532f8ea9180f245"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b344587c6d1bf1c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B344587C6D1BF1C7,
        GROUP_NAME,
        "count_pcre_s_s_s_s_b344587c6d1bf1c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b344587c6d1bf1c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b344587c6d1bf1c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b344587c6d1bf1c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b344587c6d1bf1c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b344587c6d1bf1c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b344587c6d1bf1c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b344587c6d1bf1c7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b344587c6d1bf1c7)]
    #[bench::space_run(args = (8usize), setup = setup_native_b344587c6d1bf1c7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b344587c6d1bf1c7)]
    #[bench::alternating(args = (10usize), setup = setup_native_b344587c6d1bf1c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b344587c6d1bf1c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b344587c6d1bf1c7)]
    fn native_b344587c6d1bf1c7(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b344587c6d1bf1c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b344587c6d1bf1c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B344587C6D1BF1C7,
        GROUP_NAME,
        "count_rust_s_s_s_s_b344587c6d1bf1c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b344587c6d1bf1c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b344587c6d1bf1c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b344587c6d1bf1c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b344587c6d1bf1c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b344587c6d1bf1c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b344587c6d1bf1c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b344587c6d1bf1c7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b344587c6d1bf1c7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b344587c6d1bf1c7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b344587c6d1bf1c7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b344587c6d1bf1c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b344587c6d1bf1c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b344587c6d1bf1c7)]
    fn rust_b344587c6d1bf1c7(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b344587c6d1bf1c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b344587c6d1bf1c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B344587C6D1BF1C7,
        GROUP_NAME,
        "count_rust_s_s_s_s_b344587c6d1bf1c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b344587c6d1bf1c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b344587c6d1bf1c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b344587c6d1bf1c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b344587c6d1bf1c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b344587c6d1bf1c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b344587c6d1bf1c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b344587c6d1bf1c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b344587c6d1bf1c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b344587c6d1bf1c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b344587c6d1bf1c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b344587c6d1bf1c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b344587c6d1bf1c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b344587c6d1bf1c7)]
    fn reference_b344587c6d1bf1c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b344587c6d1bf1c7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_55183da5e0371f33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_55183DA5E0371F33,
        GROUP_NAME,
        "count_pcre_d_d_d_d_55183da5e0371f33"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_55183da5e0371f33)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_55183da5e0371f33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_55183da5e0371f33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_55183da5e0371f33)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_55183da5e0371f33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_55183da5e0371f33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_55183da5e0371f33)]
    #[bench::zero_run(args = (7usize), setup = setup_native_55183da5e0371f33)]
    #[bench::space_run(args = (8usize), setup = setup_native_55183da5e0371f33)]
    #[bench::newline_run(args = (9usize), setup = setup_native_55183da5e0371f33)]
    #[bench::alternating(args = (10usize), setup = setup_native_55183da5e0371f33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_55183da5e0371f33)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_55183da5e0371f33)]
    fn native_55183da5e0371f33(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_55183da5e0371f33"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_55183da5e0371f33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_55183DA5E0371F33,
        GROUP_NAME,
        "count_rust_d_d_d_d_55183da5e0371f33"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_55183da5e0371f33)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_55183da5e0371f33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_55183da5e0371f33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_55183da5e0371f33)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_55183da5e0371f33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_55183da5e0371f33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_55183da5e0371f33)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_55183da5e0371f33)]
    #[bench::space_run(args = (8usize), setup = setup_rust_55183da5e0371f33)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_55183da5e0371f33)]
    #[bench::alternating(args = (10usize), setup = setup_rust_55183da5e0371f33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_55183da5e0371f33)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_55183da5e0371f33)]
    fn rust_55183da5e0371f33(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_55183da5e0371f33"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_55183da5e0371f33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_55183DA5E0371F33,
        GROUP_NAME,
        "count_rust_d_d_d_d_55183da5e0371f33"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_55183da5e0371f33)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_55183da5e0371f33)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_55183da5e0371f33)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_55183da5e0371f33)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_55183da5e0371f33)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_55183da5e0371f33)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_55183da5e0371f33)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_55183da5e0371f33)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_55183da5e0371f33)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_55183da5e0371f33)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_55183da5e0371f33)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_55183da5e0371f33)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_55183da5e0371f33)]
    fn reference_55183da5e0371f33(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_55183da5e0371f33"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7015a348054a2627(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_7015A348054A2627, GROUP_NAME, "count_pcre_w_7015a348054a2627")]
    #[bench::empty(args = (0usize), setup = setup_native_7015a348054a2627)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7015a348054a2627)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7015a348054a2627)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7015a348054a2627)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7015a348054a2627)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7015a348054a2627)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7015a348054a2627)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7015a348054a2627)]
    #[bench::space_run(args = (8usize), setup = setup_native_7015a348054a2627)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7015a348054a2627)]
    #[bench::alternating(args = (10usize), setup = setup_native_7015a348054a2627)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7015a348054a2627)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7015a348054a2627)]
    fn native_7015a348054a2627(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7015a348054a2627"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7015a348054a2627(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7015A348054A2627, GROUP_NAME, "count_rust_w_7015a348054a2627")]
    #[bench::empty(args = (0usize), setup = setup_rust_7015a348054a2627)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7015a348054a2627)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7015a348054a2627)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7015a348054a2627)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7015a348054a2627)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7015a348054a2627)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7015a348054a2627)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7015a348054a2627)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7015a348054a2627)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7015a348054a2627)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7015a348054a2627)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7015a348054a2627)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7015a348054a2627)]
    fn rust_7015a348054a2627(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7015a348054a2627"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7015a348054a2627(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7015A348054A2627,
        GROUP_NAME,
        "count_rust_w_7015a348054a2627"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7015a348054a2627)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7015a348054a2627)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7015a348054a2627)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7015a348054a2627)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7015a348054a2627)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7015a348054a2627)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7015a348054a2627)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7015a348054a2627)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7015a348054a2627)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7015a348054a2627)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7015a348054a2627)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7015a348054a2627)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7015a348054a2627)]
    fn reference_7015a348054a2627(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7015a348054a2627"
        );
        std::hint::black_box(result)
    }
    fn setup_native_58a88d2c713fe299(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_58A88D2C713FE299,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_58a88d2c713fe299"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_58a88d2c713fe299)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_58a88d2c713fe299)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_58a88d2c713fe299)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_58a88d2c713fe299)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_58a88d2c713fe299)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_58a88d2c713fe299)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_58a88d2c713fe299)]
    #[bench::zero_run(args = (7usize), setup = setup_native_58a88d2c713fe299)]
    #[bench::space_run(args = (8usize), setup = setup_native_58a88d2c713fe299)]
    #[bench::newline_run(args = (9usize), setup = setup_native_58a88d2c713fe299)]
    #[bench::alternating(args = (10usize), setup = setup_native_58a88d2c713fe299)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_58a88d2c713fe299)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_58a88d2c713fe299)]
    fn native_58a88d2c713fe299(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_58a88d2c713fe299"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_58a88d2c713fe299(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_58A88D2C713FE299,
        GROUP_NAME,
        "count_rust_a_za_z0_9_58a88d2c713fe299"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_58a88d2c713fe299)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_58a88d2c713fe299)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_58a88d2c713fe299)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_58a88d2c713fe299)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_58a88d2c713fe299)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_58a88d2c713fe299)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_58a88d2c713fe299)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_58a88d2c713fe299)]
    #[bench::space_run(args = (8usize), setup = setup_rust_58a88d2c713fe299)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_58a88d2c713fe299)]
    #[bench::alternating(args = (10usize), setup = setup_rust_58a88d2c713fe299)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_58a88d2c713fe299)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_58a88d2c713fe299)]
    fn rust_58a88d2c713fe299(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_58a88d2c713fe299"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_58a88d2c713fe299(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_58A88D2C713FE299,
        GROUP_NAME,
        "count_rust_a_za_z0_9_58a88d2c713fe299"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_58a88d2c713fe299)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_58a88d2c713fe299)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_58a88d2c713fe299)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_58a88d2c713fe299)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_58a88d2c713fe299)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_58a88d2c713fe299)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_58a88d2c713fe299)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_58a88d2c713fe299)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_58a88d2c713fe299)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_58a88d2c713fe299)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_58a88d2c713fe299)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_58a88d2c713fe299)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_58a88d2c713fe299)]
    fn reference_58a88d2c713fe299(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_58a88d2c713fe299"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dce649c5130c66d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_DCE649C5130C66D1, GROUP_NAME, "count_pcre_0_9_dce649c5130c66d1")]
    #[bench::empty(args = (0usize), setup = setup_native_dce649c5130c66d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dce649c5130c66d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dce649c5130c66d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dce649c5130c66d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dce649c5130c66d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dce649c5130c66d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dce649c5130c66d1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dce649c5130c66d1)]
    #[bench::space_run(args = (8usize), setup = setup_native_dce649c5130c66d1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dce649c5130c66d1)]
    #[bench::alternating(args = (10usize), setup = setup_native_dce649c5130c66d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dce649c5130c66d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dce649c5130c66d1)]
    fn native_dce649c5130c66d1(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dce649c5130c66d1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dce649c5130c66d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DCE649C5130C66D1, GROUP_NAME, "count_rust_0_9_dce649c5130c66d1")]
    #[bench::empty(args = (0usize), setup = setup_rust_dce649c5130c66d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dce649c5130c66d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dce649c5130c66d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dce649c5130c66d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dce649c5130c66d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dce649c5130c66d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dce649c5130c66d1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dce649c5130c66d1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dce649c5130c66d1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dce649c5130c66d1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dce649c5130c66d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dce649c5130c66d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dce649c5130c66d1)]
    fn rust_dce649c5130c66d1(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dce649c5130c66d1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dce649c5130c66d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DCE649C5130C66D1,
        GROUP_NAME,
        "count_rust_0_9_dce649c5130c66d1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dce649c5130c66d1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dce649c5130c66d1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dce649c5130c66d1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dce649c5130c66d1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dce649c5130c66d1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dce649c5130c66d1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dce649c5130c66d1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dce649c5130c66d1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dce649c5130c66d1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dce649c5130c66d1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dce649c5130c66d1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dce649c5130c66d1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dce649c5130c66d1)]
    fn reference_dce649c5130c66d1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dce649c5130c66d1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f33ec6f63423c719(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_F33EC6F63423C719, GROUP_NAME, "count_pcre_0_9_f33ec6f63423c719")]
    #[bench::empty(args = (0usize), setup = setup_native_f33ec6f63423c719)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f33ec6f63423c719)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f33ec6f63423c719)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f33ec6f63423c719)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f33ec6f63423c719)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f33ec6f63423c719)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f33ec6f63423c719)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f33ec6f63423c719)]
    #[bench::space_run(args = (8usize), setup = setup_native_f33ec6f63423c719)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f33ec6f63423c719)]
    #[bench::alternating(args = (10usize), setup = setup_native_f33ec6f63423c719)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f33ec6f63423c719)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f33ec6f63423c719)]
    fn native_f33ec6f63423c719(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f33ec6f63423c719"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f33ec6f63423c719(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F33EC6F63423C719, GROUP_NAME, "count_rust_0_9_f33ec6f63423c719")]
    #[bench::empty(args = (0usize), setup = setup_rust_f33ec6f63423c719)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f33ec6f63423c719)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f33ec6f63423c719)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f33ec6f63423c719)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f33ec6f63423c719)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f33ec6f63423c719)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f33ec6f63423c719)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f33ec6f63423c719)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f33ec6f63423c719)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f33ec6f63423c719)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f33ec6f63423c719)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f33ec6f63423c719)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f33ec6f63423c719)]
    fn rust_f33ec6f63423c719(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f33ec6f63423c719"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f33ec6f63423c719(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F33EC6F63423C719,
        GROUP_NAME,
        "count_rust_0_9_f33ec6f63423c719"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f33ec6f63423c719)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f33ec6f63423c719)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f33ec6f63423c719)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f33ec6f63423c719)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f33ec6f63423c719)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f33ec6f63423c719)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f33ec6f63423c719)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f33ec6f63423c719)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f33ec6f63423c719)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f33ec6f63423c719)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f33ec6f63423c719)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f33ec6f63423c719)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f33ec6f63423c719)]
    fn reference_f33ec6f63423c719(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f33ec6f63423c719"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b1190c295d02dc0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_B1190C295D02DC0C, GROUP_NAME, "count_pcre_w_b1190c295d02dc0c")]
    #[bench::empty(args = (0usize), setup = setup_native_b1190c295d02dc0c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b1190c295d02dc0c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b1190c295d02dc0c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b1190c295d02dc0c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b1190c295d02dc0c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b1190c295d02dc0c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b1190c295d02dc0c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b1190c295d02dc0c)]
    #[bench::space_run(args = (8usize), setup = setup_native_b1190c295d02dc0c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b1190c295d02dc0c)]
    #[bench::alternating(args = (10usize), setup = setup_native_b1190c295d02dc0c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b1190c295d02dc0c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b1190c295d02dc0c)]
    fn native_b1190c295d02dc0c(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b1190c295d02dc0c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b1190c295d02dc0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B1190C295D02DC0C, GROUP_NAME, "count_rust_w_b1190c295d02dc0c")]
    #[bench::empty(args = (0usize), setup = setup_rust_b1190c295d02dc0c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b1190c295d02dc0c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b1190c295d02dc0c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b1190c295d02dc0c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b1190c295d02dc0c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b1190c295d02dc0c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b1190c295d02dc0c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b1190c295d02dc0c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b1190c295d02dc0c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b1190c295d02dc0c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b1190c295d02dc0c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b1190c295d02dc0c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b1190c295d02dc0c)]
    fn rust_b1190c295d02dc0c(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b1190c295d02dc0c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b1190c295d02dc0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B1190C295D02DC0C,
        GROUP_NAME,
        "count_rust_w_b1190c295d02dc0c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b1190c295d02dc0c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b1190c295d02dc0c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b1190c295d02dc0c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b1190c295d02dc0c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b1190c295d02dc0c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b1190c295d02dc0c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b1190c295d02dc0c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b1190c295d02dc0c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b1190c295d02dc0c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b1190c295d02dc0c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b1190c295d02dc0c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b1190c295d02dc0c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b1190c295d02dc0c)]
    fn reference_b1190c295d02dc0c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b1190c295d02dc0c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1d3838715b7570ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_1D3838715B7570EA, GROUP_NAME, "count_pcre_d_1d3838715b7570ea")]
    #[bench::empty(args = (0usize), setup = setup_native_1d3838715b7570ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1d3838715b7570ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1d3838715b7570ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1d3838715b7570ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1d3838715b7570ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1d3838715b7570ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1d3838715b7570ea)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1d3838715b7570ea)]
    #[bench::space_run(args = (8usize), setup = setup_native_1d3838715b7570ea)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1d3838715b7570ea)]
    #[bench::alternating(args = (10usize), setup = setup_native_1d3838715b7570ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1d3838715b7570ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1d3838715b7570ea)]
    fn native_1d3838715b7570ea(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1d3838715b7570ea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1d3838715b7570ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1D3838715B7570EA, GROUP_NAME, "count_rust_d_1d3838715b7570ea")]
    #[bench::empty(args = (0usize), setup = setup_rust_1d3838715b7570ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1d3838715b7570ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1d3838715b7570ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1d3838715b7570ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1d3838715b7570ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1d3838715b7570ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1d3838715b7570ea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1d3838715b7570ea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1d3838715b7570ea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1d3838715b7570ea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1d3838715b7570ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1d3838715b7570ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1d3838715b7570ea)]
    fn rust_1d3838715b7570ea(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1d3838715b7570ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1d3838715b7570ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1D3838715B7570EA,
        GROUP_NAME,
        "count_rust_d_1d3838715b7570ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1d3838715b7570ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1d3838715b7570ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1d3838715b7570ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1d3838715b7570ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1d3838715b7570ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1d3838715b7570ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1d3838715b7570ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1d3838715b7570ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1d3838715b7570ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1d3838715b7570ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1d3838715b7570ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1d3838715b7570ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1d3838715b7570ea)]
    fn reference_1d3838715b7570ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1d3838715b7570ea"
        );
        std::hint::black_box(result)
    }
    fn setup_native_63cb7df0e99bd491(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_63CB7DF0E99BD491,
        GROUP_NAME,
        "count_pcre_pattern_63cb7df0e99bd491"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_63cb7df0e99bd491)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_63cb7df0e99bd491)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_63cb7df0e99bd491)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_63cb7df0e99bd491)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_63cb7df0e99bd491)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_63cb7df0e99bd491)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_63cb7df0e99bd491)]
    #[bench::zero_run(args = (7usize), setup = setup_native_63cb7df0e99bd491)]
    #[bench::space_run(args = (8usize), setup = setup_native_63cb7df0e99bd491)]
    #[bench::newline_run(args = (9usize), setup = setup_native_63cb7df0e99bd491)]
    #[bench::alternating(args = (10usize), setup = setup_native_63cb7df0e99bd491)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_63cb7df0e99bd491)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_63cb7df0e99bd491)]
    fn native_63cb7df0e99bd491(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_63cb7df0e99bd491"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_63cb7df0e99bd491(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_63CB7DF0E99BD491,
        GROUP_NAME,
        "count_rust_pattern_63cb7df0e99bd491"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_63cb7df0e99bd491)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_63cb7df0e99bd491)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_63cb7df0e99bd491)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_63cb7df0e99bd491)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_63cb7df0e99bd491)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_63cb7df0e99bd491)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_63cb7df0e99bd491)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_63cb7df0e99bd491)]
    #[bench::space_run(args = (8usize), setup = setup_rust_63cb7df0e99bd491)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_63cb7df0e99bd491)]
    #[bench::alternating(args = (10usize), setup = setup_rust_63cb7df0e99bd491)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_63cb7df0e99bd491)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_63cb7df0e99bd491)]
    fn rust_63cb7df0e99bd491(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_63cb7df0e99bd491"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_63cb7df0e99bd491(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_63CB7DF0E99BD491,
        GROUP_NAME,
        "count_rust_pattern_63cb7df0e99bd491"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_63cb7df0e99bd491)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_63cb7df0e99bd491)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_63cb7df0e99bd491)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_63cb7df0e99bd491)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_63cb7df0e99bd491)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_63cb7df0e99bd491)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_63cb7df0e99bd491)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_63cb7df0e99bd491)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_63cb7df0e99bd491)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_63cb7df0e99bd491)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_63cb7df0e99bd491)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_63cb7df0e99bd491)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_63cb7df0e99bd491)]
    fn reference_63cb7df0e99bd491(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_63cb7df0e99bd491"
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
                criterion::BenchmarkId::new(NATIVE_CAA72EC91C52CBD7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_caa72ec91c52cbd7(regime);
                    bencher.iter(|| native_caa72ec91c52cbd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CAA72EC91C52CBD7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_caa72ec91c52cbd7(regime);
                    bencher.iter(|| rust_caa72ec91c52cbd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CAA72EC91C52CBD7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_caa72ec91c52cbd7(regime);
                    bencher.iter(|| reference_caa72ec91c52cbd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0C0847D34E7B513E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0c0847d34e7b513e(regime);
                    bencher.iter(|| native_0c0847d34e7b513e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0C0847D34E7B513E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0c0847d34e7b513e(regime);
                    bencher.iter(|| rust_0c0847d34e7b513e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0C0847D34E7B513E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0c0847d34e7b513e(regime);
                    bencher.iter(|| reference_0c0847d34e7b513e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_421417CCB34F9CDB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_421417ccb34f9cdb(regime);
                    bencher.iter(|| native_421417ccb34f9cdb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_421417CCB34F9CDB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_421417ccb34f9cdb(regime);
                    bencher.iter(|| rust_421417ccb34f9cdb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_421417CCB34F9CDB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_421417ccb34f9cdb(regime);
                    bencher.iter(|| reference_421417ccb34f9cdb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6C97A9F30F6B862D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6c97a9f30f6b862d(regime);
                    bencher.iter(|| native_6c97a9f30f6b862d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6C97A9F30F6B862D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6c97a9f30f6b862d(regime);
                    bencher.iter(|| rust_6c97a9f30f6b862d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C97A9F30F6B862D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c97a9f30f6b862d(regime);
                    bencher.iter(|| reference_6c97a9f30f6b862d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7E8DF0440229A5AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7e8df0440229a5ae(regime);
                    bencher.iter(|| native_7e8df0440229a5ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7E8DF0440229A5AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7e8df0440229a5ae(regime);
                    bencher.iter(|| rust_7e8df0440229a5ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7E8DF0440229A5AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7e8df0440229a5ae(regime);
                    bencher.iter(|| reference_7e8df0440229a5ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F73B673CA115A536.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f73b673ca115a536(regime);
                    bencher.iter(|| native_f73b673ca115a536(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F73B673CA115A536.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f73b673ca115a536(regime);
                    bencher.iter(|| rust_f73b673ca115a536(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F73B673CA115A536.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f73b673ca115a536(regime);
                    bencher.iter(|| reference_f73b673ca115a536(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FE360EDE9F64F8E0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fe360ede9f64f8e0(regime);
                    bencher.iter(|| native_fe360ede9f64f8e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FE360EDE9F64F8E0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fe360ede9f64f8e0(regime);
                    bencher.iter(|| rust_fe360ede9f64f8e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FE360EDE9F64F8E0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fe360ede9f64f8e0(regime);
                    bencher.iter(|| reference_fe360ede9f64f8e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1C95024ED8A9FF57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1c95024ed8a9ff57(regime);
                    bencher.iter(|| native_1c95024ed8a9ff57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1C95024ED8A9FF57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1c95024ed8a9ff57(regime);
                    bencher.iter(|| rust_1c95024ed8a9ff57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1C95024ED8A9FF57.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1c95024ed8a9ff57(regime);
                    bencher.iter(|| reference_1c95024ed8a9ff57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9CFB31122B8F5FDE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9cfb31122b8f5fde(regime);
                    bencher.iter(|| native_9cfb31122b8f5fde(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9CFB31122B8F5FDE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9cfb31122b8f5fde(regime);
                    bencher.iter(|| rust_9cfb31122b8f5fde(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9CFB31122B8F5FDE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9cfb31122b8f5fde(regime);
                    bencher.iter(|| reference_9cfb31122b8f5fde(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_35F5F6D52CB93C86.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_35f5f6d52cb93c86(regime);
                    bencher.iter(|| native_35f5f6d52cb93c86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_35F5F6D52CB93C86.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_35f5f6d52cb93c86(regime);
                    bencher.iter(|| rust_35f5f6d52cb93c86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_35F5F6D52CB93C86.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_35f5f6d52cb93c86(regime);
                    bencher.iter(|| reference_35f5f6d52cb93c86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_57DDEE8F65478530.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_57ddee8f65478530(regime);
                    bencher.iter(|| native_57ddee8f65478530(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_57DDEE8F65478530.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_57ddee8f65478530(regime);
                    bencher.iter(|| rust_57ddee8f65478530(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_57DDEE8F65478530.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_57ddee8f65478530(regime);
                    bencher.iter(|| reference_57ddee8f65478530(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6562A4A62992F669.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6562a4a62992f669(regime);
                    bencher.iter(|| native_6562a4a62992f669(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6562A4A62992F669.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6562a4a62992f669(regime);
                    bencher.iter(|| rust_6562a4a62992f669(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6562A4A62992F669.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6562a4a62992f669(regime);
                    bencher.iter(|| reference_6562a4a62992f669(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8BEFA68094586BD7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8befa68094586bd7(regime);
                    bencher.iter(|| rust_8befa68094586bd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8BEFA68094586BD7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8befa68094586bd7(regime);
                    bencher.iter(|| reference_8befa68094586bd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C6F84BF3136D2887.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c6f84bf3136d2887(regime);
                    bencher.iter(|| native_c6f84bf3136d2887(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C6F84BF3136D2887.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c6f84bf3136d2887(regime);
                    bencher.iter(|| rust_c6f84bf3136d2887(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C6F84BF3136D2887.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c6f84bf3136d2887(regime);
                    bencher.iter(|| reference_c6f84bf3136d2887(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0B09090D87B202DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0b09090d87b202dd(regime);
                    bencher.iter(|| native_0b09090d87b202dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0B09090D87B202DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0b09090d87b202dd(regime);
                    bencher.iter(|| rust_0b09090d87b202dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0B09090D87B202DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0b09090d87b202dd(regime);
                    bencher.iter(|| reference_0b09090d87b202dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_488FCA7FDE2C62F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_488fca7fde2c62f0(regime);
                    bencher.iter(|| native_488fca7fde2c62f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_488FCA7FDE2C62F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_488fca7fde2c62f0(regime);
                    bencher.iter(|| rust_488fca7fde2c62f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_488FCA7FDE2C62F0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_488fca7fde2c62f0(regime);
                    bencher.iter(|| reference_488fca7fde2c62f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_06DDE27F6EBCFD6A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_06dde27f6ebcfd6a(regime);
                    bencher.iter(|| native_06dde27f6ebcfd6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_06DDE27F6EBCFD6A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_06dde27f6ebcfd6a(regime);
                    bencher.iter(|| rust_06dde27f6ebcfd6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_06DDE27F6EBCFD6A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_06dde27f6ebcfd6a(regime);
                    bencher.iter(|| reference_06dde27f6ebcfd6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E085ECBA6BAC2DB6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e085ecba6bac2db6(regime);
                    bencher.iter(|| native_e085ecba6bac2db6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E085ECBA6BAC2DB6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e085ecba6bac2db6(regime);
                    bencher.iter(|| rust_e085ecba6bac2db6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E085ECBA6BAC2DB6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e085ecba6bac2db6(regime);
                    bencher.iter(|| reference_e085ecba6bac2db6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5F2C822D34C262BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5f2c822d34c262bd(regime);
                    bencher.iter(|| native_5f2c822d34c262bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5F2C822D34C262BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5f2c822d34c262bd(regime);
                    bencher.iter(|| rust_5f2c822d34c262bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5F2C822D34C262BD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5f2c822d34c262bd(regime);
                    bencher.iter(|| reference_5f2c822d34c262bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DBADD742D5A4FE6B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dbadd742d5a4fe6b(regime);
                    bencher.iter(|| native_dbadd742d5a4fe6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DBADD742D5A4FE6B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dbadd742d5a4fe6b(regime);
                    bencher.iter(|| rust_dbadd742d5a4fe6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DBADD742D5A4FE6B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dbadd742d5a4fe6b(regime);
                    bencher.iter(|| reference_dbadd742d5a4fe6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D9966F7FA02DC865.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d9966f7fa02dc865(regime);
                    bencher.iter(|| native_d9966f7fa02dc865(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D9966F7FA02DC865.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d9966f7fa02dc865(regime);
                    bencher.iter(|| rust_d9966f7fa02dc865(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D9966F7FA02DC865.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d9966f7fa02dc865(regime);
                    bencher.iter(|| reference_d9966f7fa02dc865(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0FC90A61693FAD52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0fc90a61693fad52(regime);
                    bencher.iter(|| native_0fc90a61693fad52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0FC90A61693FAD52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0fc90a61693fad52(regime);
                    bencher.iter(|| rust_0fc90a61693fad52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0FC90A61693FAD52.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0fc90a61693fad52(regime);
                    bencher.iter(|| reference_0fc90a61693fad52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E532F8EA9180F245.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e532f8ea9180f245(regime);
                    bencher.iter(|| native_e532f8ea9180f245(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E532F8EA9180F245.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e532f8ea9180f245(regime);
                    bencher.iter(|| rust_e532f8ea9180f245(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E532F8EA9180F245.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e532f8ea9180f245(regime);
                    bencher.iter(|| reference_e532f8ea9180f245(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B344587C6D1BF1C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b344587c6d1bf1c7(regime);
                    bencher.iter(|| native_b344587c6d1bf1c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B344587C6D1BF1C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b344587c6d1bf1c7(regime);
                    bencher.iter(|| rust_b344587c6d1bf1c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B344587C6D1BF1C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b344587c6d1bf1c7(regime);
                    bencher.iter(|| reference_b344587c6d1bf1c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_55183DA5E0371F33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_55183da5e0371f33(regime);
                    bencher.iter(|| native_55183da5e0371f33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_55183DA5E0371F33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_55183da5e0371f33(regime);
                    bencher.iter(|| rust_55183da5e0371f33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_55183DA5E0371F33.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_55183da5e0371f33(regime);
                    bencher.iter(|| reference_55183da5e0371f33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7015A348054A2627.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7015a348054a2627(regime);
                    bencher.iter(|| native_7015a348054a2627(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7015A348054A2627.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7015a348054a2627(regime);
                    bencher.iter(|| rust_7015a348054a2627(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7015A348054A2627.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7015a348054a2627(regime);
                    bencher.iter(|| reference_7015a348054a2627(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_58A88D2C713FE299.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_58a88d2c713fe299(regime);
                    bencher.iter(|| native_58a88d2c713fe299(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_58A88D2C713FE299.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_58a88d2c713fe299(regime);
                    bencher.iter(|| rust_58a88d2c713fe299(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_58A88D2C713FE299.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_58a88d2c713fe299(regime);
                    bencher.iter(|| reference_58a88d2c713fe299(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DCE649C5130C66D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dce649c5130c66d1(regime);
                    bencher.iter(|| native_dce649c5130c66d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DCE649C5130C66D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dce649c5130c66d1(regime);
                    bencher.iter(|| rust_dce649c5130c66d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DCE649C5130C66D1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dce649c5130c66d1(regime);
                    bencher.iter(|| reference_dce649c5130c66d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F33EC6F63423C719.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f33ec6f63423c719(regime);
                    bencher.iter(|| native_f33ec6f63423c719(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F33EC6F63423C719.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f33ec6f63423c719(regime);
                    bencher.iter(|| rust_f33ec6f63423c719(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F33EC6F63423C719.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f33ec6f63423c719(regime);
                    bencher.iter(|| reference_f33ec6f63423c719(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B1190C295D02DC0C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b1190c295d02dc0c(regime);
                    bencher.iter(|| native_b1190c295d02dc0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B1190C295D02DC0C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b1190c295d02dc0c(regime);
                    bencher.iter(|| rust_b1190c295d02dc0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B1190C295D02DC0C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b1190c295d02dc0c(regime);
                    bencher.iter(|| reference_b1190c295d02dc0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1D3838715B7570EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1d3838715b7570ea(regime);
                    bencher.iter(|| native_1d3838715b7570ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1D3838715B7570EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1d3838715b7570ea(regime);
                    bencher.iter(|| rust_1d3838715b7570ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1D3838715B7570EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1d3838715b7570ea(regime);
                    bencher.iter(|| reference_1d3838715b7570ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_63CB7DF0E99BD491.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_63cb7df0e99bd491(regime);
                    bencher.iter(|| native_63cb7df0e99bd491(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_63CB7DF0E99BD491.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_63cb7df0e99bd491(regime);
                    bencher.iter(|| rust_63cb7df0e99bd491(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_63CB7DF0E99BD491.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_63cb7df0e99bd491(regime);
                    bencher.iter(|| reference_63cb7df0e99bd491(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_CAA72EC91C52CBD7 , RUST_CAA72EC91C52CBD7 , REFERENCE_CAA72EC91C52CBD7 , NATIVE_0C0847D34E7B513E , RUST_0C0847D34E7B513E , REFERENCE_0C0847D34E7B513E , NATIVE_421417CCB34F9CDB , RUST_421417CCB34F9CDB , REFERENCE_421417CCB34F9CDB , NATIVE_6C97A9F30F6B862D , RUST_6C97A9F30F6B862D , REFERENCE_6C97A9F30F6B862D , NATIVE_7E8DF0440229A5AE , RUST_7E8DF0440229A5AE , REFERENCE_7E8DF0440229A5AE , NATIVE_F73B673CA115A536 , RUST_F73B673CA115A536 , REFERENCE_F73B673CA115A536 , NATIVE_FE360EDE9F64F8E0 , RUST_FE360EDE9F64F8E0 , REFERENCE_FE360EDE9F64F8E0 , NATIVE_1C95024ED8A9FF57 , RUST_1C95024ED8A9FF57 , REFERENCE_1C95024ED8A9FF57 , NATIVE_9CFB31122B8F5FDE , RUST_9CFB31122B8F5FDE , REFERENCE_9CFB31122B8F5FDE , NATIVE_35F5F6D52CB93C86 , RUST_35F5F6D52CB93C86 , REFERENCE_35F5F6D52CB93C86 , NATIVE_57DDEE8F65478530 , RUST_57DDEE8F65478530 , REFERENCE_57DDEE8F65478530 , NATIVE_6562A4A62992F669 , RUST_6562A4A62992F669 , REFERENCE_6562A4A62992F669 , RUST_8BEFA68094586BD7 , REFERENCE_8BEFA68094586BD7 , NATIVE_C6F84BF3136D2887 , RUST_C6F84BF3136D2887 , REFERENCE_C6F84BF3136D2887 , NATIVE_0B09090D87B202DD , RUST_0B09090D87B202DD , REFERENCE_0B09090D87B202DD , NATIVE_488FCA7FDE2C62F0 , RUST_488FCA7FDE2C62F0 , REFERENCE_488FCA7FDE2C62F0 , NATIVE_06DDE27F6EBCFD6A , RUST_06DDE27F6EBCFD6A , REFERENCE_06DDE27F6EBCFD6A , NATIVE_E085ECBA6BAC2DB6 , RUST_E085ECBA6BAC2DB6 , REFERENCE_E085ECBA6BAC2DB6 , NATIVE_5F2C822D34C262BD , RUST_5F2C822D34C262BD , REFERENCE_5F2C822D34C262BD , NATIVE_DBADD742D5A4FE6B , RUST_DBADD742D5A4FE6B , REFERENCE_DBADD742D5A4FE6B , NATIVE_D9966F7FA02DC865 , RUST_D9966F7FA02DC865 , REFERENCE_D9966F7FA02DC865 , NATIVE_0FC90A61693FAD52 , RUST_0FC90A61693FAD52 , REFERENCE_0FC90A61693FAD52 , NATIVE_E532F8EA9180F245 , RUST_E532F8EA9180F245 , REFERENCE_E532F8EA9180F245 , NATIVE_B344587C6D1BF1C7 , RUST_B344587C6D1BF1C7 , REFERENCE_B344587C6D1BF1C7 , NATIVE_55183DA5E0371F33 , RUST_55183DA5E0371F33 , REFERENCE_55183DA5E0371F33 , NATIVE_7015A348054A2627 , RUST_7015A348054A2627 , REFERENCE_7015A348054A2627 , NATIVE_58A88D2C713FE299 , RUST_58A88D2C713FE299 , REFERENCE_58A88D2C713FE299 , NATIVE_DCE649C5130C66D1 , RUST_DCE649C5130C66D1 , REFERENCE_DCE649C5130C66D1 , NATIVE_F33EC6F63423C719 , RUST_F33EC6F63423C719 , REFERENCE_F33EC6F63423C719 , NATIVE_B1190C295D02DC0C , RUST_B1190C295D02DC0C , REFERENCE_B1190C295D02DC0C , NATIVE_1D3838715B7570EA , RUST_1D3838715B7570EA , REFERENCE_1D3838715B7570EA , NATIVE_63CB7DF0E99BD491 , RUST_63CB7DF0E99BD491 , REFERENCE_63CB7DF0E99BD491] , } , } ,);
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
