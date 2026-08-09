//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_ascii_anchored_001";
regexity::regex!(Native0, "^(https?://|skins/)", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^(https?://|skins/)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^([a-z2-7]{16}|[a-z2-7]{56})\\.onion$",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^([a-z2-7]{16}|[a-z2-7]{56})\\.onion$",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^(/|[a-z]:[\\\\/])", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^(/|[a-z]:[\\\\/])", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^(\\.htaccess|index\\.(html|htm|php)|web\\.config)$",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "^(\\.htaccess|index\\.(html|htm|php)|web\\.config)$",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^(vfs|phpvfs[a-z0-9]+):", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^(vfs|phpvfs[a-z0-9]+):", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\A(/dev/null|NUL:?)\\z", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\A(/dev/null|NUL:?)\\z", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^(ftp|https?|file):", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^(ftp|https?|file):", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^(\\+|)[0-9]{7,14}$", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^(\\+|)[0-9]{7,14}$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^(last|previous){1}([0-9]*)$", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^(last|previous){1}([0-9]*)$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^(last|previous)([0-9]*)$", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^(last|previous)([0-9]*)$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^(False|Null)", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^(False|Null)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^(inline|attach)", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^(inline|attach)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^(POSIX|Time::HiRes)", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^(POSIX|Time::HiRes)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^(BODY|BINARY)", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^(BODY|BINARY)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^(Location: |URI: )", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^(Location: |URI: )", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^(Location:|URI:)", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^(Location:|URI:)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "\\A(foo|bar)\\z", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\A(foo|bar)\\z", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^(text|message)$", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^(text|message)$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^(BEGIN|END)$", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^(BEGIN|END)$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^(ellipsis|invisible)$", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^(ellipsis|invisible)$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^(stop|vacation)$", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^(stop|vacation)$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^(mention|hashtag)$", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^(mention|hashtag)$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^(\\\\\\\\|//)[a-z0-9]", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^(\\\\\\\\|//)[a-z0-9]", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^(False|Null)[A-Z]", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^(False|Null)[A-Z]", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^(convert|identify)(\\.exe)?$", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^(convert|identify)(\\.exe)?$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^(http|ftp)s?://", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^(http|ftp)s?://", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^(config|env):([a-z0-9_]+)$", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^(config|env):([a-z0-9_]+)$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^(value|count)-([gteqnl]{2})", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^(value|count)-([gteqnl]{2})", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "^(bc|tb)1([023456789acdefghjklmnpqrstuvwxyz]{11,71})$",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "^(bc|tb)1([023456789acdefghjklmnpqrstuvwxyz]{11,71})$",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "\\A(http|https)://(jsfiddle\\.net)/[a-zA-Z0-9\\-/]*\\z",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "\\A(http|https)://(jsfiddle\\.net)/[a-zA-Z0-9\\-/]*\\z",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^(audio|video)/", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^(audio|video)/", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^(text|application)\\/\\*", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^(text|application)\\/\\*", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 10177usize,
        id: "b7eaa7b5eee64a29",
        pattern: "^(https?://|skins/)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_plugin_api.php",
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
        index: 9831usize,
        id: "8dd9eec1d88a616b",
        pattern: "^([a-z2-7]{16}|[a-z2-7]{56})\\.onion$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Tools/AttributeValidationTool.php",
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
        index: 8973usize,
        id: "00b6db5ec26782f0",
        pattern: "^(/|[a-z]:[\\\\/])",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/defines.php",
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
        index: 9901usize,
        id: "c63226b4274cb6df",
        pattern: "^(\\.htaccess|index\\.(html|htm|php)|web\\.config)$",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/helpers/file_helper.php",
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
        index: 10281usize,
        id: "c6530ec35051a22b",
        pattern: "^(vfs|phpvfs[a-z0-9]+):",
        engine: "PHP PCRE2",
        url: "https://github.com/sebastianbergmann/phpunit/blob/20921d932420dd756331a2cae657b7b528933c4d/src/Util/GlobalState.php",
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
        index: 6985usize,
        id: "0020dbb35407f9bf",
        pattern: "\\A(/dev/null|NUL:?)\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/rubocop/rubocop/blob/503d95b7ae5b714a01c58e542194ec6f3be03213/lib/rubocop/cop/style/file_null.rb",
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
        index: 10147usize,
        id: "4085fd210b485960",
        pattern: "^(ftp|https?|file):",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/Menlo-Legacy/lib/Menlo/CLI/Compat.pm",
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
        index: 9892usize,
        id: "90c84b882ff23fc7",
        pattern: "^(\\+|)[0-9]{7,14}$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Notifier/Bridge/Smsbox/SmsboxTransport.php",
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
        index: 10219usize,
        id: "44411fb63df8fa65",
        pattern: "^(last|previous){1}([0-9]*)$",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Period.php",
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
        index: 10218usize,
        id: "b1d614342237970e",
        pattern: "^(last|previous)([0-9]*)$",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Period/Range.php",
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
        index: 9553usize,
        id: "0bf1a45161b66c4e",
        pattern: "^(False|Null)",
        engine: "PHP PCRE2",
        url: "https://github.com/vimeo/psalm/blob/7385c402699026d000ccce5f96415257c0ccc0d0/src/Psalm/Config.php",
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
        index: 10205usize,
        id: "132687d48f05661e",
        pattern: "^(inline|attach)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_message.php",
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
        index: 9582usize,
        id: "6d0d63150420c1ed",
        pattern: "^(POSIX|Time::HiRes)",
        engine: "Perl Regexp",
        url: "https://github.com/sullo/nikto/blob/312645d873478a77986627ab1fc8cffe595e85d4/program/nikto.pl",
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
        index: 9534usize,
        id: "73dd706d852e79b7",
        pattern: "^(BODY|BINARY)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_imap_generic.php",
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
        index: 9567usize,
        id: "8783b474a4d91819",
        pattern: "^(Location: |URI: )",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-snoopy.php",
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
        index: 9569usize,
        id: "b04dc70888d98401",
        pattern: "^(Location:|URI:)",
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
        index: 7048usize,
        id: "5994b7623f04f05c",
        pattern: "\\A(foo|bar)\\z",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/RegularExpressions/ProhibitFixedStringMatches.pm",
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
        index: 10269usize,
        id: "8de6ad009fc2439a",
        pattern: "^(text|message)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_imap.php",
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
        index: 9533usize,
        id: "b8724fd0df4bd100",
        pattern: "^(BEGIN|END)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_vcard.php",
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
        index: 10132usize,
        id: "c8154427ad4c43f2",
        pattern: "^(ellipsis|invisible)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/mastodon/mastodon/blob/d79f2c5a709e6cff12ed65452fa1526dacb1dacd/lib/sanitize_ext/sanitize_config.rb",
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
        index: 10259usize,
        id: "d212ad6645f765af",
        pattern: "^(stop|vacation)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/plugins/managesieve/lib/Roundcube/rcube_sieve.php",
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
        index: 10227usize,
        id: "f73b1568ffb5849a",
        pattern: "^(mention|hashtag)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/mastodon/mastodon/blob/d79f2c5a709e6cff12ed65452fa1526dacb1dacd/lib/sanitize_ext/sanitize_config.rb",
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
        index: 9943usize,
        id: "277d51a417dc4e68",
        pattern: "^(\\\\\\\\|//)[a-z0-9]",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/ID3/getid3.lib.php",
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
        index: 9554usize,
        id: "8b0ff67e7a4c8930",
        pattern: "^(False|Null)[A-Z]",
        engine: "PHP PCRE2",
        url: "https://github.com/vimeo/psalm/blob/7385c402699026d000ccce5f96415257c0ccc0d0/src/Psalm/Config.php",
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
        index: 10125usize,
        id: "124d77c064a4fba5",
        pattern: "^(convert|identify)(\\.exe)?$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_image.php",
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
        index: 10186usize,
        id: "fffbea8212f9e6b2",
        pattern: "^(http|ftp)s?://",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/actions/contacts/show.php",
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
        index: 10123usize,
        id: "d6b726f90961201a",
        pattern: "^(config|env):([a-z0-9_]+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/include/rcmail_output_html.php",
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
        index: 10279usize,
        id: "e2e8e9cd470322c9",
        pattern: "^(value|count)-([gteqnl]{2})",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/plugins/managesieve/lib/Roundcube/rcube_sieve_script.php",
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
        index: 10118usize,
        id: "1a25183e0804131c",
        pattern: "^(bc|tb)1([023456789acdefghjklmnpqrstuvwxyz]{11,71})$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Tools/FinancialTool.php",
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
        index: 7052usize,
        id: "c14382bde08b356e",
        pattern: "\\A(http|https)://(jsfiddle\\.net)/[a-zA-Z0-9\\-/]*\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/js_fiddle_tag.rb",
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
        index: 10111usize,
        id: "0376b1701d12be6c",
        pattern: "^(audio|video)/",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-admin/includes/post.php",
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
        index: 10267usize,
        id: "198c46a43f13f8de",
        pattern: "^(text|application)\\/\\*",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/actionpack/lib/action_dispatch/http/mime_type.rb",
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
    fn setup_rust_b7eaa7b5eee64a29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B7EAA7B5EEE64A29,
        GROUP_NAME,
        "count_rust_https_skins_b7eaa7b5eee64a29"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b7eaa7b5eee64a29)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b7eaa7b5eee64a29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b7eaa7b5eee64a29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b7eaa7b5eee64a29)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b7eaa7b5eee64a29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b7eaa7b5eee64a29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b7eaa7b5eee64a29)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b7eaa7b5eee64a29)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b7eaa7b5eee64a29)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b7eaa7b5eee64a29)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b7eaa7b5eee64a29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b7eaa7b5eee64a29)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b7eaa7b5eee64a29)]
    fn rust_b7eaa7b5eee64a29(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b7eaa7b5eee64a29"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b7eaa7b5eee64a29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B7EAA7B5EEE64A29,
        GROUP_NAME,
        "count_rust_https_skins_b7eaa7b5eee64a29"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b7eaa7b5eee64a29)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b7eaa7b5eee64a29)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b7eaa7b5eee64a29)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b7eaa7b5eee64a29)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b7eaa7b5eee64a29)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b7eaa7b5eee64a29)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b7eaa7b5eee64a29)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b7eaa7b5eee64a29)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b7eaa7b5eee64a29)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b7eaa7b5eee64a29)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b7eaa7b5eee64a29)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b7eaa7b5eee64a29)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b7eaa7b5eee64a29)]
    fn reference_b7eaa7b5eee64a29(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b7eaa7b5eee64a29"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8dd9eec1d88a616b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8DD9EEC1D88A616B,
        GROUP_NAME,
        "count_pcre_a_z2_7_16_8dd9eec1d88a616b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8dd9eec1d88a616b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8dd9eec1d88a616b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8dd9eec1d88a616b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8dd9eec1d88a616b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8dd9eec1d88a616b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8dd9eec1d88a616b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8dd9eec1d88a616b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8dd9eec1d88a616b)]
    #[bench::space_run(args = (8usize), setup = setup_native_8dd9eec1d88a616b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8dd9eec1d88a616b)]
    #[bench::alternating(args = (10usize), setup = setup_native_8dd9eec1d88a616b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8dd9eec1d88a616b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8dd9eec1d88a616b)]
    fn native_8dd9eec1d88a616b(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8dd9eec1d88a616b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8dd9eec1d88a616b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8DD9EEC1D88A616B,
        GROUP_NAME,
        "count_rust_a_z2_7_16_8dd9eec1d88a616b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8dd9eec1d88a616b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8dd9eec1d88a616b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8dd9eec1d88a616b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8dd9eec1d88a616b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8dd9eec1d88a616b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8dd9eec1d88a616b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8dd9eec1d88a616b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8dd9eec1d88a616b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8dd9eec1d88a616b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8dd9eec1d88a616b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8dd9eec1d88a616b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8dd9eec1d88a616b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8dd9eec1d88a616b)]
    fn rust_8dd9eec1d88a616b(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8dd9eec1d88a616b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8dd9eec1d88a616b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8DD9EEC1D88A616B,
        GROUP_NAME,
        "count_rust_a_z2_7_16_8dd9eec1d88a616b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8dd9eec1d88a616b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8dd9eec1d88a616b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8dd9eec1d88a616b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8dd9eec1d88a616b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8dd9eec1d88a616b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8dd9eec1d88a616b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8dd9eec1d88a616b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8dd9eec1d88a616b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8dd9eec1d88a616b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8dd9eec1d88a616b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8dd9eec1d88a616b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8dd9eec1d88a616b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8dd9eec1d88a616b)]
    fn reference_8dd9eec1d88a616b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8dd9eec1d88a616b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_00b6db5ec26782f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_00B6DB5EC26782F0, GROUP_NAME, "count_rust_a_z_00b6db5ec26782f0")]
    #[bench::empty(args = (0usize), setup = setup_rust_00b6db5ec26782f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_00b6db5ec26782f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_00b6db5ec26782f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_00b6db5ec26782f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_00b6db5ec26782f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_00b6db5ec26782f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_00b6db5ec26782f0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_00b6db5ec26782f0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_00b6db5ec26782f0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_00b6db5ec26782f0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_00b6db5ec26782f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_00b6db5ec26782f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_00b6db5ec26782f0)]
    fn rust_00b6db5ec26782f0(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_00b6db5ec26782f0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_00b6db5ec26782f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_00B6DB5EC26782F0,
        GROUP_NAME,
        "count_rust_a_z_00b6db5ec26782f0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_00b6db5ec26782f0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_00b6db5ec26782f0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_00b6db5ec26782f0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_00b6db5ec26782f0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_00b6db5ec26782f0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_00b6db5ec26782f0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_00b6db5ec26782f0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_00b6db5ec26782f0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_00b6db5ec26782f0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_00b6db5ec26782f0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_00b6db5ec26782f0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_00b6db5ec26782f0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_00b6db5ec26782f0)]
    fn reference_00b6db5ec26782f0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_00b6db5ec26782f0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c63226b4274cb6df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C63226B4274CB6DF,
        GROUP_NAME,
        "count_pcre_htaccess_index_html_htm_c63226b4274cb6df"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c63226b4274cb6df)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c63226b4274cb6df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c63226b4274cb6df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c63226b4274cb6df)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c63226b4274cb6df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c63226b4274cb6df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c63226b4274cb6df)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c63226b4274cb6df)]
    #[bench::space_run(args = (8usize), setup = setup_native_c63226b4274cb6df)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c63226b4274cb6df)]
    #[bench::alternating(args = (10usize), setup = setup_native_c63226b4274cb6df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c63226b4274cb6df)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c63226b4274cb6df)]
    fn native_c63226b4274cb6df(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c63226b4274cb6df"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c63226b4274cb6df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C63226B4274CB6DF,
        GROUP_NAME,
        "count_rust_htaccess_index_html_htm_c63226b4274cb6df"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c63226b4274cb6df)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c63226b4274cb6df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c63226b4274cb6df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c63226b4274cb6df)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c63226b4274cb6df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c63226b4274cb6df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c63226b4274cb6df)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c63226b4274cb6df)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c63226b4274cb6df)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c63226b4274cb6df)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c63226b4274cb6df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c63226b4274cb6df)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c63226b4274cb6df)]
    fn rust_c63226b4274cb6df(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c63226b4274cb6df"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c63226b4274cb6df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C63226B4274CB6DF,
        GROUP_NAME,
        "count_rust_htaccess_index_html_htm_c63226b4274cb6df"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c63226b4274cb6df)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c63226b4274cb6df)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c63226b4274cb6df)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c63226b4274cb6df)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c63226b4274cb6df)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c63226b4274cb6df)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c63226b4274cb6df)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c63226b4274cb6df)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c63226b4274cb6df)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c63226b4274cb6df)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c63226b4274cb6df)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c63226b4274cb6df)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c63226b4274cb6df)]
    fn reference_c63226b4274cb6df(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c63226b4274cb6df"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c6530ec35051a22b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C6530EC35051A22B,
        GROUP_NAME,
        "count_rust_vfs_phpvfs_a_z0_c6530ec35051a22b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c6530ec35051a22b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c6530ec35051a22b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c6530ec35051a22b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c6530ec35051a22b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c6530ec35051a22b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c6530ec35051a22b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c6530ec35051a22b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c6530ec35051a22b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c6530ec35051a22b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c6530ec35051a22b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c6530ec35051a22b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c6530ec35051a22b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c6530ec35051a22b)]
    fn rust_c6530ec35051a22b(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c6530ec35051a22b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c6530ec35051a22b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C6530EC35051A22B,
        GROUP_NAME,
        "count_rust_vfs_phpvfs_a_z0_c6530ec35051a22b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c6530ec35051a22b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c6530ec35051a22b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c6530ec35051a22b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c6530ec35051a22b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c6530ec35051a22b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c6530ec35051a22b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c6530ec35051a22b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c6530ec35051a22b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c6530ec35051a22b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c6530ec35051a22b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c6530ec35051a22b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c6530ec35051a22b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c6530ec35051a22b)]
    fn reference_c6530ec35051a22b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c6530ec35051a22b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0020dbb35407f9bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0020DBB35407F9BF,
        GROUP_NAME,
        "count_rust_a_dev_null_nul_0020dbb35407f9bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0020dbb35407f9bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0020dbb35407f9bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0020dbb35407f9bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0020dbb35407f9bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0020dbb35407f9bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0020dbb35407f9bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0020dbb35407f9bf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0020dbb35407f9bf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0020dbb35407f9bf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0020dbb35407f9bf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0020dbb35407f9bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0020dbb35407f9bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0020dbb35407f9bf)]
    fn rust_0020dbb35407f9bf(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0020dbb35407f9bf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0020dbb35407f9bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0020DBB35407F9BF,
        GROUP_NAME,
        "count_rust_a_dev_null_nul_0020dbb35407f9bf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0020dbb35407f9bf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0020dbb35407f9bf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0020dbb35407f9bf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0020dbb35407f9bf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0020dbb35407f9bf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0020dbb35407f9bf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0020dbb35407f9bf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0020dbb35407f9bf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0020dbb35407f9bf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0020dbb35407f9bf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0020dbb35407f9bf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0020dbb35407f9bf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0020dbb35407f9bf)]
    fn reference_0020dbb35407f9bf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0020dbb35407f9bf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4085fd210b485960(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4085FD210B485960,
        GROUP_NAME,
        "count_pcre_ftp_https_file_4085fd210b485960"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4085fd210b485960)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4085fd210b485960)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4085fd210b485960)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4085fd210b485960)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4085fd210b485960)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4085fd210b485960)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4085fd210b485960)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4085fd210b485960)]
    #[bench::space_run(args = (8usize), setup = setup_native_4085fd210b485960)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4085fd210b485960)]
    #[bench::alternating(args = (10usize), setup = setup_native_4085fd210b485960)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4085fd210b485960)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4085fd210b485960)]
    fn native_4085fd210b485960(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4085fd210b485960"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4085fd210b485960(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4085FD210B485960,
        GROUP_NAME,
        "count_rust_ftp_https_file_4085fd210b485960"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4085fd210b485960)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4085fd210b485960)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4085fd210b485960)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4085fd210b485960)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4085fd210b485960)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4085fd210b485960)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4085fd210b485960)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4085fd210b485960)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4085fd210b485960)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4085fd210b485960)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4085fd210b485960)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4085fd210b485960)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4085fd210b485960)]
    fn rust_4085fd210b485960(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4085fd210b485960"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4085fd210b485960(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4085FD210B485960,
        GROUP_NAME,
        "count_rust_ftp_https_file_4085fd210b485960"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4085fd210b485960)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4085fd210b485960)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4085fd210b485960)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4085fd210b485960)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4085fd210b485960)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4085fd210b485960)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4085fd210b485960)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4085fd210b485960)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4085fd210b485960)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4085fd210b485960)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4085fd210b485960)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4085fd210b485960)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4085fd210b485960)]
    fn reference_4085fd210b485960(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4085fd210b485960"
        );
        std::hint::black_box(result)
    }
    fn setup_native_90c84b882ff23fc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_90C84B882FF23FC7,
        GROUP_NAME,
        "count_pcre_0_9_7_14_90c84b882ff23fc7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_90c84b882ff23fc7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_90c84b882ff23fc7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_90c84b882ff23fc7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_90c84b882ff23fc7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_90c84b882ff23fc7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_90c84b882ff23fc7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_90c84b882ff23fc7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_90c84b882ff23fc7)]
    #[bench::space_run(args = (8usize), setup = setup_native_90c84b882ff23fc7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_90c84b882ff23fc7)]
    #[bench::alternating(args = (10usize), setup = setup_native_90c84b882ff23fc7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_90c84b882ff23fc7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_90c84b882ff23fc7)]
    fn native_90c84b882ff23fc7(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_90c84b882ff23fc7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_90c84b882ff23fc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_90C84B882FF23FC7,
        GROUP_NAME,
        "count_rust_0_9_7_14_90c84b882ff23fc7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_90c84b882ff23fc7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_90c84b882ff23fc7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_90c84b882ff23fc7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_90c84b882ff23fc7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_90c84b882ff23fc7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_90c84b882ff23fc7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_90c84b882ff23fc7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_90c84b882ff23fc7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_90c84b882ff23fc7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_90c84b882ff23fc7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_90c84b882ff23fc7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_90c84b882ff23fc7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_90c84b882ff23fc7)]
    fn rust_90c84b882ff23fc7(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_90c84b882ff23fc7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_90c84b882ff23fc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_90C84B882FF23FC7,
        GROUP_NAME,
        "count_rust_0_9_7_14_90c84b882ff23fc7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_90c84b882ff23fc7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_90c84b882ff23fc7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_90c84b882ff23fc7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_90c84b882ff23fc7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_90c84b882ff23fc7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_90c84b882ff23fc7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_90c84b882ff23fc7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_90c84b882ff23fc7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_90c84b882ff23fc7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_90c84b882ff23fc7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_90c84b882ff23fc7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_90c84b882ff23fc7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_90c84b882ff23fc7)]
    fn reference_90c84b882ff23fc7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_90c84b882ff23fc7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_44411fb63df8fa65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_44411FB63DF8FA65,
        GROUP_NAME,
        "count_pcre_last_previous_1_0_44411fb63df8fa65"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_44411fb63df8fa65)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_44411fb63df8fa65)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_44411fb63df8fa65)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_44411fb63df8fa65)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_44411fb63df8fa65)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_44411fb63df8fa65)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_44411fb63df8fa65)]
    #[bench::zero_run(args = (7usize), setup = setup_native_44411fb63df8fa65)]
    #[bench::space_run(args = (8usize), setup = setup_native_44411fb63df8fa65)]
    #[bench::newline_run(args = (9usize), setup = setup_native_44411fb63df8fa65)]
    #[bench::alternating(args = (10usize), setup = setup_native_44411fb63df8fa65)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_44411fb63df8fa65)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_44411fb63df8fa65)]
    fn native_44411fb63df8fa65(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_44411fb63df8fa65"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_44411fb63df8fa65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_44411FB63DF8FA65,
        GROUP_NAME,
        "count_rust_last_previous_1_0_44411fb63df8fa65"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_44411fb63df8fa65)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_44411fb63df8fa65)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_44411fb63df8fa65)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_44411fb63df8fa65)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_44411fb63df8fa65)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_44411fb63df8fa65)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_44411fb63df8fa65)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_44411fb63df8fa65)]
    #[bench::space_run(args = (8usize), setup = setup_rust_44411fb63df8fa65)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_44411fb63df8fa65)]
    #[bench::alternating(args = (10usize), setup = setup_rust_44411fb63df8fa65)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_44411fb63df8fa65)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_44411fb63df8fa65)]
    fn rust_44411fb63df8fa65(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_44411fb63df8fa65"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_44411fb63df8fa65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_44411FB63DF8FA65,
        GROUP_NAME,
        "count_rust_last_previous_1_0_44411fb63df8fa65"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_44411fb63df8fa65)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_44411fb63df8fa65)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_44411fb63df8fa65)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_44411fb63df8fa65)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_44411fb63df8fa65)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_44411fb63df8fa65)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_44411fb63df8fa65)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_44411fb63df8fa65)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_44411fb63df8fa65)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_44411fb63df8fa65)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_44411fb63df8fa65)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_44411fb63df8fa65)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_44411fb63df8fa65)]
    fn reference_44411fb63df8fa65(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_44411fb63df8fa65"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b1d614342237970e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B1D614342237970E,
        GROUP_NAME,
        "count_pcre_last_previous_0_9_b1d614342237970e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b1d614342237970e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b1d614342237970e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b1d614342237970e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b1d614342237970e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b1d614342237970e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b1d614342237970e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b1d614342237970e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b1d614342237970e)]
    #[bench::space_run(args = (8usize), setup = setup_native_b1d614342237970e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b1d614342237970e)]
    #[bench::alternating(args = (10usize), setup = setup_native_b1d614342237970e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b1d614342237970e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b1d614342237970e)]
    fn native_b1d614342237970e(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b1d614342237970e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b1d614342237970e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B1D614342237970E,
        GROUP_NAME,
        "count_rust_last_previous_0_9_b1d614342237970e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b1d614342237970e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b1d614342237970e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b1d614342237970e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b1d614342237970e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b1d614342237970e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b1d614342237970e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b1d614342237970e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b1d614342237970e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b1d614342237970e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b1d614342237970e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b1d614342237970e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b1d614342237970e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b1d614342237970e)]
    fn rust_b1d614342237970e(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b1d614342237970e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b1d614342237970e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B1D614342237970E,
        GROUP_NAME,
        "count_rust_last_previous_0_9_b1d614342237970e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b1d614342237970e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b1d614342237970e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b1d614342237970e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b1d614342237970e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b1d614342237970e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b1d614342237970e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b1d614342237970e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b1d614342237970e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b1d614342237970e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b1d614342237970e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b1d614342237970e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b1d614342237970e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b1d614342237970e)]
    fn reference_b1d614342237970e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b1d614342237970e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0bf1a45161b66c4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0BF1A45161B66C4E,
        GROUP_NAME,
        "count_rust_false_null_0bf1a45161b66c4e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0bf1a45161b66c4e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0bf1a45161b66c4e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0bf1a45161b66c4e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0bf1a45161b66c4e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0bf1a45161b66c4e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0bf1a45161b66c4e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0bf1a45161b66c4e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0bf1a45161b66c4e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0bf1a45161b66c4e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0bf1a45161b66c4e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0bf1a45161b66c4e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0bf1a45161b66c4e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0bf1a45161b66c4e)]
    fn rust_0bf1a45161b66c4e(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0bf1a45161b66c4e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0bf1a45161b66c4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0BF1A45161B66C4E,
        GROUP_NAME,
        "count_rust_false_null_0bf1a45161b66c4e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0bf1a45161b66c4e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0bf1a45161b66c4e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0bf1a45161b66c4e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0bf1a45161b66c4e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0bf1a45161b66c4e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0bf1a45161b66c4e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0bf1a45161b66c4e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0bf1a45161b66c4e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0bf1a45161b66c4e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0bf1a45161b66c4e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0bf1a45161b66c4e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0bf1a45161b66c4e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0bf1a45161b66c4e)]
    fn reference_0bf1a45161b66c4e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0bf1a45161b66c4e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_132687d48f05661e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_132687D48F05661E,
        GROUP_NAME,
        "count_rust_inline_attach_132687d48f05661e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_132687d48f05661e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_132687d48f05661e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_132687d48f05661e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_132687d48f05661e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_132687d48f05661e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_132687d48f05661e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_132687d48f05661e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_132687d48f05661e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_132687d48f05661e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_132687d48f05661e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_132687d48f05661e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_132687d48f05661e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_132687d48f05661e)]
    fn rust_132687d48f05661e(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_132687d48f05661e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_132687d48f05661e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_132687D48F05661E,
        GROUP_NAME,
        "count_rust_inline_attach_132687d48f05661e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_132687d48f05661e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_132687d48f05661e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_132687d48f05661e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_132687d48f05661e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_132687d48f05661e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_132687d48f05661e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_132687d48f05661e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_132687d48f05661e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_132687d48f05661e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_132687d48f05661e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_132687d48f05661e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_132687d48f05661e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_132687d48f05661e)]
    fn reference_132687d48f05661e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_132687d48f05661e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6d0d63150420c1ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6D0D63150420C1ED,
        GROUP_NAME,
        "count_rust_posix_time_hires_6d0d63150420c1ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6d0d63150420c1ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6d0d63150420c1ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6d0d63150420c1ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6d0d63150420c1ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6d0d63150420c1ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6d0d63150420c1ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6d0d63150420c1ed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6d0d63150420c1ed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6d0d63150420c1ed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6d0d63150420c1ed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6d0d63150420c1ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6d0d63150420c1ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6d0d63150420c1ed)]
    fn rust_6d0d63150420c1ed(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6d0d63150420c1ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6d0d63150420c1ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6D0D63150420C1ED,
        GROUP_NAME,
        "count_rust_posix_time_hires_6d0d63150420c1ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6d0d63150420c1ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6d0d63150420c1ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6d0d63150420c1ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6d0d63150420c1ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6d0d63150420c1ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6d0d63150420c1ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6d0d63150420c1ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6d0d63150420c1ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6d0d63150420c1ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6d0d63150420c1ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6d0d63150420c1ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6d0d63150420c1ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6d0d63150420c1ed)]
    fn reference_6d0d63150420c1ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6d0d63150420c1ed"
        );
        std::hint::black_box(result)
    }
    fn setup_native_73dd706d852e79b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_73DD706D852E79B7,
        GROUP_NAME,
        "count_pcre_body_binary_73dd706d852e79b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_73dd706d852e79b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_73dd706d852e79b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_73dd706d852e79b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_73dd706d852e79b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_73dd706d852e79b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_73dd706d852e79b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_73dd706d852e79b7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_73dd706d852e79b7)]
    #[bench::space_run(args = (8usize), setup = setup_native_73dd706d852e79b7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_73dd706d852e79b7)]
    #[bench::alternating(args = (10usize), setup = setup_native_73dd706d852e79b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_73dd706d852e79b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_73dd706d852e79b7)]
    fn native_73dd706d852e79b7(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_73dd706d852e79b7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_73dd706d852e79b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_73DD706D852E79B7,
        GROUP_NAME,
        "count_rust_body_binary_73dd706d852e79b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_73dd706d852e79b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_73dd706d852e79b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_73dd706d852e79b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_73dd706d852e79b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_73dd706d852e79b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_73dd706d852e79b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_73dd706d852e79b7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_73dd706d852e79b7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_73dd706d852e79b7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_73dd706d852e79b7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_73dd706d852e79b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_73dd706d852e79b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_73dd706d852e79b7)]
    fn rust_73dd706d852e79b7(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_73dd706d852e79b7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_73dd706d852e79b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_73DD706D852E79B7,
        GROUP_NAME,
        "count_rust_body_binary_73dd706d852e79b7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_73dd706d852e79b7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_73dd706d852e79b7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_73dd706d852e79b7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_73dd706d852e79b7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_73dd706d852e79b7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_73dd706d852e79b7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_73dd706d852e79b7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_73dd706d852e79b7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_73dd706d852e79b7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_73dd706d852e79b7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_73dd706d852e79b7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_73dd706d852e79b7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_73dd706d852e79b7)]
    fn reference_73dd706d852e79b7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_73dd706d852e79b7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8783b474a4d91819(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8783B474A4D91819,
        GROUP_NAME,
        "count_rust_location_uri_8783b474a4d91819"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8783b474a4d91819)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8783b474a4d91819)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8783b474a4d91819)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8783b474a4d91819)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8783b474a4d91819)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8783b474a4d91819)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8783b474a4d91819)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8783b474a4d91819)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8783b474a4d91819)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8783b474a4d91819)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8783b474a4d91819)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8783b474a4d91819)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8783b474a4d91819)]
    fn rust_8783b474a4d91819(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8783b474a4d91819"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8783b474a4d91819(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8783B474A4D91819,
        GROUP_NAME,
        "count_rust_location_uri_8783b474a4d91819"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8783b474a4d91819)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8783b474a4d91819)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8783b474a4d91819)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8783b474a4d91819)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8783b474a4d91819)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8783b474a4d91819)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8783b474a4d91819)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8783b474a4d91819)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8783b474a4d91819)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8783b474a4d91819)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8783b474a4d91819)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8783b474a4d91819)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8783b474a4d91819)]
    fn reference_8783b474a4d91819(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8783b474a4d91819"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b04dc70888d98401(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B04DC70888D98401,
        GROUP_NAME,
        "count_rust_location_uri_b04dc70888d98401"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b04dc70888d98401)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b04dc70888d98401)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b04dc70888d98401)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b04dc70888d98401)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b04dc70888d98401)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b04dc70888d98401)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b04dc70888d98401)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b04dc70888d98401)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b04dc70888d98401)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b04dc70888d98401)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b04dc70888d98401)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b04dc70888d98401)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b04dc70888d98401)]
    fn rust_b04dc70888d98401(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b04dc70888d98401"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b04dc70888d98401(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B04DC70888D98401,
        GROUP_NAME,
        "count_rust_location_uri_b04dc70888d98401"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b04dc70888d98401)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b04dc70888d98401)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b04dc70888d98401)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b04dc70888d98401)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b04dc70888d98401)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b04dc70888d98401)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b04dc70888d98401)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b04dc70888d98401)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b04dc70888d98401)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b04dc70888d98401)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b04dc70888d98401)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b04dc70888d98401)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b04dc70888d98401)]
    fn reference_b04dc70888d98401(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b04dc70888d98401"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5994b7623f04f05c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5994B7623F04F05C,
        GROUP_NAME,
        "count_rust_a_foo_bar_z_5994b7623f04f05c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5994b7623f04f05c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5994b7623f04f05c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5994b7623f04f05c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5994b7623f04f05c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5994b7623f04f05c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5994b7623f04f05c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5994b7623f04f05c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5994b7623f04f05c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5994b7623f04f05c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5994b7623f04f05c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5994b7623f04f05c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5994b7623f04f05c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5994b7623f04f05c)]
    fn rust_5994b7623f04f05c(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5994b7623f04f05c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5994b7623f04f05c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5994B7623F04F05C,
        GROUP_NAME,
        "count_rust_a_foo_bar_z_5994b7623f04f05c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5994b7623f04f05c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5994b7623f04f05c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5994b7623f04f05c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5994b7623f04f05c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5994b7623f04f05c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5994b7623f04f05c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5994b7623f04f05c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5994b7623f04f05c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5994b7623f04f05c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5994b7623f04f05c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5994b7623f04f05c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5994b7623f04f05c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5994b7623f04f05c)]
    fn reference_5994b7623f04f05c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5994b7623f04f05c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8de6ad009fc2439a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8DE6AD009FC2439A,
        GROUP_NAME,
        "count_pcre_text_message_8de6ad009fc2439a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8de6ad009fc2439a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8de6ad009fc2439a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8de6ad009fc2439a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8de6ad009fc2439a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8de6ad009fc2439a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8de6ad009fc2439a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8de6ad009fc2439a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8de6ad009fc2439a)]
    #[bench::space_run(args = (8usize), setup = setup_native_8de6ad009fc2439a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8de6ad009fc2439a)]
    #[bench::alternating(args = (10usize), setup = setup_native_8de6ad009fc2439a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8de6ad009fc2439a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8de6ad009fc2439a)]
    fn native_8de6ad009fc2439a(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8de6ad009fc2439a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8de6ad009fc2439a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8DE6AD009FC2439A,
        GROUP_NAME,
        "count_rust_text_message_8de6ad009fc2439a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8de6ad009fc2439a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8de6ad009fc2439a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8de6ad009fc2439a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8de6ad009fc2439a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8de6ad009fc2439a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8de6ad009fc2439a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8de6ad009fc2439a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8de6ad009fc2439a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8de6ad009fc2439a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8de6ad009fc2439a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8de6ad009fc2439a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8de6ad009fc2439a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8de6ad009fc2439a)]
    fn rust_8de6ad009fc2439a(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8de6ad009fc2439a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8de6ad009fc2439a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8DE6AD009FC2439A,
        GROUP_NAME,
        "count_rust_text_message_8de6ad009fc2439a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8de6ad009fc2439a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8de6ad009fc2439a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8de6ad009fc2439a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8de6ad009fc2439a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8de6ad009fc2439a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8de6ad009fc2439a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8de6ad009fc2439a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8de6ad009fc2439a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8de6ad009fc2439a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8de6ad009fc2439a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8de6ad009fc2439a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8de6ad009fc2439a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8de6ad009fc2439a)]
    fn reference_8de6ad009fc2439a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8de6ad009fc2439a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b8724fd0df4bd100(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B8724FD0DF4BD100,
        GROUP_NAME,
        "count_pcre_begin_end_b8724fd0df4bd100"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b8724fd0df4bd100)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b8724fd0df4bd100)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b8724fd0df4bd100)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b8724fd0df4bd100)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b8724fd0df4bd100)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b8724fd0df4bd100)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b8724fd0df4bd100)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b8724fd0df4bd100)]
    #[bench::space_run(args = (8usize), setup = setup_native_b8724fd0df4bd100)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b8724fd0df4bd100)]
    #[bench::alternating(args = (10usize), setup = setup_native_b8724fd0df4bd100)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b8724fd0df4bd100)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b8724fd0df4bd100)]
    fn native_b8724fd0df4bd100(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b8724fd0df4bd100"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b8724fd0df4bd100(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B8724FD0DF4BD100,
        GROUP_NAME,
        "count_rust_begin_end_b8724fd0df4bd100"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b8724fd0df4bd100)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b8724fd0df4bd100)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b8724fd0df4bd100)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b8724fd0df4bd100)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b8724fd0df4bd100)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b8724fd0df4bd100)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b8724fd0df4bd100)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b8724fd0df4bd100)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b8724fd0df4bd100)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b8724fd0df4bd100)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b8724fd0df4bd100)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b8724fd0df4bd100)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b8724fd0df4bd100)]
    fn rust_b8724fd0df4bd100(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b8724fd0df4bd100"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b8724fd0df4bd100(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B8724FD0DF4BD100,
        GROUP_NAME,
        "count_rust_begin_end_b8724fd0df4bd100"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b8724fd0df4bd100)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b8724fd0df4bd100)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b8724fd0df4bd100)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b8724fd0df4bd100)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b8724fd0df4bd100)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b8724fd0df4bd100)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b8724fd0df4bd100)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b8724fd0df4bd100)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b8724fd0df4bd100)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b8724fd0df4bd100)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b8724fd0df4bd100)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b8724fd0df4bd100)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b8724fd0df4bd100)]
    fn reference_b8724fd0df4bd100(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b8724fd0df4bd100"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c8154427ad4c43f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C8154427AD4C43F2,
        GROUP_NAME,
        "count_pcre_ellipsis_invisible_c8154427ad4c43f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c8154427ad4c43f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c8154427ad4c43f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c8154427ad4c43f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c8154427ad4c43f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c8154427ad4c43f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c8154427ad4c43f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c8154427ad4c43f2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c8154427ad4c43f2)]
    #[bench::space_run(args = (8usize), setup = setup_native_c8154427ad4c43f2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c8154427ad4c43f2)]
    #[bench::alternating(args = (10usize), setup = setup_native_c8154427ad4c43f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c8154427ad4c43f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c8154427ad4c43f2)]
    fn native_c8154427ad4c43f2(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c8154427ad4c43f2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c8154427ad4c43f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C8154427AD4C43F2,
        GROUP_NAME,
        "count_rust_ellipsis_invisible_c8154427ad4c43f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c8154427ad4c43f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c8154427ad4c43f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c8154427ad4c43f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c8154427ad4c43f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c8154427ad4c43f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c8154427ad4c43f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c8154427ad4c43f2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c8154427ad4c43f2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c8154427ad4c43f2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c8154427ad4c43f2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c8154427ad4c43f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c8154427ad4c43f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c8154427ad4c43f2)]
    fn rust_c8154427ad4c43f2(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c8154427ad4c43f2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c8154427ad4c43f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C8154427AD4C43F2,
        GROUP_NAME,
        "count_rust_ellipsis_invisible_c8154427ad4c43f2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c8154427ad4c43f2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c8154427ad4c43f2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c8154427ad4c43f2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c8154427ad4c43f2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c8154427ad4c43f2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c8154427ad4c43f2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c8154427ad4c43f2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c8154427ad4c43f2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c8154427ad4c43f2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c8154427ad4c43f2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c8154427ad4c43f2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c8154427ad4c43f2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c8154427ad4c43f2)]
    fn reference_c8154427ad4c43f2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c8154427ad4c43f2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d212ad6645f765af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D212AD6645F765AF,
        GROUP_NAME,
        "count_pcre_stop_vacation_d212ad6645f765af"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d212ad6645f765af)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d212ad6645f765af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d212ad6645f765af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d212ad6645f765af)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d212ad6645f765af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d212ad6645f765af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d212ad6645f765af)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d212ad6645f765af)]
    #[bench::space_run(args = (8usize), setup = setup_native_d212ad6645f765af)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d212ad6645f765af)]
    #[bench::alternating(args = (10usize), setup = setup_native_d212ad6645f765af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d212ad6645f765af)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d212ad6645f765af)]
    fn native_d212ad6645f765af(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d212ad6645f765af"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d212ad6645f765af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D212AD6645F765AF,
        GROUP_NAME,
        "count_rust_stop_vacation_d212ad6645f765af"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d212ad6645f765af)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d212ad6645f765af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d212ad6645f765af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d212ad6645f765af)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d212ad6645f765af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d212ad6645f765af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d212ad6645f765af)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d212ad6645f765af)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d212ad6645f765af)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d212ad6645f765af)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d212ad6645f765af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d212ad6645f765af)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d212ad6645f765af)]
    fn rust_d212ad6645f765af(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d212ad6645f765af"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d212ad6645f765af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D212AD6645F765AF,
        GROUP_NAME,
        "count_rust_stop_vacation_d212ad6645f765af"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d212ad6645f765af)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d212ad6645f765af)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d212ad6645f765af)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d212ad6645f765af)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d212ad6645f765af)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d212ad6645f765af)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d212ad6645f765af)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d212ad6645f765af)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d212ad6645f765af)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d212ad6645f765af)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d212ad6645f765af)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d212ad6645f765af)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d212ad6645f765af)]
    fn reference_d212ad6645f765af(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d212ad6645f765af"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f73b1568ffb5849a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F73B1568FFB5849A,
        GROUP_NAME,
        "count_pcre_mention_hashtag_f73b1568ffb5849a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f73b1568ffb5849a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f73b1568ffb5849a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f73b1568ffb5849a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f73b1568ffb5849a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f73b1568ffb5849a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f73b1568ffb5849a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f73b1568ffb5849a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f73b1568ffb5849a)]
    #[bench::space_run(args = (8usize), setup = setup_native_f73b1568ffb5849a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f73b1568ffb5849a)]
    #[bench::alternating(args = (10usize), setup = setup_native_f73b1568ffb5849a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f73b1568ffb5849a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f73b1568ffb5849a)]
    fn native_f73b1568ffb5849a(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f73b1568ffb5849a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f73b1568ffb5849a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F73B1568FFB5849A,
        GROUP_NAME,
        "count_rust_mention_hashtag_f73b1568ffb5849a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f73b1568ffb5849a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f73b1568ffb5849a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f73b1568ffb5849a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f73b1568ffb5849a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f73b1568ffb5849a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f73b1568ffb5849a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f73b1568ffb5849a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f73b1568ffb5849a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f73b1568ffb5849a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f73b1568ffb5849a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f73b1568ffb5849a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f73b1568ffb5849a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f73b1568ffb5849a)]
    fn rust_f73b1568ffb5849a(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f73b1568ffb5849a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f73b1568ffb5849a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F73B1568FFB5849A,
        GROUP_NAME,
        "count_rust_mention_hashtag_f73b1568ffb5849a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f73b1568ffb5849a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f73b1568ffb5849a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f73b1568ffb5849a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f73b1568ffb5849a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f73b1568ffb5849a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f73b1568ffb5849a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f73b1568ffb5849a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f73b1568ffb5849a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f73b1568ffb5849a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f73b1568ffb5849a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f73b1568ffb5849a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f73b1568ffb5849a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f73b1568ffb5849a)]
    fn reference_f73b1568ffb5849a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f73b1568ffb5849a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_277d51a417dc4e68(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_277D51A417DC4E68,
        GROUP_NAME,
        "count_rust_a_z0_9_277d51a417dc4e68"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_277d51a417dc4e68)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_277d51a417dc4e68)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_277d51a417dc4e68)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_277d51a417dc4e68)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_277d51a417dc4e68)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_277d51a417dc4e68)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_277d51a417dc4e68)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_277d51a417dc4e68)]
    #[bench::space_run(args = (8usize), setup = setup_rust_277d51a417dc4e68)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_277d51a417dc4e68)]
    #[bench::alternating(args = (10usize), setup = setup_rust_277d51a417dc4e68)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_277d51a417dc4e68)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_277d51a417dc4e68)]
    fn rust_277d51a417dc4e68(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_277d51a417dc4e68"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_277d51a417dc4e68(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_277D51A417DC4E68,
        GROUP_NAME,
        "count_rust_a_z0_9_277d51a417dc4e68"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_277d51a417dc4e68)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_277d51a417dc4e68)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_277d51a417dc4e68)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_277d51a417dc4e68)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_277d51a417dc4e68)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_277d51a417dc4e68)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_277d51a417dc4e68)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_277d51a417dc4e68)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_277d51a417dc4e68)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_277d51a417dc4e68)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_277d51a417dc4e68)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_277d51a417dc4e68)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_277d51a417dc4e68)]
    fn reference_277d51a417dc4e68(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_277d51a417dc4e68"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8b0ff67e7a4c8930(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8B0FF67E7A4C8930,
        GROUP_NAME,
        "count_rust_false_null_a_z_8b0ff67e7a4c8930"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8b0ff67e7a4c8930)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8b0ff67e7a4c8930)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8b0ff67e7a4c8930)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8b0ff67e7a4c8930)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8b0ff67e7a4c8930)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8b0ff67e7a4c8930)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8b0ff67e7a4c8930)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8b0ff67e7a4c8930)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8b0ff67e7a4c8930)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8b0ff67e7a4c8930)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8b0ff67e7a4c8930)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8b0ff67e7a4c8930)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8b0ff67e7a4c8930)]
    fn rust_8b0ff67e7a4c8930(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8b0ff67e7a4c8930"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8b0ff67e7a4c8930(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8B0FF67E7A4C8930,
        GROUP_NAME,
        "count_rust_false_null_a_z_8b0ff67e7a4c8930"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8b0ff67e7a4c8930)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8b0ff67e7a4c8930)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8b0ff67e7a4c8930)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8b0ff67e7a4c8930)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8b0ff67e7a4c8930)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8b0ff67e7a4c8930)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8b0ff67e7a4c8930)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8b0ff67e7a4c8930)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8b0ff67e7a4c8930)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8b0ff67e7a4c8930)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8b0ff67e7a4c8930)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8b0ff67e7a4c8930)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8b0ff67e7a4c8930)]
    fn reference_8b0ff67e7a4c8930(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8b0ff67e7a4c8930"
        );
        std::hint::black_box(result)
    }
    fn setup_native_124d77c064a4fba5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_124D77C064A4FBA5,
        GROUP_NAME,
        "count_pcre_convert_identify_exe_124d77c064a4fba5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_124d77c064a4fba5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_124d77c064a4fba5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_124d77c064a4fba5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_124d77c064a4fba5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_124d77c064a4fba5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_124d77c064a4fba5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_124d77c064a4fba5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_124d77c064a4fba5)]
    #[bench::space_run(args = (8usize), setup = setup_native_124d77c064a4fba5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_124d77c064a4fba5)]
    #[bench::alternating(args = (10usize), setup = setup_native_124d77c064a4fba5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_124d77c064a4fba5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_124d77c064a4fba5)]
    fn native_124d77c064a4fba5(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_124d77c064a4fba5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_124d77c064a4fba5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_124D77C064A4FBA5,
        GROUP_NAME,
        "count_rust_convert_identify_exe_124d77c064a4fba5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_124d77c064a4fba5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_124d77c064a4fba5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_124d77c064a4fba5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_124d77c064a4fba5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_124d77c064a4fba5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_124d77c064a4fba5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_124d77c064a4fba5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_124d77c064a4fba5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_124d77c064a4fba5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_124d77c064a4fba5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_124d77c064a4fba5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_124d77c064a4fba5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_124d77c064a4fba5)]
    fn rust_124d77c064a4fba5(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_124d77c064a4fba5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_124d77c064a4fba5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_124D77C064A4FBA5,
        GROUP_NAME,
        "count_rust_convert_identify_exe_124d77c064a4fba5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_124d77c064a4fba5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_124d77c064a4fba5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_124d77c064a4fba5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_124d77c064a4fba5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_124d77c064a4fba5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_124d77c064a4fba5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_124d77c064a4fba5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_124d77c064a4fba5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_124d77c064a4fba5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_124d77c064a4fba5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_124d77c064a4fba5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_124d77c064a4fba5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_124d77c064a4fba5)]
    fn reference_124d77c064a4fba5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_124d77c064a4fba5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fffbea8212f9e6b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FFFBEA8212F9E6B2,
        GROUP_NAME,
        "count_rust_http_ftp_s_fffbea8212f9e6b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fffbea8212f9e6b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fffbea8212f9e6b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fffbea8212f9e6b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fffbea8212f9e6b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fffbea8212f9e6b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fffbea8212f9e6b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fffbea8212f9e6b2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fffbea8212f9e6b2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fffbea8212f9e6b2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fffbea8212f9e6b2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fffbea8212f9e6b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fffbea8212f9e6b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fffbea8212f9e6b2)]
    fn rust_fffbea8212f9e6b2(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fffbea8212f9e6b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fffbea8212f9e6b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FFFBEA8212F9E6B2,
        GROUP_NAME,
        "count_rust_http_ftp_s_fffbea8212f9e6b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fffbea8212f9e6b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fffbea8212f9e6b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fffbea8212f9e6b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fffbea8212f9e6b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fffbea8212f9e6b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fffbea8212f9e6b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fffbea8212f9e6b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fffbea8212f9e6b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fffbea8212f9e6b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fffbea8212f9e6b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fffbea8212f9e6b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fffbea8212f9e6b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fffbea8212f9e6b2)]
    fn reference_fffbea8212f9e6b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fffbea8212f9e6b2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d6b726f90961201a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D6B726F90961201A,
        GROUP_NAME,
        "count_pcre_config_env_a_z0_d6b726f90961201a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d6b726f90961201a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d6b726f90961201a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d6b726f90961201a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d6b726f90961201a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d6b726f90961201a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d6b726f90961201a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d6b726f90961201a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d6b726f90961201a)]
    #[bench::space_run(args = (8usize), setup = setup_native_d6b726f90961201a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d6b726f90961201a)]
    #[bench::alternating(args = (10usize), setup = setup_native_d6b726f90961201a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d6b726f90961201a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d6b726f90961201a)]
    fn native_d6b726f90961201a(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d6b726f90961201a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d6b726f90961201a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D6B726F90961201A,
        GROUP_NAME,
        "count_rust_config_env_a_z0_d6b726f90961201a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d6b726f90961201a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d6b726f90961201a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d6b726f90961201a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d6b726f90961201a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d6b726f90961201a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d6b726f90961201a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d6b726f90961201a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d6b726f90961201a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d6b726f90961201a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d6b726f90961201a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d6b726f90961201a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d6b726f90961201a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d6b726f90961201a)]
    fn rust_d6b726f90961201a(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d6b726f90961201a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d6b726f90961201a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D6B726F90961201A,
        GROUP_NAME,
        "count_rust_config_env_a_z0_d6b726f90961201a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d6b726f90961201a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d6b726f90961201a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d6b726f90961201a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d6b726f90961201a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d6b726f90961201a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d6b726f90961201a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d6b726f90961201a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d6b726f90961201a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d6b726f90961201a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d6b726f90961201a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d6b726f90961201a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d6b726f90961201a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d6b726f90961201a)]
    fn reference_d6b726f90961201a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d6b726f90961201a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e2e8e9cd470322c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E2E8E9CD470322C9,
        GROUP_NAME,
        "count_rust_value_count_gteqnl_2_e2e8e9cd470322c9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e2e8e9cd470322c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e2e8e9cd470322c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e2e8e9cd470322c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e2e8e9cd470322c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e2e8e9cd470322c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e2e8e9cd470322c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e2e8e9cd470322c9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e2e8e9cd470322c9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e2e8e9cd470322c9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e2e8e9cd470322c9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e2e8e9cd470322c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e2e8e9cd470322c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e2e8e9cd470322c9)]
    fn rust_e2e8e9cd470322c9(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e2e8e9cd470322c9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e2e8e9cd470322c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E2E8E9CD470322C9,
        GROUP_NAME,
        "count_rust_value_count_gteqnl_2_e2e8e9cd470322c9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e2e8e9cd470322c9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e2e8e9cd470322c9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e2e8e9cd470322c9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e2e8e9cd470322c9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e2e8e9cd470322c9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e2e8e9cd470322c9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e2e8e9cd470322c9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e2e8e9cd470322c9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e2e8e9cd470322c9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e2e8e9cd470322c9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e2e8e9cd470322c9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e2e8e9cd470322c9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e2e8e9cd470322c9)]
    fn reference_e2e8e9cd470322c9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e2e8e9cd470322c9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1a25183e0804131c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1A25183E0804131C,
        GROUP_NAME,
        "count_pcre_bc_tb_1_023456789acdefghjklm_1a25183e0804131c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1a25183e0804131c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1a25183e0804131c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1a25183e0804131c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1a25183e0804131c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1a25183e0804131c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1a25183e0804131c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1a25183e0804131c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1a25183e0804131c)]
    #[bench::space_run(args = (8usize), setup = setup_native_1a25183e0804131c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1a25183e0804131c)]
    #[bench::alternating(args = (10usize), setup = setup_native_1a25183e0804131c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1a25183e0804131c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1a25183e0804131c)]
    fn native_1a25183e0804131c(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1a25183e0804131c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1a25183e0804131c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1A25183E0804131C,
        GROUP_NAME,
        "count_rust_bc_tb_1_023456789acdefghjklm_1a25183e0804131c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1a25183e0804131c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1a25183e0804131c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1a25183e0804131c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1a25183e0804131c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1a25183e0804131c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1a25183e0804131c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1a25183e0804131c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1a25183e0804131c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1a25183e0804131c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1a25183e0804131c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1a25183e0804131c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1a25183e0804131c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1a25183e0804131c)]
    fn rust_1a25183e0804131c(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1a25183e0804131c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1a25183e0804131c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1A25183E0804131C,
        GROUP_NAME,
        "count_rust_bc_tb_1_023456789acdefghjklm_1a25183e0804131c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1a25183e0804131c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1a25183e0804131c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1a25183e0804131c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1a25183e0804131c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1a25183e0804131c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1a25183e0804131c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1a25183e0804131c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1a25183e0804131c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1a25183e0804131c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1a25183e0804131c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1a25183e0804131c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1a25183e0804131c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1a25183e0804131c)]
    fn reference_1a25183e0804131c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1a25183e0804131c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c14382bde08b356e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C14382BDE08B356E,
        GROUP_NAME,
        "count_pcre_a_http_https_jsfiddle_c14382bde08b356e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c14382bde08b356e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c14382bde08b356e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c14382bde08b356e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c14382bde08b356e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c14382bde08b356e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c14382bde08b356e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c14382bde08b356e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c14382bde08b356e)]
    #[bench::space_run(args = (8usize), setup = setup_native_c14382bde08b356e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c14382bde08b356e)]
    #[bench::alternating(args = (10usize), setup = setup_native_c14382bde08b356e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c14382bde08b356e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c14382bde08b356e)]
    fn native_c14382bde08b356e(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c14382bde08b356e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c14382bde08b356e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C14382BDE08B356E,
        GROUP_NAME,
        "count_rust_a_http_https_jsfiddle_c14382bde08b356e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c14382bde08b356e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c14382bde08b356e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c14382bde08b356e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c14382bde08b356e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c14382bde08b356e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c14382bde08b356e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c14382bde08b356e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c14382bde08b356e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c14382bde08b356e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c14382bde08b356e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c14382bde08b356e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c14382bde08b356e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c14382bde08b356e)]
    fn rust_c14382bde08b356e(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c14382bde08b356e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c14382bde08b356e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C14382BDE08B356E,
        GROUP_NAME,
        "count_rust_a_http_https_jsfiddle_c14382bde08b356e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c14382bde08b356e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c14382bde08b356e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c14382bde08b356e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c14382bde08b356e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c14382bde08b356e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c14382bde08b356e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c14382bde08b356e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c14382bde08b356e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c14382bde08b356e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c14382bde08b356e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c14382bde08b356e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c14382bde08b356e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c14382bde08b356e)]
    fn reference_c14382bde08b356e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c14382bde08b356e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0376b1701d12be6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0376B1701D12BE6C,
        GROUP_NAME,
        "count_rust_audio_video_0376b1701d12be6c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0376b1701d12be6c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0376b1701d12be6c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0376b1701d12be6c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0376b1701d12be6c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0376b1701d12be6c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0376b1701d12be6c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0376b1701d12be6c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0376b1701d12be6c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0376b1701d12be6c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0376b1701d12be6c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0376b1701d12be6c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0376b1701d12be6c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0376b1701d12be6c)]
    fn rust_0376b1701d12be6c(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0376b1701d12be6c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0376b1701d12be6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0376B1701D12BE6C,
        GROUP_NAME,
        "count_rust_audio_video_0376b1701d12be6c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0376b1701d12be6c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0376b1701d12be6c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0376b1701d12be6c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0376b1701d12be6c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0376b1701d12be6c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0376b1701d12be6c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0376b1701d12be6c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0376b1701d12be6c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0376b1701d12be6c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0376b1701d12be6c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0376b1701d12be6c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0376b1701d12be6c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0376b1701d12be6c)]
    fn reference_0376b1701d12be6c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0376b1701d12be6c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_198c46a43f13f8de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_198C46A43F13F8DE,
        GROUP_NAME,
        "count_rust_text_application_198c46a43f13f8de"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_198c46a43f13f8de)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_198c46a43f13f8de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_198c46a43f13f8de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_198c46a43f13f8de)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_198c46a43f13f8de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_198c46a43f13f8de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_198c46a43f13f8de)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_198c46a43f13f8de)]
    #[bench::space_run(args = (8usize), setup = setup_rust_198c46a43f13f8de)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_198c46a43f13f8de)]
    #[bench::alternating(args = (10usize), setup = setup_rust_198c46a43f13f8de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_198c46a43f13f8de)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_198c46a43f13f8de)]
    fn rust_198c46a43f13f8de(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_198c46a43f13f8de"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_198c46a43f13f8de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_198C46A43F13F8DE,
        GROUP_NAME,
        "count_rust_text_application_198c46a43f13f8de"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_198c46a43f13f8de)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_198c46a43f13f8de)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_198c46a43f13f8de)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_198c46a43f13f8de)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_198c46a43f13f8de)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_198c46a43f13f8de)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_198c46a43f13f8de)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_198c46a43f13f8de)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_198c46a43f13f8de)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_198c46a43f13f8de)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_198c46a43f13f8de)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_198c46a43f13f8de)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_198c46a43f13f8de)]
    fn reference_198c46a43f13f8de(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_198c46a43f13f8de"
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
                criterion::BenchmarkId::new(RUST_B7EAA7B5EEE64A29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b7eaa7b5eee64a29(regime);
                    bencher.iter(|| rust_b7eaa7b5eee64a29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B7EAA7B5EEE64A29.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b7eaa7b5eee64a29(regime);
                    bencher.iter(|| reference_b7eaa7b5eee64a29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8DD9EEC1D88A616B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8dd9eec1d88a616b(regime);
                    bencher.iter(|| native_8dd9eec1d88a616b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8DD9EEC1D88A616B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8dd9eec1d88a616b(regime);
                    bencher.iter(|| rust_8dd9eec1d88a616b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8DD9EEC1D88A616B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8dd9eec1d88a616b(regime);
                    bencher.iter(|| reference_8dd9eec1d88a616b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_00B6DB5EC26782F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_00b6db5ec26782f0(regime);
                    bencher.iter(|| rust_00b6db5ec26782f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_00B6DB5EC26782F0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_00b6db5ec26782f0(regime);
                    bencher.iter(|| reference_00b6db5ec26782f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C63226B4274CB6DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c63226b4274cb6df(regime);
                    bencher.iter(|| native_c63226b4274cb6df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C63226B4274CB6DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c63226b4274cb6df(regime);
                    bencher.iter(|| rust_c63226b4274cb6df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C63226B4274CB6DF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c63226b4274cb6df(regime);
                    bencher.iter(|| reference_c63226b4274cb6df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C6530EC35051A22B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c6530ec35051a22b(regime);
                    bencher.iter(|| rust_c6530ec35051a22b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C6530EC35051A22B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c6530ec35051a22b(regime);
                    bencher.iter(|| reference_c6530ec35051a22b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0020DBB35407F9BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0020dbb35407f9bf(regime);
                    bencher.iter(|| rust_0020dbb35407f9bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0020DBB35407F9BF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0020dbb35407f9bf(regime);
                    bencher.iter(|| reference_0020dbb35407f9bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4085FD210B485960.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4085fd210b485960(regime);
                    bencher.iter(|| native_4085fd210b485960(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4085FD210B485960.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4085fd210b485960(regime);
                    bencher.iter(|| rust_4085fd210b485960(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4085FD210B485960.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4085fd210b485960(regime);
                    bencher.iter(|| reference_4085fd210b485960(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_90C84B882FF23FC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_90c84b882ff23fc7(regime);
                    bencher.iter(|| native_90c84b882ff23fc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_90C84B882FF23FC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_90c84b882ff23fc7(regime);
                    bencher.iter(|| rust_90c84b882ff23fc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_90C84B882FF23FC7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_90c84b882ff23fc7(regime);
                    bencher.iter(|| reference_90c84b882ff23fc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_44411FB63DF8FA65.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_44411fb63df8fa65(regime);
                    bencher.iter(|| native_44411fb63df8fa65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_44411FB63DF8FA65.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_44411fb63df8fa65(regime);
                    bencher.iter(|| rust_44411fb63df8fa65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_44411FB63DF8FA65.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_44411fb63df8fa65(regime);
                    bencher.iter(|| reference_44411fb63df8fa65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B1D614342237970E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b1d614342237970e(regime);
                    bencher.iter(|| native_b1d614342237970e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B1D614342237970E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b1d614342237970e(regime);
                    bencher.iter(|| rust_b1d614342237970e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B1D614342237970E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b1d614342237970e(regime);
                    bencher.iter(|| reference_b1d614342237970e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0BF1A45161B66C4E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0bf1a45161b66c4e(regime);
                    bencher.iter(|| rust_0bf1a45161b66c4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0BF1A45161B66C4E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0bf1a45161b66c4e(regime);
                    bencher.iter(|| reference_0bf1a45161b66c4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_132687D48F05661E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_132687d48f05661e(regime);
                    bencher.iter(|| rust_132687d48f05661e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_132687D48F05661E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_132687d48f05661e(regime);
                    bencher.iter(|| reference_132687d48f05661e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6D0D63150420C1ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6d0d63150420c1ed(regime);
                    bencher.iter(|| rust_6d0d63150420c1ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6D0D63150420C1ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6d0d63150420c1ed(regime);
                    bencher.iter(|| reference_6d0d63150420c1ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_73DD706D852E79B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_73dd706d852e79b7(regime);
                    bencher.iter(|| native_73dd706d852e79b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_73DD706D852E79B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_73dd706d852e79b7(regime);
                    bencher.iter(|| rust_73dd706d852e79b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_73DD706D852E79B7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_73dd706d852e79b7(regime);
                    bencher.iter(|| reference_73dd706d852e79b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8783B474A4D91819.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8783b474a4d91819(regime);
                    bencher.iter(|| rust_8783b474a4d91819(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8783B474A4D91819.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8783b474a4d91819(regime);
                    bencher.iter(|| reference_8783b474a4d91819(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B04DC70888D98401.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b04dc70888d98401(regime);
                    bencher.iter(|| rust_b04dc70888d98401(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B04DC70888D98401.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b04dc70888d98401(regime);
                    bencher.iter(|| reference_b04dc70888d98401(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5994B7623F04F05C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5994b7623f04f05c(regime);
                    bencher.iter(|| rust_5994b7623f04f05c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5994B7623F04F05C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5994b7623f04f05c(regime);
                    bencher.iter(|| reference_5994b7623f04f05c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8DE6AD009FC2439A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8de6ad009fc2439a(regime);
                    bencher.iter(|| native_8de6ad009fc2439a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8DE6AD009FC2439A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8de6ad009fc2439a(regime);
                    bencher.iter(|| rust_8de6ad009fc2439a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8DE6AD009FC2439A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8de6ad009fc2439a(regime);
                    bencher.iter(|| reference_8de6ad009fc2439a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B8724FD0DF4BD100.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b8724fd0df4bd100(regime);
                    bencher.iter(|| native_b8724fd0df4bd100(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B8724FD0DF4BD100.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b8724fd0df4bd100(regime);
                    bencher.iter(|| rust_b8724fd0df4bd100(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B8724FD0DF4BD100.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b8724fd0df4bd100(regime);
                    bencher.iter(|| reference_b8724fd0df4bd100(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C8154427AD4C43F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c8154427ad4c43f2(regime);
                    bencher.iter(|| native_c8154427ad4c43f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C8154427AD4C43F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c8154427ad4c43f2(regime);
                    bencher.iter(|| rust_c8154427ad4c43f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C8154427AD4C43F2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c8154427ad4c43f2(regime);
                    bencher.iter(|| reference_c8154427ad4c43f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D212AD6645F765AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d212ad6645f765af(regime);
                    bencher.iter(|| native_d212ad6645f765af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D212AD6645F765AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d212ad6645f765af(regime);
                    bencher.iter(|| rust_d212ad6645f765af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D212AD6645F765AF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d212ad6645f765af(regime);
                    bencher.iter(|| reference_d212ad6645f765af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F73B1568FFB5849A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f73b1568ffb5849a(regime);
                    bencher.iter(|| native_f73b1568ffb5849a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F73B1568FFB5849A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f73b1568ffb5849a(regime);
                    bencher.iter(|| rust_f73b1568ffb5849a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F73B1568FFB5849A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f73b1568ffb5849a(regime);
                    bencher.iter(|| reference_f73b1568ffb5849a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_277D51A417DC4E68.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_277d51a417dc4e68(regime);
                    bencher.iter(|| rust_277d51a417dc4e68(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_277D51A417DC4E68.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_277d51a417dc4e68(regime);
                    bencher.iter(|| reference_277d51a417dc4e68(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8B0FF67E7A4C8930.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8b0ff67e7a4c8930(regime);
                    bencher.iter(|| rust_8b0ff67e7a4c8930(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8B0FF67E7A4C8930.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8b0ff67e7a4c8930(regime);
                    bencher.iter(|| reference_8b0ff67e7a4c8930(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_124D77C064A4FBA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_124d77c064a4fba5(regime);
                    bencher.iter(|| native_124d77c064a4fba5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_124D77C064A4FBA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_124d77c064a4fba5(regime);
                    bencher.iter(|| rust_124d77c064a4fba5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_124D77C064A4FBA5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_124d77c064a4fba5(regime);
                    bencher.iter(|| reference_124d77c064a4fba5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FFFBEA8212F9E6B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fffbea8212f9e6b2(regime);
                    bencher.iter(|| rust_fffbea8212f9e6b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FFFBEA8212F9E6B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fffbea8212f9e6b2(regime);
                    bencher.iter(|| reference_fffbea8212f9e6b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D6B726F90961201A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d6b726f90961201a(regime);
                    bencher.iter(|| native_d6b726f90961201a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D6B726F90961201A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d6b726f90961201a(regime);
                    bencher.iter(|| rust_d6b726f90961201a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D6B726F90961201A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d6b726f90961201a(regime);
                    bencher.iter(|| reference_d6b726f90961201a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E2E8E9CD470322C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e2e8e9cd470322c9(regime);
                    bencher.iter(|| rust_e2e8e9cd470322c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E2E8E9CD470322C9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e2e8e9cd470322c9(regime);
                    bencher.iter(|| reference_e2e8e9cd470322c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1A25183E0804131C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1a25183e0804131c(regime);
                    bencher.iter(|| native_1a25183e0804131c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1A25183E0804131C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1a25183e0804131c(regime);
                    bencher.iter(|| rust_1a25183e0804131c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1A25183E0804131C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1a25183e0804131c(regime);
                    bencher.iter(|| reference_1a25183e0804131c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C14382BDE08B356E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c14382bde08b356e(regime);
                    bencher.iter(|| native_c14382bde08b356e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C14382BDE08B356E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c14382bde08b356e(regime);
                    bencher.iter(|| rust_c14382bde08b356e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C14382BDE08B356E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c14382bde08b356e(regime);
                    bencher.iter(|| reference_c14382bde08b356e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0376B1701D12BE6C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0376b1701d12be6c(regime);
                    bencher.iter(|| rust_0376b1701d12be6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0376B1701D12BE6C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0376b1701d12be6c(regime);
                    bencher.iter(|| reference_0376b1701d12be6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_198C46A43F13F8DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_198c46a43f13f8de(regime);
                    bencher.iter(|| rust_198c46a43f13f8de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_198C46A43F13F8DE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_198c46a43f13f8de(regime);
                    bencher.iter(|| reference_198c46a43f13f8de(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_B7EAA7B5EEE64A29 , REFERENCE_B7EAA7B5EEE64A29 , NATIVE_8DD9EEC1D88A616B , RUST_8DD9EEC1D88A616B , REFERENCE_8DD9EEC1D88A616B , RUST_00B6DB5EC26782F0 , REFERENCE_00B6DB5EC26782F0 , NATIVE_C63226B4274CB6DF , RUST_C63226B4274CB6DF , REFERENCE_C63226B4274CB6DF , RUST_C6530EC35051A22B , REFERENCE_C6530EC35051A22B , RUST_0020DBB35407F9BF , REFERENCE_0020DBB35407F9BF , NATIVE_4085FD210B485960 , RUST_4085FD210B485960 , REFERENCE_4085FD210B485960 , NATIVE_90C84B882FF23FC7 , RUST_90C84B882FF23FC7 , REFERENCE_90C84B882FF23FC7 , NATIVE_44411FB63DF8FA65 , RUST_44411FB63DF8FA65 , REFERENCE_44411FB63DF8FA65 , NATIVE_B1D614342237970E , RUST_B1D614342237970E , REFERENCE_B1D614342237970E , RUST_0BF1A45161B66C4E , REFERENCE_0BF1A45161B66C4E , RUST_132687D48F05661E , REFERENCE_132687D48F05661E , RUST_6D0D63150420C1ED , REFERENCE_6D0D63150420C1ED , NATIVE_73DD706D852E79B7 , RUST_73DD706D852E79B7 , REFERENCE_73DD706D852E79B7 , RUST_8783B474A4D91819 , REFERENCE_8783B474A4D91819 , RUST_B04DC70888D98401 , REFERENCE_B04DC70888D98401 , RUST_5994B7623F04F05C , REFERENCE_5994B7623F04F05C , NATIVE_8DE6AD009FC2439A , RUST_8DE6AD009FC2439A , REFERENCE_8DE6AD009FC2439A , NATIVE_B8724FD0DF4BD100 , RUST_B8724FD0DF4BD100 , REFERENCE_B8724FD0DF4BD100 , NATIVE_C8154427AD4C43F2 , RUST_C8154427AD4C43F2 , REFERENCE_C8154427AD4C43F2 , NATIVE_D212AD6645F765AF , RUST_D212AD6645F765AF , REFERENCE_D212AD6645F765AF , NATIVE_F73B1568FFB5849A , RUST_F73B1568FFB5849A , REFERENCE_F73B1568FFB5849A , RUST_277D51A417DC4E68 , REFERENCE_277D51A417DC4E68 , RUST_8B0FF67E7A4C8930 , REFERENCE_8B0FF67E7A4C8930 , NATIVE_124D77C064A4FBA5 , RUST_124D77C064A4FBA5 , REFERENCE_124D77C064A4FBA5 , RUST_FFFBEA8212F9E6B2 , REFERENCE_FFFBEA8212F9E6B2 , NATIVE_D6B726F90961201A , RUST_D6B726F90961201A , REFERENCE_D6B726F90961201A , RUST_E2E8E9CD470322C9 , REFERENCE_E2E8E9CD470322C9 , NATIVE_1A25183E0804131C , RUST_1A25183E0804131C , REFERENCE_1A25183E0804131C , NATIVE_C14382BDE08B356E , RUST_C14382BDE08B356E , REFERENCE_C14382BDE08B356E , RUST_0376B1701D12BE6C , REFERENCE_0376B1701D12BE6C , RUST_198C46A43F13F8DE , REFERENCE_198C46A43F13F8DE] , } , } ,);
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
